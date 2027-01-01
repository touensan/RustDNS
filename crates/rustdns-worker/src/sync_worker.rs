use std::sync::Arc;

use chrono::{Duration, Utc};
use rustdns_core::{
    AggregateDnsClient, AppError, AppResult, IntegrationConfigSource,
    adapters::{AggregateDnsRecord, AggregateDnsRecordReq},
    dns_models::*, models::DnsRecordItem, repos::SyncWorkerRepo,
};
use serde_json::Value;
use tracing::warn;

use crate::{backoff::*, lease::random_owner};

const OPERATOR: &str = "dns-sync";
const ID_CONFLICT: &str = "聚合DNS同名记录与原记录ID不一致，需核验归属";
const DOMAIN_CONFLICT: &str = "域名归属校验失败，拒绝操作上游DNS";
const PEER_CONFLICT: &str = "同名解析已重新分配或存在共享记录，保留上游资源待核验";
const WAIT_ID: &str = "聚合DNS已提交创建，等待核验唯一上游记录ID";

pub struct DnsSyncWorker {
    pub repo: Arc<dyn SyncWorkerRepo>,
    pub aggregate_dns: Arc<dyn AggregateDnsClient>,
    pub config_source: Arc<dyn IntegrationConfigSource>,
    pub owner: [u8; 16],
    pub batch_size: u32,
    pub lease_secs: u64,
}

enum Failure {
    Retry(&'static str),
    Dead(&'static str),
    Conflict(String),
    Lost,
    Paused,
}

// Adapter errors can contain credentials, URLs or upstream response bodies.
impl From<AppError> for Failure {
    fn from(_: AppError) -> Self {
        Self::Retry("同步依赖暂不可用")
    }
}

type Step<T> = Result<T, Failure>;

impl DnsSyncWorker {
    pub fn new(
        repo: Arc<dyn SyncWorkerRepo>,
        aggregate_dns: Arc<dyn AggregateDnsClient>,
        config_source: Arc<dyn IntegrationConfigSource>,
        batch_size: u32,
        lease_secs: u64,
    ) -> Self {
        Self { repo, aggregate_dns, config_source, owner: random_owner(), batch_size, lease_secs }
    }

    // The supervisor claims one item at a time so leases do not age in a local queue.
    pub(crate) async fn drain_until_stopped(
        &self, limit: u32, stop: &tokio::sync::watch::Receiver<bool>,
    ) -> AppResult<usize> {
        let mut total = 0;
        for _ in 0..limit {
            if *stop.borrow() { break; }
            let n = self.drain_once().await?;
            if n == 0 { break; }
            total += n;
        }
        Ok(total)
    }

    pub async fn drain_once(&self) -> AppResult<usize> {
        if self.config_source.external_calls_paused().await? {
            return Ok(0);
        }
        let tasks = self.repo.claim_due_sync_tasks(self.owner, self.batch_size, self.lease_secs).await?;
        let mut completed = 0;
        for task in tasks {
            if task.owner != self.owner {
                warn!(task_id = task.id, "claim owner mismatch");
                continue;
            }
            let context = self.repo.load_sync_execution_context(task.id).await;
            let mut now = Utc::now();
            let result = match context {
                Ok(Some(ctx)) if ctx.task_id == task.id => {
                    now = ctx.db_now;
                    self.execute(&task, &ctx).await
                }
                _ => Err(Failure::Retry("无法加载同步上下文")),
            };
            let outcome = match result {
                Ok(message) => SyncTaskOutcome::Success { message },
                Err(Failure::Conflict(error)) => SyncTaskOutcome::Dead { error },
                Err(Failure::Paused) => return Ok(0),
                Err(Failure::Lost) => {
                    warn!(task_id = task.id, "sync task fence lost");
                    continue;
                }
                Err(Failure::Retry(msg)) if task.attempts < task.max_attempts => {
                    let delay = if task.operation == SYNC_OP_EXPIRE_DELETE {
                        expire_backoff(task.attempts)
                    } else {
                        standard_backoff(task.attempts)
                    };
                    SyncTaskOutcome::Retry {
                        next_run_at: now + Duration::seconds(delay),
                        error: truncate_error(msg, ERROR_LIMIT),
                        raise_max_attempts_to: None,
                    }
                }
                Err(Failure::Retry(msg) | Failure::Dead(msg)) => SyncTaskOutcome::Dead {
                    error: truncate_error(msg, ERROR_LIMIT),
                },
            };
            let cmd = CompleteSyncTaskCmd {
                task_id: task.id, owner: self.owner, fencing_token: task.fencing_token,
                outcome, operator: OPERATOR.into(),
            };
            if self.repo.complete_sync_task(cmd).await? {
                completed += 1;
            } else {
                warn!(task_id = task.id, "completion fence lost");
            }
        }
        Ok(completed)
    }

    async fn execute(&self, task: &ClaimedSyncTask, ctx: &SyncExecutionContext) -> Step<String> {
        let op = task.operation.as_str();
        let archived = op == SYNC_OP_DELETED_CLEANUP;
        let done = if op == SYNC_OP_EXPIRE_DELETE { "EXPIRE_COMPLETE" } else { "SUCCESS" };
        let Some(record) = ctx.record.as_ref() else { return Ok("SKIPPED_MISSING".into()) };
        if record.id != task.record_id || record.record_no != task.record_no
            || (record.del_flag == "2" && !archived)
        {
            return Ok("SKIPPED_IDENTITY_OR_ARCHIVED".into());
        }
        let run = Execution { worker: self, task, ctx, record };
        if matches!(op, SYNC_OP_DELETE | SYNC_OP_EXPIRE_DELETE | SYNC_OP_DELETED_CLEANUP) {
            run.validate_domain()?;
            if ctx.has_reassigned_peer {
                return Err(Failure::Dead(PEER_CONFLICT));
            }
            if let Some(reason) = run.destroy().await? {
                return Ok(reason);
            }
        } else if record.del_flag == "0" {
            if task.record_version > 0 && record.record_version > task.record_version {
                return Ok("任务已被更新的记录版本取代，已跳过".into());
            }
            if record.pending_delete_task_id.is_some() {
                return Ok("记录正在删除中，跳过过时同步任务".into());
            }
            if op == SYNC_OP_RESUME && run.expired()
                && (task.attempts <= 1 || (record.aggregate_record_id.is_none() && record.sync_status != RECORD_SYNC_CREATING))
            {
                return Ok("记录已过期，拒绝恢复上游启用".into());
            }
            run.validate_domain()?;
            run.sync().await?;
        } else {
            return Ok("SKIPPED_INACTIVE".into());
        }
        Ok(done.into())
    }
}

struct Execution<'a> {
    worker: &'a DnsSyncWorker,
    task: &'a ClaimedSyncTask,
    ctx: &'a SyncExecutionContext,
    record: &'a DnsRecordItem,
}

impl Execution<'_> {
    fn validate_domain(&self) -> Step<()> {
        let r = self.record;
        let valid = self.ctx.domain_name.as_deref().is_some_and(|name| {
            !name.trim().is_empty() && r.main_domain.eq_ignore_ascii_case(name)
                && r.fqdn.eq_ignore_ascii_case(&format!("{}.{}", r.host_record, name))
        });
        if !valid { return Err(Failure::Dead(DOMAIN_CONFLICT)); }
        Ok(())
    }

    fn expired(&self) -> bool {
        let now = self.ctx.db_now.max(Utc::now());
        self.record.status == RECORD_STATUS_EXPIRED
            || self.record.expire_time.is_some_and(|exp| exp <= now)
    }

    async fn verify_upstream_zone(&self) -> Step<()> {
        let zone = self.zone()?;
        let expected = self.ctx.domain_name.as_deref()
            .map(str::trim).filter(|s| !s.is_empty())
            .ok_or(Failure::Dead(DOMAIN_CONFLICT))?;
        self.before_call().await?;
        let domain = self.worker.aggregate_dns.get_domain(zone).await?
            .ok_or(Failure::Dead(DOMAIN_CONFLICT))?;
        if !domain.name.trim().eq_ignore_ascii_case(expected) {
            return Err(Failure::Dead(DOMAIN_CONFLICT));
        }
        Ok(())
    }

    fn line_matches(&self, upstream_line: &str) -> bool {
        let raw = self.record.record_line.trim();
        let code = self.ctx.domain_provider_code.as_deref().unwrap_or("").to_ascii_lowercase();
        let translated = if raw.eq_ignore_ascii_case("default")
            && (code == "cf" || code.contains("cloudflare") || code.contains("dnspod"))
        {
            "0"
        } else {
            raw
        };
        let actual = upstream_line.trim();
        actual.eq_ignore_ascii_case(raw) || actual.eq_ignore_ascii_case(translated)
    }

    fn desired_status(&self, op: &str) -> &'static str {
        if op == SYNC_OP_PAUSE || self.expired() || self.record.status == RECORD_STATUS_PAUSED {
            "0"
        } else {
            "1"
        }
    }

    fn record_req(&self, record_id: Option<String>, desired_status: &str) -> Step<AggregateDnsRecordReq> {
        let r = self.record;
        Ok(AggregateDnsRecordReq {
            domain_id: self.zone()?.into(), record_id,
            host_record: r.host_record.clone(), record_type: r.record_type.clone(),
            record_line: r.record_line.clone(), record_value: r.record_value.clone(),
            status: Some(desired_status.into()),
            ttl: Some(r.ttl), provider_code: self.ctx.domain_provider_code.clone(),
        })
    }

    async fn before_call(&self) -> Step<()> {
        let t = self.task;
        if !self.worker.repo.renew_sync_task_lease(
            t.id, t.owner, t.fencing_token, self.worker.lease_secs,
        ).await? {
            return Err(Failure::Lost);
        }
        if self.worker.config_source.external_calls_paused().await? {
            return Err(Failure::Paused);
        }
        Ok(())
    }

    fn zone(&self) -> Step<&str> {
        self.ctx.domain_aggregate_id.as_deref().filter(|s| !s.trim().is_empty())
            .ok_or(Failure::Retry("缺少聚合DNS域名ID"))
    }

    async fn save(&self, status: &str, id: Option<String>, archive: bool) -> Step<()> {
        let t = self.task;
        let cmd = ApplySyncRecordUpdate {
            task_id: t.id, owner: t.owner, fencing_token: t.fencing_token,
            record_id: t.record_id, record_no: t.record_no.clone(),
            aggregate_record_id: id,
            sync_status: status.into(), sync_error: None,
            mark_deleted: archive, clear_pause_window: archive,
            op_log_action: t.operation.clone(), op_log_success: true,
            op_log_message: status.into(), op_log_payload: None, operator: OPERATOR.into(),
        };
        match self.worker.repo.apply_sync_record_update(cmd).await {
            Ok(true) => Ok(()),
            Ok(false) => Err(Failure::Lost),
            Err(AppError::Conflict(_)) => Err(Failure::Dead(ID_CONFLICT)),
            Err(e) => Err(e.into()),
        }
    }

    async fn list(&self) -> Step<Vec<AggregateDnsRecord>> {
        let zone = self.zone()?;
        self.before_call().await?;
        let page = self.worker.aggregate_dns.list_records(
            zone, Some(&self.record.host_record), 0, 100,
        ).await?;
        if !page.total_known || page.rows.len() >= 100 || page.total != page.rows.len() {
            return Err(Failure::Retry("聚合DNS记录清单不完整或缺少总数"));
        }
        Ok(page.rows)
    }

    async fn inspect_unowned_host(&self, allow_adopt: bool) -> Step<Option<AggregateDnsRecord>> {
        let r = self.record;
        let mut same_host: Vec<_> = self.list().await?.into_iter()
            .filter(|row| row.name.eq_ignore_ascii_case(&r.host_record))
            .collect();
        if same_host.is_empty() {
            return Ok(None);
        }
        if !allow_adopt || same_host.len() > 1 {
            return Err(Failure::Dead(ID_CONFLICT));
        }
        let row = same_host.pop().unwrap();
        if !row.record_type.eq_ignore_ascii_case(&r.record_type)
            || row.value != r.record_value
            || !self.line_matches(&row.line)
        {
            return Err(Failure::Dead(ID_CONFLICT));
        }
        if row.record_id.trim().is_empty() {
            return Err(Failure::Retry(WAIT_ID));
        }
        Ok(Some(row))
    }

    async fn enforce_disabled_status(&self, record_id: &str, current_status: Option<&str>) -> Step<()> {
        if current_status != Some("0") {
            let zone = self.zone()?;
            self.before_call().await?;
            self.worker.aggregate_dns.update_record_status(zone, record_id, "0").await?;
        }
        Ok(())
    }

    async fn bind_and_finalize(&self, op: &str, record_id: String, current_status: Option<&str>) -> Step<()> {
        let need_disable = self.desired_status(op) == "0" && current_status != Some("0");
        // Persist aggregate_record_id in DB FIRST so exclusive local ownership is proved before any upstream status write.
        let initial_status = if need_disable { RECORD_SYNC_QUEUED } else { RECORD_SYNC_SYNCED };
        self.save(initial_status, Some(record_id.clone()), false).await?;
        if need_disable || (self.desired_status(op) == "0" && current_status != Some("0")) {
            self.enforce_disabled_status(&record_id, current_status).await?;
            self.save(RECORD_SYNC_SYNCED, None, false).await?;
        }
        Ok(())
    }

    async fn upsert(&self, op: &str) -> Step<()> {
        let r = self.record;
        if let Some(id) = r.aggregate_record_id.as_deref() {
            let req = self.record_req(Some(id.to_owned()), self.desired_status(op))?;
            self.before_call().await?;
            self.worker.aggregate_dns.update_record(&req).await?;
            if self.desired_status(op) == "0" {
                self.enforce_disabled_status(id, None).await?;
            }
            return self.save(RECORD_SYNC_SYNCED, None, false).await;
        }
        // Only a durably persisted RECORD_SYNC_CREATING marker proves create_record was actually attempted after a clean pre-check.
        let allow_adopt = r.sync_status == RECORD_SYNC_CREATING;
        if let Some(row) = self.inspect_unowned_host(allow_adopt).await? {
            return self.bind_and_finalize(op, row.record_id, row.status.as_deref()).await;
        }
        let req = self.record_req(None, self.desired_status(op))?;
        self.before_call().await?;
        let fence_lost = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let lost_flag = fence_lost.clone();
        let hook_result = self.worker.aggregate_dns.create_record_fenced(
            &req,
            Box::new(move || Box::pin(async move {
                if !allow_adopt {
                    match self.save(RECORD_SYNC_CREATING, None, false).await {
                        Ok(()) => Ok(()),
                        Err(Failure::Lost) => {
                            lost_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                            Err(AppError::Conflict("lease_lost".into()))
                        }
                        Err(_) => Err(AppError::ServiceUnavailable("creating_save_failed".into())),
                    }
                } else {
                    Ok(())
                }
            })),
        ).await;
        if fence_lost.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(Failure::Lost);
        }
        let result = hook_result?;
        if let Some(id) = result.record_id.filter(|s| !s.trim().is_empty()) {
            return self.bind_and_finalize(op, id, None).await;
        }
        let row = self.inspect_unowned_host(true).await?.ok_or(Failure::Retry(WAIT_ID))?;
        self.bind_and_finalize(op, row.record_id, row.status.as_deref()).await
    }

    async fn sync(&self) -> Step<()> {
        let op = self.task.operation.as_str();
        let id = self.record.aggregate_record_id.as_deref();
        let cfg = self.worker.config_source.zone_config(self.ctx.domain_aggregate_id.as_deref().unwrap_or_default()).await?;
        if !cfg.is_ready() {
            if !cfg.enabled && id.is_none() && self.record.sync_status != RECORD_SYNC_CREATING {
                return self.save(RECORD_SYNC_LOCAL_ONLY, None, false).await;
            }
            return Err(Failure::Retry("聚合DNS配置不可用"));
        }
        if id.is_some_and(|s| s.trim().is_empty()) {
            return Err(Failure::Dead(ID_CONFLICT));
        }
        let dns = &self.worker.aggregate_dns;
        match (op, id) {
            (SYNC_OP_PAUSE | SYNC_OP_RESUME, Some(id)) => {
                self.verify_upstream_zone().await?;
                let zone = self.zone()?;
                let req = self.record_req(Some(id.to_owned()), self.desired_status(op))?;
                self.before_call().await?;
                dns.update_record(&req).await?;
                // Re-evaluate expiry right before applying status and again after if enabling.
                let desired = self.desired_status(op);
                self.before_call().await?;
                dns.update_record_status(zone, id, desired).await?;
                if desired == "1" && self.expired() {
                    self.enforce_disabled_status(id, None).await?;
                }
                self.save(RECORD_SYNC_SYNCED, None, false).await
            }
            (SYNC_OP_PAUSE, None) => {
                if self.record.sync_status == RECORD_SYNC_CREATING {
                    self.verify_upstream_zone().await?;
                    if let Some(row) = self.inspect_unowned_host(true).await? {
                        return self.bind_and_finalize(op, row.record_id, row.status.as_deref()).await;
                    }
                    // Keep RECORD_SYNC_CREATING intact if an earlier ambiguous create has not yet surfaced.
                    return Ok(());
                }
                self.save(RECORD_SYNC_SYNCED, None, false).await
            }
            (SYNC_OP_CREATE | SYNC_OP_UPDATE | SYNC_OP_FORCE_REPAIR | SYNC_OP_RESUME, _) => {
                self.verify_upstream_zone().await?;
                self.upsert(op).await
            }
            _ => Err(Failure::Dead("未知同步操作")),
        }
    }

    fn matches_identity(&self, payload: &Value) -> bool {
        let r = self.record;
        r.fqdn.eq_ignore_ascii_case(payload["fqdn"].as_str().unwrap_or_default())
            && number(&payload["ownerId"]) == Some(r.user_id)
            && number(&payload["tenantId"]) == Some(r.tenant_id)
            && number(&payload["domainId"]) == Some(r.domain_id)
    }

    fn due(&self, payload: &Value, paused: bool) -> bool {
        let r = self.record;
        let ctx = self.ctx;
        let task = self.task;
        if !self.matches_identity(payload) { return false; }
        if paused {
            let Some(window) = &ctx.pause_window else { return false };
            if r.status != RECORD_STATUS_PAUSED || r.del_flag != "0"
                || Some(window.id) != number(&payload["pauseWindow"])
                || window.record_id != task.record_id || window.task_id != Some(task.id)
                || window.record_no != r.record_no || !window.fqdn.eq_ignore_ascii_case(&r.fqdn)
                || window.user_id != r.user_id || window.tenant_id != r.tenant_id
                || window.domain_id != r.domain_id
                || window.paused_at >= ctx.db_now - Duration::hours(72)
            {
                return false;
            }
        } else if r.status != RECORD_STATUS_EXPIRED
            || !r.expire_time.is_some_and(|exp| exp <= ctx.db_now && exp <= task.create_time)
        {
            return false;
        }
        true
    }

    async fn destroy(&self) -> Step<Option<String>> {
        let t = self.task;
        let r = self.record;
        let archived = t.operation == SYNC_OP_DELETED_CLEANUP;
        let live = r.aggregate_record_id.as_deref();
        if live.is_some_and(|id| id.trim().is_empty()) {
            return Err(Failure::Dead(ID_CONFLICT));
        }
        let mut window = None;
        let mut expiry = None;
        if t.operation != SYNC_OP_DELETE {
            let payload = snapshot(t)?;
            let expected = match &payload["dnsId"] {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Null => String::new(),
                _ => return Err(Failure::Dead(ID_CONFLICT)),
            };
            if archived {
                if r.del_flag != "2" || !self.matches_identity(&payload) || live.is_none() {
                    return Err(Failure::Dead(ID_CONFLICT));
                }
            } else {
                let paused = !matches!(payload["pauseWindow"], Value::Null | Value::Bool(false));
                if !self.due(&payload, paused) { return Ok(None); }
                window = number(&payload["pauseWindow"]);
                expiry = Some(payload);
            }
            if live.unwrap_or_default() != expected {
                return Err(Failure::Dead(ID_CONFLICT));
            }
        }
        match self.worker.repo.reserve_destructive_sync(
            t.id, self.worker.owner, t.fencing_token, t.record_id, window, live, archived,
        ).await? {
            DestructiveReserveResult::Reserved => {}
            DestructiveReserveResult::StaleCancelled(reason) => return Ok(Some(reason)),
            DestructiveReserveResult::OwnershipConflict(reason) => return Err(Failure::Conflict(reason)),
            DestructiveReserveResult::LeaseLost => return Err(Failure::Lost),
        }

        let cfg = self.worker.config_source.zone_config(self.ctx.domain_aggregate_id.as_deref().unwrap_or_default()).await?;
        let mut status = RECORD_SYNC_SYNCED;
        if !cfg.is_ready() {
            if cfg.enabled || live.is_some() {
                return Err(Failure::Retry("聚合DNS配置不可用"));
            }
            status = RECORD_SYNC_LOCAL_ONLY;
        } else {
            self.verify_upstream_zone().await?;
            let same_host = |row: &AggregateDnsRecord| row.name.eq_ignore_ascii_case(&r.host_record);
            let mut rows = self.list().await?.into_iter().filter(same_host);
            if let Some(row) = rows.next() {
                if rows.next().is_some() || live != Some(row.record_id.as_str()) {
                    return Err(Failure::Dead(ID_CONFLICT));
                }
                // Recheck the target after potentially slow upstream pagination.
                let fresh = self.worker.repo.load_sync_execution_context(t.id).await?
                    .ok_or(Failure::Retry("无法重新核验清理上下文"))?;
                let Some(current) = &fresh.record else { return Ok(None) };
                let check = Execution { worker: self.worker, task: t, ctx: &fresh, record: current };
                check.validate_domain()?;
                if fresh.has_reassigned_peer { return Err(Failure::Dead(PEER_CONFLICT)); }
                if fresh.task_id != t.id || current.id != r.id || current.record_no != r.record_no
                    || current.del_flag != r.del_flag || current.user_id != r.user_id
                    || current.tenant_id != r.tenant_id || current.domain_id != r.domain_id
                    || current.aggregate_record_id != r.aggregate_record_id
                    || fresh.domain_aggregate_id != self.ctx.domain_aggregate_id
                    || fresh.domain_name != self.ctx.domain_name
                    || !current.fqdn.eq_ignore_ascii_case(&r.fqdn)
                    || current.host_record != r.host_record
                {
                    return Err(Failure::Dead(ID_CONFLICT));
                }
                if expiry.as_ref().is_some_and(|payload| !check.due(payload, window.is_some())) {
                    return Ok(None);
                }
                self.before_call().await?;
                self.worker.aggregate_dns.delete_record(self.zone()?, &row.record_id).await?;
                if self.list().await?.iter().any(same_host) {
                    return Err(Failure::Retry("聚合DNS删除待确认"));
                }
            }
        }
        self.save(status, None, true).await?;
        Ok(None)
    }
}

fn number(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| value.as_str()?.parse().ok())
}

fn snapshot(task: &ClaimedSyncTask) -> Step<Value> {
    let payload: Value = serde_json::from_str(task.request_payload.as_deref().unwrap_or(""))
        .map_err(|_| Failure::Dead("无效清理快照"))?;
    if payload["fqdn"].as_str().is_none_or(|s| s.trim().is_empty()) {
        return Err(Failure::Dead("清理快照缺少域名"));
    }
    Ok(payload)
}
