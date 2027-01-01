use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use chrono::{Duration, Utc};
use rustdns_core::{adapters::*, dns_models::*, repos::SyncWorkerRepo, AppResult};
use serde_json::{json, Value};

use crate::{backoff::*, DnsSyncWorker};

struct State {
    task: ClaimedSyncTask,
    ctx: SyncExecutionContext,
    cfg: AggregateDnsConfig,
    zone_name: Option<String>,
    paused: bool,
    pause_after_claim: bool,
    claims: usize,
    lose_apply: bool,
    conflict_apply: bool,
    lose_complete: bool,
    omit_id: bool,
    incomplete: bool,
    total_known: bool,
    total_override: Option<usize>,
    fail_domain_once: bool,
    pause_after_list: bool,
    delay_update_ms: u64,
    delay_status_ms: u64,
    fail_disable_once: bool,
    fail_presend_create_once: bool,
    reservation: DestructiveReserveResult,
    resume_during_list: bool,
    rows: Vec<AggregateDnsRecord>,
    calls: Vec<String>,
    write_statuses: Vec<Option<String>>,
    updates: Vec<ApplySyncRecordUpdate>,
    outcomes: Vec<SyncTaskOutcome>,
}

struct Mock(Mutex<State>);

fn row(id: &str) -> AggregateDnsRecord {
    AggregateDnsRecord {
        record_id: id.into(), name: "WWW".into(), record_type: "a".into(),
        line: "default".into(), value: "192.0.2.1".into(), ttl: None, status: None, raw: Value::Null,
    }
}

fn fixture(op: &str) -> (Arc<Mock>, DnsSyncWorker) {
    let now = Utc::now();
    let task = ClaimedSyncTask {
        id: 1, record_id: 2, record_no: "R".into(), operation: op.into(), priority: 1,
        record_version: 1, attempts: 1, max_attempts: 8, owner: [0; 16], fencing_token: 7,
        lease_until: now + Duration::minutes(2), create_time: now,
        request_payload: Some(json!({
            "fqdn":"www.example.org","ownerId":3,"tenantId":4,"domainId":5,
            "dnsId":"rid","pauseWindow":6
        }).to_string()),
    };
    let ctx = SyncExecutionContext {
        domain_name: Some("example.org".into()), task_id: 1, db_now: now, has_reassigned_peer: false,
        domain_aggregate_id: Some("zone".into()), domain_provider_code: None,
        record: Some(serde_json::from_value(json!({
            "id":2,"recordNo":"R","userId":3,"tenantId":4,"domainId":5,
            "aggregateRecordId":if op == "CREATE" { None } else { Some("rid") },
            "hostRecord":"www","fqdn":"www.example.org","mainDomain":"example.org",
            "recordType":"A","recordLine":"default","recordValue":"192.0.2.1","ttl":600,
            "status":1,"syncStatus":"QUEUED","sslEnabled":false,"forceHttps":false,
            "delFlag":"0","recordVersion":1,"pendingDeleteTaskId":null,"expireTime":null,"createTime":null,"updateTime":null
        })).unwrap()),
        pause_window: Some(DnsPauseWindowRecord {
            id: 6, record_id: 2, record_no: "R".into(), fqdn: "www.example.org".into(),
            user_id: 3, tenant_id: 4, domain_id: 5, paused_at: now - Duration::minutes(4321),
            task_id: Some(1),
        }),
    };
    let mock = Arc::new(Mock(Mutex::new(State {
        task, ctx, cfg: AggregateDnsConfig {
            enabled: true, base_url: "mock".into(), uid: "mock".into(),
            secret_key: "mock".into(), ..Default::default()
        },
        zone_name: Some("example.org".into()),
        total_known: true, total_override: None, fail_domain_once: false, pause_after_list: false,
        delay_update_ms: 0, delay_status_ms: 0, fail_disable_once: false, fail_presend_create_once: false,
        reservation: DestructiveReserveResult::Reserved,
        claims: 0, paused: false, pause_after_claim: false, lose_apply: false, conflict_apply: false,
        lose_complete: false, omit_id: false, incomplete: false, resume_during_list: false, rows: vec![],
        calls: vec![], write_statuses: vec![], updates: vec![], outcomes: vec![],
    })));
    let worker = DnsSyncWorker::new(mock.clone(), mock.clone(), mock.clone(), 10, 120);
    (mock, worker)
}

#[async_trait]
impl SyncWorkerRepo for Mock {
    async fn claim_due_sync_tasks(&self, owner: [u8; 16], _: u32, _: u64) -> AppResult<Vec<ClaimedSyncTask>> {
        let mut s = self.0.lock().unwrap();
        s.claims += 1;
        s.task.owner = owner;
        s.paused = s.pause_after_claim;
        Ok(vec![s.task.clone()])
    }

    async fn load_sync_execution_context(&self, _: i64) -> AppResult<Option<SyncExecutionContext>> {
        Ok(Some(self.0.lock().unwrap().ctx.clone()))
    }

    async fn renew_sync_task_lease(&self, id: i64, owner: [u8; 16], token: u64, _: u64) -> AppResult<bool> {
        let s = self.0.lock().unwrap();
        Ok((id, owner, token) == (s.task.id, s.task.owner, s.task.fencing_token))
    }

    async fn reserve_destructive_sync(
        &self, id: i64, owner: [u8; 16], token: u64, record_id: i64, window: Option<i64>,
        expected: Option<&str>, archived: bool,
    ) -> AppResult<DestructiveReserveResult> {
        let mut s = self.0.lock().unwrap();
        assert_eq!((id, owner, token, record_id), (1, s.task.owner, 7, 2));
        assert_eq!(archived, s.task.operation == SYNC_OP_DELETED_CLEANUP);
        let r = s.ctx.record.as_ref().unwrap();
        assert_eq!(expected, r.aggregate_record_id.as_deref());
        let paused = s.task.operation == SYNC_OP_EXPIRE_DELETE && r.status == RECORD_STATUS_PAUSED;
        assert_eq!(window, paused.then_some(6));
        s.calls.push("reserve".into());
        Ok(s.reservation.clone())
    }

    async fn apply_sync_record_update(&self, cmd: ApplySyncRecordUpdate) -> AppResult<bool> {
        let mut s = self.0.lock().unwrap();
        assert_eq!((cmd.owner, cmd.fencing_token), (s.task.owner, 7));
        if s.conflict_apply {
            return Err(rustdns_core::AppError::Conflict("duplicate upstream id".into()));
        }
        if s.lose_apply { return Ok(false); }
        if let Some(r) = s.ctx.record.as_mut() {
            r.sync_status = cmd.sync_status.clone();
            if let Some(id) = &cmd.aggregate_record_id {
                r.aggregate_record_id = Some(id.clone());
            }
        }
        s.updates.push(cmd);
        Ok(true)
    }

    async fn complete_sync_task(&self, cmd: CompleteSyncTaskCmd) -> AppResult<bool> {
        let mut s = self.0.lock().unwrap();
        assert_eq!((cmd.owner, cmd.fencing_token), (s.task.owner, 7));
        if s.lose_complete { return Ok(false); }
        s.outcomes.push(cmd.outcome);
        Ok(true)
    }

    async fn try_acquire_job_lease(&self, _: &str, _: [u8; 16], _: u64) -> AppResult<Option<ClaimedJobLease>> { unreachable!() }
    async fn renew_job_lease(&self, _: &str, _: [u8; 16], _: u64, _: u64) -> AppResult<bool> { unreachable!() }
    async fn release_job_lease(&self, _: &str, _: [u8; 16], _: u64) -> AppResult<()> { unreachable!() }
    async fn reap_expired_running_tasks(&self, limit: u32) -> AppResult<u64> {
        assert_eq!(limit, 100);
        Ok(1)
    }
    async fn enqueue_due_paused_cleanups(&self, limit: u32, max: u32) -> AppResult<u64> {
        assert_eq!((limit, max), (40, 8));
        Ok(2)
    }
    async fn enqueue_due_expired_records(&self, limit: u32, enabled: bool, ready: bool) -> AppResult<u64> {
        assert_eq!((limit, enabled, ready), (200, true, true));
        Ok(3)
    }
    async fn get_system_config_map(&self, _: i64, _: &[&str]) -> AppResult<HashMap<String, String>> { unreachable!() }
}

#[async_trait]
impl IntegrationConfigSource for Mock {
    async fn aggregate_dns_config(&self) -> AppResult<AggregateDnsConfig> {
        Ok(self.0.lock().unwrap().cfg.clone())
    }
    async fn bt_panel_config(&self) -> AppResult<BtPanelConfig> { unreachable!() }
    async fn external_calls_paused(&self) -> AppResult<bool> {
        Ok(self.0.lock().unwrap().paused)
    }
}

#[async_trait]
impl AggregateDnsClient for Mock {
    async fn config_status(&self) -> AdapterConfigStatus {
        let s = self.0.lock().unwrap();
        AdapterConfigStatus {
            adapter: "mock".into(), enabled: s.cfg.enabled, ready: s.cfg.is_ready(),
            base_url_configured: !s.cfg.base_url.is_empty(), config_error: None, notes: vec![],
        }
    }
    async fn list_domains(&self, _: usize, _: usize, _: &BTreeMap<String, String>) -> AppResult<Vec<AggregateDnsDomain>> { unreachable!() }
    async fn get_domain(&self, zone: &str) -> AppResult<Option<AggregateDnsDomain>> {
        assert_eq!(zone, "zone");
        let mut s = self.0.lock().unwrap();
        s.calls.push("domain".into());
        if std::mem::take(&mut s.fail_domain_once) {
            return Err(rustdns_core::AppError::ServiceUnavailable("transient".into()));
        }
        Ok(s.zone_name.clone().map(|name| AggregateDnsDomain {
            id: zone.into(), name, provider_code: String::new(), provider_type: None, raw: Value::Null,
        }))
    }

    async fn list_records(&self, zone: &str, host: Option<&str>, offset: usize, limit: usize) -> AppResult<AggregateDnsListPage> {
        assert_eq!((zone, host, offset, limit), ("zone", Some("www"), 0, 100));
        let mut s = self.0.lock().unwrap();
        s.calls.push("list".into());
        if std::mem::take(&mut s.pause_after_list) {
            s.paused = true;
        }
        if s.resume_during_list {
            s.ctx.record.as_mut().unwrap().status = 0;
            s.ctx.pause_window = None;
        }
        let total = s.total_override.unwrap_or(s.rows.len() + usize::from(s.incomplete));
        Ok(AggregateDnsListPage { total_known: s.total_known, total, rows: s.rows.clone() })
    }

    async fn create_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult> {
        let mut s = self.0.lock().unwrap();
        s.write_statuses.push(req.status.clone());
        s.calls.push("create".into());
        Ok(AggregateDnsWriteResult { record_id: (!s.omit_id).then(|| "rid".into()), raw: Value::Null })
    }

    async fn create_record_fenced(
        &self,
        req: &AggregateDnsRecordReq,
        before_send: BeforeSendHook<'_>,
    ) -> AppResult<AggregateDnsWriteResult> {
        if std::mem::take(&mut self.0.lock().unwrap().fail_presend_create_once) {
            return Err(rustdns_core::AppError::ServiceUnavailable("pre-send check failed".into()));
        }
        before_send().await?;
        self.create_record(req).await
    }

    async fn update_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult> {
        let delay = {
            let mut s = self.0.lock().unwrap();
            s.write_statuses.push(req.status.clone());
            s.calls.push("update".into());
            s.delay_update_ms
        };
        if delay > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
        }
        Ok(AggregateDnsWriteResult { record_id: req.record_id.clone(), raw: Value::Null })
    }

    async fn update_record_status(&self, _: &str, _: &str, status: &str) -> AppResult<Value> {
        let delay = {
            let mut s = self.0.lock().unwrap();
            s.calls.push(status.into());
            if status == "0" && std::mem::take(&mut s.fail_disable_once) {
                return Err(rustdns_core::AppError::ServiceUnavailable("transient disable error".into()));
            }
            if status == "1" { s.delay_status_ms } else { 0 }
        };
        if delay > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
        }
        Ok(Value::Null)
    }

    async fn delete_record(&self, _: &str, id: &str) -> AppResult<Value> {
        assert_eq!(id, "rid");
        let mut s = self.0.lock().unwrap();
        s.calls.push("delete".into());
        s.rows.retain(|row| row.record_id != id);
        Ok(Value::Null)
    }
}

#[tokio::test]
async fn create_binds_id() {
    let (m, w) = fixture("CREATE");
    assert_eq!(w.drain_once().await.unwrap(), 1);
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list", "create", "0"]);
    assert_eq!(s.updates[0].sync_status, "CREATING");
    assert_eq!(s.updates[1].aggregate_record_id.as_deref(), Some("rid"));
    assert_eq!(s.updates[1].sync_status, "QUEUED");
    assert_eq!(s.updates[2].sync_status, "SYNCED");
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
}

#[tokio::test]
async fn missing_id_reconciles_before_retrying_create() {
    let (m, w) = fixture("CREATE");
    m.0.lock().unwrap().omit_id = true;
    w.drain_once().await.unwrap();
    {
        let mut s = m.0.lock().unwrap();
        assert_eq!(s.ctx.record.as_ref().unwrap().sync_status, "CREATING");
        assert!(matches!(&s.outcomes[0], SyncTaskOutcome::Retry { next_run_at, .. }
            if *next_run_at == s.ctx.db_now + Duration::seconds(10)));
        s.task.attempts += 1;
        s.rows.push(row("rid"));
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list", "create", "list", "domain", "list", "0"]);
    assert_eq!(s.updates.iter().find_map(|u| u.aggregate_record_id.as_deref()), Some("rid"));
    assert_eq!(s.updates.last().unwrap().sync_status, "SYNCED");
}

#[tokio::test]
async fn delays_and_exhaustion() {
    assert_eq!((1..=8).map(standard_backoff).collect::<Vec<_>>(), [10,20,40,80,160,320,640,640]);
    assert_eq!((1..=5).map(expire_backoff).collect::<Vec<_>>(), [60,300,300,300,3600]);
    assert_eq!(truncate_error("中文🙂a", 3), "中文🙂");
    let (m, w) = fixture("CREATE");
    {
        let mut s = m.0.lock().unwrap();
        s.cfg.uid.clear();
        s.task.attempts = 8;
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
    assert!(s.updates.is_empty());
}

#[tokio::test]
async fn lifecycle() {
    let (m, w) = fixture("UPDATE");
    m.0.lock().unwrap().rows.push(row("rid"));
    for op in ["UPDATE", "PAUSE", "RESUME", "DELETE"] {
        {
            let mut s = m.0.lock().unwrap();
            s.task.operation = op.into();
            if op == "RESUME" {
                s.ctx.record.as_mut().unwrap().status = RECORD_STATUS_ENABLED;
            }
        }
        w.drain_once().await.unwrap();
    }
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, [
        "domain", "update", "0",
        "domain", "update", "0",
        "domain", "update", "1",
        "reserve", "domain", "list", "delete", "list",
    ]);
    assert_eq!(s.write_statuses, [Some("0".into()), Some("0".into()), Some("1".into())]);
    assert!(s.updates[3].mark_deleted && s.updates[3].clear_pause_window);
}

#[tokio::test]
async fn unavailable_delete_protects_bound_or_enabled() {
    for (enabled, bound) in [(true, false), (false, true), (true, true), (false, false)] {
        let (m, w) = fixture("DELETE");
        {
            let mut s = m.0.lock().unwrap();
            s.cfg.enabled = enabled;
            s.cfg.uid.clear();
            if !bound { s.ctx.record.as_mut().unwrap().aggregate_record_id = None; }
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        if enabled || bound {
            assert!(s.updates.is_empty());
            assert!(matches!(s.outcomes[0], SyncTaskOutcome::Retry { .. }));
        } else {
            assert_eq!(s.updates[0].sync_status, "LOCAL_ONLY");
            assert!(s.updates[0].mark_deleted);
        }
    }
}

#[tokio::test]
async fn continuous_pause_strict_boundary() {
    for minutes in [4319, 4320, 4321] {
        let (m, w) = fixture("EXPIRE_DELETE");
        {
            let mut s = m.0.lock().unwrap();
            let start = s.ctx.db_now - Duration::minutes(minutes);
            s.ctx.pause_window.as_mut().unwrap().paused_at = start;
            s.rows.push(row("rid"));
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
        if minutes > 4320 {
            assert_eq!(s.calls, ["reserve", "domain", "list", "delete", "list"]);
            assert!(s.updates[0].mark_deleted && s.updates[0].clear_pause_window);
        } else {
            assert!(s.calls.is_empty() && s.updates.is_empty());
        }
    }
}

#[tokio::test]
async fn resumed_then_repaused() {
    let (m, w) = fixture("EXPIRE_DELETE");
    m.0.lock().unwrap().ctx.pause_window.as_mut().unwrap().id += 1;
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert!(s.calls.is_empty() && s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
}

#[tokio::test]
async fn ownership_conflicts() {
    for rows in [vec![row("other")], vec![row("rid"), row("other")]] {
        let (m, w) = fixture("EXPIRE_DELETE");
        m.0.lock().unwrap().rows = rows;
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        assert_eq!(s.calls, ["reserve", "domain", "list"]);
        assert!(s.updates.is_empty());
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
    }
}

fn ordinary(s: &mut State) {
    let mut payload: Value = serde_json::from_str(s.task.request_payload.as_ref().unwrap()).unwrap();
    payload.as_object_mut().unwrap().remove("pauseWindow");
    s.task.request_payload = Some(payload.to_string());
    let r = s.ctx.record.as_mut().unwrap();
    r.status = 2;
    r.expire_time = Some(s.task.create_time);
}

#[tokio::test]
async fn peer_protection() {
    for paused in [true, false] {
        let (m, w) = fixture("EXPIRE_DELETE");
        {
            let mut s = m.0.lock().unwrap();
            s.ctx.has_reassigned_peer = true;
            if !paused { ordinary(&mut s); }
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        assert!(s.calls.is_empty());
        assert!(s.updates.is_empty());
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
    }
}

#[tokio::test]
async fn renewed_after_enqueue() {
    let (m, w) = fixture("EXPIRE_DELETE");
    {
        let mut s = m.0.lock().unwrap();
        ordinary(&mut s);
        s.task.create_time -= Duration::seconds(1);
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert!(s.calls.is_empty() && s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
}

#[tokio::test]
async fn incomplete_page_never_authorizes_delete() {
    let (m, w) = fixture("EXPIRE_DELETE");
    m.0.lock().unwrap().incomplete = true;
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["reserve", "domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(&s.outcomes[0], SyncTaskOutcome::Retry { next_run_at, .. }
        if *next_run_at == s.ctx.db_now + Duration::seconds(60)));
}

#[tokio::test]
async fn lost_fence() {
    for apply in [true, false] {
        let (m, w) = fixture("CREATE");
        {
            let mut s = m.0.lock().unwrap();
            s.lose_apply = apply;
            s.lose_complete = !apply;
        }
        assert_eq!(w.drain_once().await.unwrap(), 0);
        let s = m.0.lock().unwrap();
        assert!(s.outcomes.is_empty());
        assert_eq!(s.updates.is_empty(), apply);
    }
}

#[tokio::test]
async fn pause_switch_before_and_after_claim() {
    for before in [true, false] {
        let (m, w) = fixture("CREATE");
        {
            let mut s = m.0.lock().unwrap();
            s.paused = before;
            s.pause_after_claim = !before;
        }
        assert_eq!(w.drain_once().await.unwrap(), 0);
        let s = m.0.lock().unwrap();
        assert_eq!(s.claims, usize::from(!before));
        assert!(s.calls.is_empty() && s.updates.is_empty() && s.outcomes.is_empty());
    }
}

#[tokio::test]
async fn cleanup_ticks() {
    let (m, _) = fixture("CREATE");
    let repo = m.as_ref();
    assert_eq!(crate::run_paused_cleanup_tick(repo, repo).await.unwrap(), 2);
    assert_eq!(crate::run_expiry_cleanup_tick(repo, repo).await.unwrap(), 3);
    m.0.lock().unwrap().paused = true;
    assert_eq!(crate::run_paused_cleanup_tick(repo, repo).await.unwrap(), 0);
    assert_eq!(crate::run_expiry_cleanup_tick(repo, repo).await.unwrap(), 0);
    assert_eq!(crate::run_stale_reaper_tick(repo).await.unwrap(), 1);
}

#[tokio::test]
async fn resume_during_upstream_lookup_cancels_delete() {
    let (m, w) = fixture("EXPIRE_DELETE");
    {
        let mut s = m.0.lock().unwrap();
        s.rows.push(row("rid"));
        s.resume_during_list = true;
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["reserve", "domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
}

#[tokio::test]
async fn renewal_or_resume_wins_at_reservation() {
    for paused in [true, false] {
        let (m, w) = fixture("EXPIRE_DELETE");
        {
            let mut s = m.0.lock().unwrap();
            if !paused { ordinary(&mut s); }
            s.rows.push(row("rid"));
            s.reservation = DestructiveReserveResult::StaleCancelled("renewed".into());
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        assert_eq!(s.calls, ["reserve"]);
        assert!(s.updates.is_empty());
        assert!(matches!(&s.outcomes[0], SyncTaskOutcome::Success { message } if message == "renewed"));
    }
}

#[tokio::test]
async fn delete_obeys_reservation_before_lookup() {
    for result in [
        DestructiveReserveResult::Reserved,
        DestructiveReserveResult::OwnershipConflict("reassigned".into()),
        DestructiveReserveResult::LeaseLost,
    ] {
        let (m, w) = fixture("DELETE");
        {
            let mut s = m.0.lock().unwrap();
            s.rows.push(row("rid"));
            s.reservation = result.clone();
        }
        let completed = w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        if result == DestructiveReserveResult::Reserved {
            assert_eq!(s.calls, ["reserve", "domain", "list", "delete", "list"]);
            assert!(s.updates[0].mark_deleted);
            assert_eq!(completed, 1);
        } else {
            assert_eq!(s.calls, ["reserve"]);
            assert!(s.updates.is_empty());
            if result == DestructiveReserveResult::LeaseLost {
                assert!(s.outcomes.is_empty());
                assert_eq!(completed, 0);
            } else {
                assert!(matches!(&s.outcomes[0], SyncTaskOutcome::Dead { error } if error == "reassigned"));
            }
        }
    }
}

#[tokio::test]
async fn archived_cleanup_requires_matching_snapshot_and_unique_binding() {
    for case in ["valid", "active", "owner", "binding", "duplicate"] {
        let (m, w) = fixture("DELETED_CLEANUP");
        {
            let mut s = m.0.lock().unwrap();
            let r = s.ctx.record.as_mut().unwrap();
            if case != "active" { r.del_flag = "2".into(); }
            if case == "owner" { r.user_id += 1; }
            if case == "binding" { r.aggregate_record_id = Some("new".into()); }
            s.rows.push(row("rid"));
            if case == "duplicate" { s.rows.push(row("other")); }
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        if case == "valid" {
            assert_eq!(s.calls, ["reserve", "domain", "list", "delete", "list"]);
            assert!(s.rows.is_empty() && s.updates[0].mark_deleted);
            assert_eq!(s.updates[0].sync_status, "SYNCED");
            assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
        } else {
            assert!(!s.calls.iter().any(|call| call == "delete"));
            assert!(s.updates.is_empty());
            assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
        }
    }
}

#[tokio::test]
async fn stale_pause_after_resume_and_pending_deletion_skip_writes() {
    for pending in [false, true] {
        let (m, w) = fixture("PAUSE");
        {
            let mut s = m.0.lock().unwrap();
            s.task.attempts = 2;
            let r = s.ctx.record.as_mut().unwrap();
            r.status = RECORD_STATUS_ENABLED;
            if pending { r.pending_delete_task_id = Some(8); } else { r.record_version += 1; }
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        assert!(s.calls.is_empty() && s.updates.is_empty());
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
    }
}

#[tokio::test]
async fn first_update_reconciles_ambiguous_create() {
    let (m, w) = fixture("UPDATE");
    {
        let mut s = m.0.lock().unwrap();
        let r = s.ctx.record.as_mut().unwrap();
        r.aggregate_record_id = None;
        r.sync_status = RECORD_SYNC_CREATING.into();
        s.rows.push(row("rid"));
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list", "0"]);
    assert_eq!(s.updates[0].aggregate_record_id.as_deref(), Some("rid"));
    assert_eq!(s.updates[0].sync_status, "QUEUED");
    assert_eq!(s.updates[1].sync_status, "SYNCED");
}

#[tokio::test]
async fn unknown_total_blocks_create_and_delete() {
    for op in ["CREATE", "DELETE", "EXPIRE_DELETE"] {
        let (m, w) = fixture(op);
        {
            let mut s = m.0.lock().unwrap();
            s.total_known = false;
            if op != "CREATE" { s.rows.push(row("rid")); }
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        assert_eq!(s.calls.last().unwrap(), "list");
        assert!(s.calls.iter().all(|c| matches!(c.as_str(), "list" | "reserve" | "domain")));
        assert!(s.updates.is_empty());
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Retry { .. }));
    }
}

#[tokio::test]
async fn expired_status_or_database_deadline_never_enables() {
    for op in ["CREATE", "UPDATE", "RESUME", "FORCE_REPAIR"] {
        for status in [RECORD_STATUS_ENABLED, RECORD_STATUS_EXPIRED] {
            let (m, w) = fixture(op);
            {
                let mut s = m.0.lock().unwrap();
                let now = s.ctx.db_now;
                let r = s.ctx.record.as_mut().unwrap();
                r.status = status;
                r.expire_time = (status == RECORD_STATUS_ENABLED).then_some(now);
            }
            w.drain_once().await.unwrap();
            let s = m.0.lock().unwrap();
            assert!(s.write_statuses.iter().all(|st| st.as_deref() == Some("0")));
            match op {
                "RESUME" => assert!(s.calls.is_empty() && s.updates.is_empty()),
                "CREATE" => assert_eq!(s.calls, ["domain", "list", "create", "0"]),
                _ => assert_eq!(s.calls, ["domain", "update", "0"]),
            }
            assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
        }
    }
}

#[tokio::test]
async fn upstream_zone_name_mismatch_blocks_all_ops() {
    for op in ["CREATE", "UPDATE", "PAUSE", "RESUME", "DELETE", "EXPIRE_DELETE"] {
        for zone_name in [None, Some("other.org".into())] {
            let (m, w) = fixture(op);
            {
                let mut s = m.0.lock().unwrap();
                s.zone_name = zone_name;
                s.rows.push(row("rid"));
            }
            w.drain_once().await.unwrap();
            let s = m.0.lock().unwrap();
            assert!(s.calls.iter().all(|c| matches!(c.as_str(), "reserve" | "domain")));
            assert!(s.updates.is_empty());
            assert!(matches!(&s.outcomes[0], SyncTaskOutcome::Dead { error }
                if error == "域名归属校验失败，拒绝操作上游DNS"));
        }
    }
}

#[tokio::test]
async fn create_attempt_one_refuses_preexisting_unowned_record() {
    let (m, w) = fixture("CREATE");
    m.0.lock().unwrap().rows.push(row("preexisting"));
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
}

#[tokio::test]
async fn reconcile_checks_line_and_handles_db_duplicate_id_conflict() {
    let (m, w) = fixture("UPDATE");
    {
        let mut s = m.0.lock().unwrap();
        let r = s.ctx.record.as_mut().unwrap();
        r.aggregate_record_id = None;
        r.sync_status = RECORD_SYNC_CREATING.into();
        let mut wrong_line = row("rid");
        wrong_line.line = "telecom".into();
        s.rows.push(wrong_line);
    }
    w.drain_once().await.unwrap();
    {
        let s = m.0.lock().unwrap();
        assert_eq!(s.calls, ["domain", "list"]);
        assert!(s.updates.is_empty());
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
    }

    // Duplicate DB ID conflict MUST fail DEAD BEFORE touching upstream record status!
    let (m, w) = fixture("UPDATE");
    {
        let mut s = m.0.lock().unwrap();
        let r = s.ctx.record.as_mut().unwrap();
        r.aggregate_record_id = None;
        r.sync_status = RECORD_SYNC_CREATING.into();
        s.rows.push(row("rid"));
        s.conflict_apply = true;
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
}

#[tokio::test]
async fn retry_after_pre_create_failure_and_unbound_update_never_adopt_unowned() {
    // Attempt 1 fails at get_domain before create_record is ever reached; attempt 2 must still refuse pre-existing row!
    let (m, w) = fixture("CREATE");
    {
        let mut s = m.0.lock().unwrap();
        s.fail_domain_once = true;
        s.rows.push(row("preexisting"));
    }
    w.drain_once().await.unwrap();
    {
        let mut s = m.0.lock().unwrap();
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Retry { .. }));
        assert_eq!(s.ctx.record.as_ref().unwrap().sync_status, "QUEUED");
        s.task.attempts += 1;
    }
    w.drain_once().await.unwrap();
    {
        let s = m.0.lock().unwrap();
        assert_eq!(s.calls, ["domain", "domain", "list"]);
        assert!(s.updates.is_empty());
        assert!(matches!(s.outcomes[1], SyncTaskOutcome::Dead { .. }));
    }

    // Unbound UPDATE without CREATING marker also refuses pre-existing upstream row.
    let (m, w) = fixture("UPDATE");
    {
        let mut s = m.0.lock().unwrap();
        s.ctx.record.as_mut().unwrap().aggregate_record_id = None;
        s.rows.push(row("preexisting"));
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
}

#[tokio::test]
async fn expiry_during_upstream_update_triggers_compensating_disable() {
    let (m, w) = fixture("RESUME");
    {
        let mut s = m.0.lock().unwrap();
        let r = s.ctx.record.as_mut().unwrap();
        r.status = RECORD_STATUS_ENABLED;
        r.expire_time = Some(Utc::now() + Duration::milliseconds(60));
        s.delay_update_ms = 110;
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "update", "0"]);
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
}

#[tokio::test]
async fn pause_switch_after_list_never_persists_creating_marker() {
    let (m, w) = fixture("CREATE");
    m.0.lock().unwrap().pause_after_list = true;
    assert_eq!(w.drain_once().await.unwrap(), 0);
    {
        let mut s = m.0.lock().unwrap();
        assert_eq!(s.ctx.record.as_ref().unwrap().sync_status, "QUEUED");
        assert!(s.updates.is_empty());
        // Unpause and inject an unrelated upstream record: attempt 2 MUST refuse adoption!
        s.paused = false;
        s.task.attempts += 1;
        s.rows.push(row("unowned"));
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list", "domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Dead { .. }));
}

#[tokio::test]
async fn pause_on_unbound_creating_record_reconciles_or_preserves_marker() {
    // Case 1: upstream row surfaced -> PAUSE binds ID first and disables upstream.
    let (m, w) = fixture("PAUSE");
    {
        let mut s = m.0.lock().unwrap();
        let r = s.ctx.record.as_mut().unwrap();
        r.aggregate_record_id = None;
        r.sync_status = RECORD_SYNC_CREATING.into();
        s.rows.push(row("rid"));
    }
    w.drain_once().await.unwrap();
    {
        let s = m.0.lock().unwrap();
        assert_eq!(s.calls, ["domain", "list", "0"]);
        assert_eq!(s.updates[0].aggregate_record_id.as_deref(), Some("rid"));
        assert_eq!(s.updates.last().unwrap().sync_status, "SYNCED");
    }

    // Case 2: upstream row absent -> PAUSE keeps CREATING marker intact (does not overwrite with SYNCED).
    let (m, w) = fixture("PAUSE");
    {
        let mut s = m.0.lock().unwrap();
        let r = s.ctx.record.as_mut().unwrap();
        r.aggregate_record_id = None;
        r.sync_status = RECORD_SYNC_CREATING.into();
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list"]);
    assert!(s.updates.is_empty());
    assert_eq!(s.ctx.record.as_ref().unwrap().sync_status, RECORD_SYNC_CREATING);
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Success { .. }));
}

#[tokio::test]
async fn resume_retry_after_midflight_expiry_compensation_failure_still_disables() {
    let (m, w) = fixture("RESUME");
    {
        let mut s = m.0.lock().unwrap();
        let r = s.ctx.record.as_mut().unwrap();
        r.status = RECORD_STATUS_ENABLED;
        r.expire_time = Some(Utc::now() + Duration::milliseconds(50));
        s.delay_status_ms = 100;
        s.fail_disable_once = true;
    }
    // Attempt 1: enables ("1"), expires during the call, compensating disable ("0") fails transiently -> Retry.
    w.drain_once().await.unwrap();
    {
        let mut s = m.0.lock().unwrap();
        assert_eq!(s.calls, ["domain", "update", "1", "0"]);
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Retry { .. }));
        s.task.attempts += 1;
    }
    // Attempt 2: record is now expired, but attempts > 1 MUST NOT skip; it disables upstream cleanly!
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "update", "1", "0", "domain", "update", "0"]);
    assert!(matches!(s.outcomes[1], SyncTaskOutcome::Success { .. }));
}

#[tokio::test]
async fn presend_adapter_failure_never_persists_creating_or_adopts_unowned() {
    let (m, w) = fixture("CREATE");
    m.0.lock().unwrap().fail_presend_create_once = true;
    w.drain_once().await.unwrap();
    {
        let mut s = m.0.lock().unwrap();
        assert_eq!(s.ctx.record.as_ref().unwrap().sync_status, "QUEUED");
        assert!(s.updates.is_empty());
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Retry { .. }));
        s.task.attempts += 1;
        s.rows.push(row("unowned"));
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["domain", "list", "domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(s.outcomes[1], SyncTaskOutcome::Dead { .. }));
}

#[tokio::test]
async fn disabled_aggregate_dns_preserves_creating_marker_on_pause_and_sync() {
    for op in ["PAUSE", "CREATE", "UPDATE"] {
        let (m, w) = fixture(op);
        {
            let mut s = m.0.lock().unwrap();
            s.cfg.enabled = false;
            let r = s.ctx.record.as_mut().unwrap();
            r.aggregate_record_id = None;
            r.sync_status = RECORD_SYNC_CREATING.into();
        }
        w.drain_once().await.unwrap();
        let s = m.0.lock().unwrap();
        assert!(s.updates.is_empty(), "{op} must not overwrite CREATING with LOCAL_ONLY");
        assert_eq!(s.ctx.record.as_ref().unwrap().sync_status, RECORD_SYNC_CREATING);
        assert!(matches!(s.outcomes[0], SyncTaskOutcome::Retry { .. }));
    }
}

#[tokio::test]
async fn contradictory_smaller_total_blocks_delete() {
    let (m, w) = fixture("EXPIRE_DELETE");
    {
        let mut s = m.0.lock().unwrap();
        s.rows.push(row("rid"));
        s.rows.push(row("other"));
        s.total_override = Some(1);
    }
    w.drain_once().await.unwrap();
    let s = m.0.lock().unwrap();
    assert_eq!(s.calls, ["reserve", "domain", "list"]);
    assert!(s.updates.is_empty());
    assert!(matches!(s.outcomes[0], SyncTaskOutcome::Retry { .. }));
}

#[tokio::test]
async fn invalid_domain_never_touches_upstream() {
    for op in ["CREATE", "UPDATE", "RESUME", "PAUSE", "DELETE", "EXPIRE_DELETE", "DELETED_CLEANUP"] {
        for name in [None, Some(" "), Some("other.org"), Some("example.org")] {
            let (m, w) = fixture(op);
            {
                let mut s = m.0.lock().unwrap();
                s.ctx.domain_name = name.map(String::from);
                if name == Some("example.org") {
                    s.ctx.record.as_mut().unwrap().fqdn = "other.example.org".into();
                }
            }
            w.drain_once().await.unwrap();
            let s = m.0.lock().unwrap();
            assert!(s.calls.is_empty() && s.updates.is_empty());
            assert!(matches!(&s.outcomes[0], SyncTaskOutcome::Dead { error }
                if error == "域名归属校验失败，拒绝操作上游DNS"));
        }
    }
}

#[tokio::test]
async fn stopped_supervisor_does_not_claim_dns_work() {
    let (repo, worker) = fixture(SYNC_OP_UPDATE);
    let (_signal, stop) = tokio::sync::watch::channel(true);
    assert_eq!(worker.drain_until_stopped(10, &stop).await.unwrap(), 0);
    assert_eq!(repo.0.lock().unwrap().claims, 0);
}
