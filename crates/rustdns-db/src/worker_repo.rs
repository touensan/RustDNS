use std::collections::HashMap;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use rustdns_core::{dns_models::*, error::{AppError, AppResult}, repos::SyncWorkerRepo};
use sqlx::{MySql, QueryBuilder, Row};
use crate::{MySqlRepo, db, rows::DecodeRow, dns_write::{clear_window, enqueue, identity, log, record, same_identity, window}};

fn seconds(value: u64) -> AppResult<i64> {
    i64::try_from(value).ok().filter(|v| *v > 0)
        .ok_or_else(|| AppError::BadRequest("租约时长无效".into()))
}

#[async_trait]
impl SyncWorkerRepo for MySqlRepo {

    async fn try_acquire_job_lease(&self, job_key: &str, owner: [u8; 16], lease_secs: u64) -> AppResult<Option<ClaimedJobLease>> {
        if job_key.is_empty() || job_key.len() > 160 { return Err(AppError::BadRequest("任务标识无效".into())) }
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("INSERT INTO `rustdns_job_lease` (`job_key`) VALUES (?) ON DUPLICATE KEY UPDATE `job_key`=VALUES(`job_key`)")
            .bind(job_key.as_bytes()).execute(&mut *tx).await.map_err(db)?;
        let changed = sqlx::query("UPDATE `rustdns_job_lease` SET `owner`= ?,`fencing_token`=`fencing_token`+1,
            `lease_until`=TIMESTAMPADD(SECOND,?,UTC_TIMESTAMP(6)) WHERE `job_key`=? AND (`lease_until` IS NULL OR `lease_until`<=UTC_TIMESTAMP(6))")
            .bind(owner.to_vec()).bind(seconds(lease_secs)?).bind(job_key.as_bytes()).execute(&mut *tx).await.map_err(db)?;
        if changed.rows_affected() == 0 { return Ok(None) }
        let (fencing_token, until): (u64, NaiveDateTime) = sqlx::query_as("SELECT `fencing_token`,`lease_until` FROM `rustdns_job_lease` WHERE `job_key`=?")
            .bind(job_key.as_bytes()).fetch_one(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(Some(ClaimedJobLease { job_key: job_key.into(), owner, fencing_token, lease_until: until.and_utc() }))
    }

    async fn renew_job_lease(&self, job_key: &str, owner: [u8; 16], fencing_token: u64, lease_secs: u64) -> AppResult<bool> {
        Ok(sqlx::query("UPDATE `rustdns_job_lease` SET `lease_until`=TIMESTAMPADD(SECOND,?,UTC_TIMESTAMP(6))
            WHERE `job_key`=? AND `owner`=? AND `fencing_token`=? AND `lease_until`>UTC_TIMESTAMP(6)")
            .bind(seconds(lease_secs)?).bind(job_key.as_bytes()).bind(owner.to_vec()).bind(fencing_token)
            .execute(&self.pool).await.map_err(db)?.rows_affected() == 1)
    }

    async fn release_job_lease(&self, job_key: &str, owner: [u8; 16], fencing_token: u64) -> AppResult<()> {
        sqlx::query("UPDATE `rustdns_job_lease` SET `owner`=NULL,`lease_until`=NULL WHERE `job_key`=? AND `owner`=? AND `fencing_token`=?")
            .bind(job_key.as_bytes()).bind(owner.to_vec()).bind(fencing_token).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn claim_due_sync_tasks(&self, owner: [u8; 16], limit: u32, lease_secs: u64) -> AppResult<Vec<ClaimedSyncTask>> {
        let duration = seconds(lease_secs)?;
        let candidates: Vec<(i64,u64,i64)> = sqlx::query_as("SELECT t.`id`,t.`fencing_token`,t.`record_id` FROM `dnsr1_dns_sync_task` t
            WHERE t.`status` IN ('PENDING','FAILED') AND t.`next_run_time`<=UTC_TIMESTAMP(6) AND t.`attempts`<t.`max_attempts`
            AND NOT EXISTS (SELECT 1 FROM `dnsr1_dns_sync_task` busy WHERE busy.`record_id`=t.`record_id` AND busy.`status`='RUNNING')
            ORDER BY `priority` DESC,`next_run_time`,`id` LIMIT ?")
            .bind(limit).fetch_all(&self.pool).await.map_err(db)?;
        let mut tasks = Vec::new();
        for (id, previous, record_id) in candidates {
            let mut tx = self.pool.begin().await.map_err(db)?;
            // Serialize claimers even when no RUNNING row exists under READ COMMITTED.
            sqlx::query("SELECT `id` FROM `dnsr1_dns_record` WHERE `id`=? FOR UPDATE")
                .bind(record_id).fetch_optional(&mut *tx).await.map_err(db)?;
            if sqlx::query("SELECT `id` FROM `dnsr1_dns_sync_task` WHERE `record_id`=? AND `status`='RUNNING' LIMIT 1 FOR UPDATE")
                .bind(record_id).fetch_optional(&mut *tx).await.map_err(db)?.is_some() { continue }
            let result = sqlx::query("UPDATE `dnsr1_dns_sync_task` SET `status`='RUNNING',`attempts`=`attempts`+1,
                `lease_owner`= ?,`lease_until`=TIMESTAMPADD(SECOND,?,UTC_TIMESTAMP(6)),`fencing_token`=`fencing_token`+1,
                `update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `fencing_token`=? AND `status` IN ('PENDING','FAILED')
                AND `next_run_time`<=UTC_TIMESTAMP(6) AND `attempts`<`max_attempts`")
                .bind(owner.to_vec()).bind(duration).bind(id).bind(previous).execute(&mut *tx).await.map_err(db)?;
            if result.rows_affected() == 0 { continue }
            let row = sqlx::query("SELECT * FROM `dnsr1_dns_sync_task` WHERE `id`=? FOR UPDATE")
                .bind(id).fetch_one(&mut *tx).await.map_err(db)?;
            tasks.push(ClaimedSyncTask {
                id, owner,
                record_version: row.try_get("record_version").map_err(db)?,
                record_id: row.try_get("record_id").map_err(db)?,
                record_no: row.try_get("record_no").map_err(db)?,
                operation: row.try_get("operation").map_err(db)?,
                priority: row.try_get("priority").map_err(db)?,
                attempts: row.try_get("attempts").map_err(db)?,
                max_attempts: row.try_get("max_attempts").map_err(db)?,
                request_payload: row.try_get("request_payload").map_err(db)?,
                fencing_token: row.try_get("fencing_token").map_err(db)?,
                lease_until: row.try_get::<NaiveDateTime,_>("lease_until").map_err(db)?.and_utc(),
                create_time: row.try_get::<NaiveDateTime,_>("create_time").map_err(db)?.and_utc(),
            });
            tx.commit().await.map_err(db)?;
        }
        Ok(tasks)
    }

    async fn renew_sync_task_lease(&self, task_id: i64, owner: [u8; 16], fencing_token: u64, lease_secs: u64) -> AppResult<bool> {
        Ok(sqlx::query("UPDATE `dnsr1_dns_sync_task` SET `lease_until`=TIMESTAMPADD(SECOND,?,UTC_TIMESTAMP(6))
            WHERE `id`=? AND `status`='RUNNING' AND `lease_owner`=? AND `fencing_token`=? AND `lease_until`>UTC_TIMESTAMP(6)")
            .bind(seconds(lease_secs)?).bind(task_id).bind(owner.to_vec()).bind(fencing_token)
            .execute(&self.pool).await.map_err(db)?.rows_affected() == 1)
    }

    // A terminal failure may follow an ambiguous upstream deletion. Keep its reservation.
    async fn complete_sync_task(&self, cmd: CompleteSyncTaskCmd) -> AppResult<bool> {
        let (status, error, next, raise, message) = match cmd.outcome {
            SyncTaskOutcome::Success { message } => (SYNC_STATUS_SUCCESS, None, None, None, Some(message)),
            SyncTaskOutcome::Retry { next_run_at, error, raise_max_attempts_to } =>
                (SYNC_STATUS_FAILED, Some(error), Some(next_run_at.naive_utc()), raise_max_attempts_to, None),
            SyncTaskOutcome::Dead { error } => (SYNC_STATUS_DEAD, Some(error), None, None, None),
        };
        // Match the record -> task order of claims and the CREATING barrier.
        // Look up the immutable record id outside the transaction so no stale
        // consistent snapshot can predate our record lock.
        let id:Option<i64>=sqlx::query_scalar("SELECT record_id FROM dnsr1_dns_sync_task WHERE id=?")
            .bind(cmd.task_id).fetch_optional(&self.pool).await.map_err(db)?;
        let Some(id)=id else { return Ok(false); };
        let mut tx=self.pool.begin().await.map_err(db)?;
        sqlx::query("SELECT id FROM dnsr1_dns_record WHERE id=? FOR UPDATE")
            .bind(id).fetch_optional(&mut *tx).await.map_err(db)?;
        let result=sqlx::query("UPDATE `dnsr1_dns_sync_task` SET `max_attempts`=GREATEST(`max_attempts`,COALESCE(?,0)),
            `status`=IF(?='FAILED' AND `attempts`>=`max_attempts`,'DEAD',?),`last_error`=?,`remark`=LEFT(?,500),
            `next_run_time`=COALESCE(?,`next_run_time`),`lease_owner`=NULL,`lease_until`=NULL,`update_by`=?,`update_time`=UTC_TIMESTAMP(6)
            WHERE `record_id`=? AND `id`=? AND `status`='RUNNING' AND `lease_owner`=? AND `fencing_token`=? AND `lease_until`>UTC_TIMESTAMP(6)")
            .bind(raise).bind(status).bind(status).bind(error.as_deref().map(crate::audit_text)).bind(message.as_deref().map(crate::audit_text)).bind(next).bind(cmd.operator)
            .bind(id).bind(cmd.task_id).bind(cmd.owner.to_vec()).bind(cmd.fencing_token)
            .execute(&mut *tx).await.map_err(db)?;
        if result.rows_affected()!=1 {return Ok(false);}
        crate::reconciliation::finish(&mut tx,cmd.task_id).await?;
        tx.commit().await.map_err(db)?;
        Ok(true)
    }

    async fn reap_expired_running_tasks(&self, limit: u32) -> AppResult<u64> {
        let tasks:Vec<(i64,i64,u64)>=sqlx::query_as("SELECT id,record_id,fencing_token FROM dnsr1_dns_sync_task
            WHERE status='RUNNING' AND lease_until<=UTC_TIMESTAMP(6) ORDER BY lease_until,id LIMIT ?")
            .bind(limit).fetch_all(&self.pool).await.map_err(db)?;
        let mut count=0;
        for (task,record_id,token) in tasks {
            let mut tx=self.pool.begin().await.map_err(db)?;
            sqlx::query("SELECT id FROM dnsr1_dns_record WHERE id=? FOR UPDATE")
                .bind(record_id).fetch_optional(&mut *tx).await.map_err(db)?;
            let changed=sqlx::query("UPDATE dnsr1_dns_sync_task SET status=IF(attempts>=max_attempts,'DEAD','FAILED'),
                lease_owner=NULL,lease_until=NULL,last_error='lease expired',next_run_time=UTC_TIMESTAMP(6),update_time=UTC_TIMESTAMP(6)
                WHERE id=? AND record_id=? AND fencing_token=? AND status='RUNNING' AND lease_until<=UTC_TIMESTAMP(6)")
                .bind(task).bind(record_id).bind(token).execute(&mut *tx).await.map_err(db)?;
            if changed.rows_affected()!=1 {continue;}
            crate::reconciliation::finish(&mut tx,task).await?;
            tx.commit().await.map_err(db)?;
            count+=1;
        }
        Ok(count)
    }

    async fn load_sync_execution_context(&self, task_id: i64) -> AppResult<Option<SyncExecutionContext>> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let task: Option<(i64,NaiveDateTime)> = sqlx::query_as("SELECT `record_id`,UTC_TIMESTAMP(6) FROM `dnsr1_dns_sync_task` WHERE `id`=?")
            .bind(task_id).fetch_optional(&mut *tx).await.map_err(db)?;
        let Some((id, now)) = task else { return Ok(None) };
        let item = record(&mut tx, id, false).await?;
        let pause_window = window(&mut tx, id, false).await?;
        let mut domain = None;
        let mut has_reassigned_peer = false;
        if let Some(r) = &item {
            domain = sqlx::query_as::<_, (Option<String>,Option<String>,Option<String>)>("SELECT `domain_name`,`aggregate_domain_id`,`provider_code`
                FROM `dnsr1_domain` WHERE `id`=? AND `tenant_id`=?")
                .bind(r.domain_id).bind(r.tenant_id).fetch_optional(&mut *tx).await.map_err(db)?;
            has_reassigned_peer = sqlx::query("SELECT `id` FROM `dnsr1_dns_record`
                WHERE `fqdn`=? AND `id`<>? AND (`id`>? OR `del_flag`='0') LIMIT 1")
                .bind(&r.fqdn).bind(id).bind(id).fetch_optional(&mut *tx).await.map_err(db)?.is_some();
        }
        tx.commit().await.map_err(db)?;
        let (domain_name, domain_aggregate_id, domain_provider_code) = domain.unwrap_or_default();
        Ok(Some(SyncExecutionContext { task_id, record: item, domain_name, domain_aggregate_id, domain_provider_code,
            pause_window, has_reassigned_peer, db_now: now.and_utc() }))
    }

    async fn reserve_destructive_sync(
        &self, task_id: i64, owner: [u8; 16], fencing_token: u64, record_id: i64,
        pause_window_id: Option<i64>, expected_dns_id: Option<&str>, allow_archived: bool,
    ) -> AppResult<DestructiveReserveResult> {
        use DestructiveReserveResult::*;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let item = record(&mut tx, record_id, true).await?;
        let task: Option<(String, String, u64, NaiveDateTime, NaiveDateTime)> = sqlx::query_as(
            "SELECT `operation`,`record_no`,`record_version`,`create_time`,`lease_until` FROM `dnsr1_dns_sync_task`
             WHERE `id`=? AND `status`='RUNNING' AND `lease_owner`=? AND `fencing_token`=?
             AND `lease_until`>UTC_TIMESTAMP(6) AND `record_id`=? FOR UPDATE")
            .bind(task_id).bind(owner.to_vec()).bind(fencing_token).bind(record_id)
            .fetch_optional(&mut *tx).await.map_err(db)?;
        let Some((op, number, task_version, created, until)) = task else { return Ok(LeaseLost) };
        let Some(r) = item else { return Ok(StaleCancelled("记录不存在".into())) };
        let expected_flag = if allow_archived { "2" } else { "0" };
        if r.record_no != number || r.del_flag != expected_flag
            || allow_archived != (op == SYNC_OP_DELETED_CLEANUP)
            || !matches!(op.as_str(), SYNC_OP_DELETE | SYNC_OP_EXPIRE_DELETE | SYNC_OP_DELETED_CLEANUP)
            || (pause_window_id.is_some() && op != SYNC_OP_EXPIRE_DELETE) {
            return Ok(StaleCancelled("记录归属或归档状态已变更".into()));
        }
        if r.pending_delete_task_id.is_some_and(|id| id != task_id) {
            return Ok(OwnershipConflict("记录已有其他待执行删除任务".into()));
        }
        if task_version > 0 && r.record_version != task_version && r.pending_delete_task_id != Some(task_id) {
            // Detach only this cancelled task from an unchanged pause window (preserves original paused_at for re-enqueue;
            // paid renewal already replaced the old window row with a new id so this UPDATE is a safe no-op on renewed records).
            if let Some(wid) = pause_window_id {
                sqlx::query("UPDATE `dnsr1_dns_pause_window` SET `task_id`=NULL WHERE `id`=? AND `record_id`=? AND `task_id`=?")
                    .bind(wid).bind(record_id).bind(task_id).execute(&mut *tx).await.map_err(db)?;
                tx.commit().await.map_err(db)?;
            }
            return Ok(StaleCancelled("记录已被续费或修改，清理任务已失效".into()));
        }
        if sqlx::query("SELECT `id` FROM `dnsr1_dns_record` WHERE `fqdn`=? AND `id`<>?
            AND (`id`>? OR `del_flag`='0') LIMIT 1 FOR UPDATE")
            .bind(&r.fqdn).bind(r.id).bind(r.id).fetch_optional(&mut *tx).await.map_err(db)?.is_some() {
            return Ok(OwnershipConflict("同名解析已重新分配或存在共享记录，保留上游资源待核验".into()));
        }
        if expected_dns_id.is_some_and(|id| r.aggregate_record_id.as_deref().unwrap_or("") != id) {
            return Ok(OwnershipConflict("聚合DNS同名记录与原记录ID不一致，需核验归属".into()));
        }
        let pause = if let Some(wid) = pause_window_id {
            sqlx::query("SELECT * FROM `dnsr1_dns_pause_window` WHERE `id`=? AND `record_id`=? AND `task_id`=? FOR UPDATE")
                .bind(wid).bind(record_id).bind(task_id).fetch_optional(&mut *tx).await.map_err(db)?
                .as_ref().map(DnsPauseWindowRecord::decode).transpose().map_err(db)?
        } else { None };
        let now: NaiveDateTime = sqlx::query_scalar("SELECT UTC_TIMESTAMP(6)")
            .fetch_one(&mut *tx).await.map_err(db)?;
        if until <= now { return Ok(LeaseLost) }
        if pause_window_id.is_some() {
            if r.status != RECORD_STATUS_PAUSED || r.del_flag != "0" || !pause.is_some_and(|w|
                same_identity(&w, &r) && w.paused_at < now.and_utc() - chrono::Duration::hours(72)) {
                return Ok(StaleCancelled("暂停清理已取消：归属或连续暂停时段已变更".into()));
            }
        } else if op == SYNC_OP_EXPIRE_DELETE && (r.status != RECORD_STATUS_EXPIRED
            || !r.expire_time.is_some_and(|exp| exp <= now.and_utc() && exp <= created.and_utc())) {
            return Ok(StaleCancelled("到期任务已失效：当前记录归属、状态或到期时间已变更".into()));
        }
        if r.pending_delete_task_id != Some(task_id) {
            sqlx::query("UPDATE `dnsr1_dns_record` SET `pending_delete_task_id`=?,`record_version`=`record_version`+1,
                `update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
                .bind(task_id).bind(record_id).execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        Ok(Reserved)
    }

    async fn apply_sync_record_update(&self, cmd: ApplySyncRecordUpdate) -> AppResult<bool> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let Some(r) = record(&mut tx, cmd.record_id, true).await? else { return Ok(false) };
        if r.record_no != cmd.record_no { return Ok(false) }
        let task: Option<(String, u64)> = sqlx::query_as(
            "SELECT `operation`,`record_version` FROM `dnsr1_dns_sync_task`
             WHERE `id`=? AND `status`='RUNNING' AND `lease_owner`=? AND `fencing_token`=?
             AND `lease_until`>UTC_TIMESTAMP(6) AND `record_id`=? AND `record_no`=? FOR UPDATE")
            .bind(cmd.task_id).bind(cmd.owner.to_vec()).bind(cmd.fencing_token).bind(r.id).bind(&r.record_no)
            .fetch_optional(&mut *tx).await.map_err(db)?;
        let Some((task_op, task_version)) = task else { return Ok(false) };
        if !cmd.mark_deleted && (r.del_flag != "0" || r.pending_delete_task_id.is_some()
            || (task_version > 0 && r.record_version > task_version)) {
            return Ok(false);
        }
        if cmd.mark_deleted && (r.del_flag == "0" || r.pending_delete_task_id.is_some())
            && r.pending_delete_task_id != Some(cmd.task_id) { return Ok(false) }
        if cmd.mark_deleted && task_op == SYNC_OP_EXPIRE_DELETE
            && r.del_flag == "0" && r.status != RECORD_STATUS_EXPIRED {
            let valid = window(&mut tx, r.id, true).await?.is_some_and(|w|
                w.task_id == Some(cmd.task_id) && same_identity(&w, &r) && r.status == RECORD_STATUS_PAUSED);
            if !valid { return Ok(false) }
        }
        if let Some(uid) = cmd.aggregate_record_id.as_deref().filter(|s| !s.trim().is_empty()) {
            let agg_domain: Option<String> = sqlx::query_scalar::<_, Option<String>>(
                "SELECT `aggregate_domain_id` FROM `dnsr1_domain` WHERE `id`=? LOCK IN SHARE MODE")
                .bind(r.domain_id).fetch_optional(&mut *tx).await.map_err(db)?.flatten()
                .filter(|s| !s.trim().is_empty());
            let clash = if let Some(agg_id) = agg_domain {
                sqlx::query("SELECT `id` FROM `dnsr1_dns_record`
                    WHERE `aggregate_record_id`=? AND `id`<>?
                      AND (`domain_id`=? OR `domain_id` IN (SELECT `id` FROM `dnsr1_domain` WHERE `aggregate_domain_id`=?))
                      AND (`del_flag`='0' OR `pending_delete_task_id` IS NOT NULL) LIMIT 1 FOR UPDATE")
                    .bind(uid).bind(r.id).bind(r.domain_id).bind(agg_id)
                    .fetch_optional(&mut *tx).await.map_err(db)?
            } else {
                sqlx::query("SELECT `id` FROM `dnsr1_dns_record`
                    WHERE `domain_id`=? AND `aggregate_record_id`=? AND `id`<>?
                      AND (`del_flag`='0' OR `pending_delete_task_id` IS NOT NULL) LIMIT 1 FOR UPDATE")
                    .bind(r.domain_id).bind(uid).bind(r.id)
                    .fetch_optional(&mut *tx).await.map_err(db)?
            };
            if clash.is_some() {
                return Err(AppError::Conflict("上游记录ID已绑定其他本地记录".into()));
            }
        }
        sqlx::query("UPDATE `dnsr1_dns_record` SET `aggregate_record_id`=COALESCE(?,`aggregate_record_id`),`sync_status`=?,
            `sync_error`=?,`del_flag`=IF(?,'2',`del_flag`),`active_fqdn`=IF(?,NULL,`active_fqdn`),
            `pending_delete_task_id`=IF(?,NULL,`pending_delete_task_id`),`record_version`=`record_version`+IF(?,1,0),
            `update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `record_no`=?")
            .bind(cmd.aggregate_record_id).bind(cmd.sync_status).bind(cmd.sync_error.as_deref().map(crate::audit_text)).bind(cmd.mark_deleted)
            .bind(cmd.mark_deleted).bind(cmd.mark_deleted).bind(cmd.mark_deleted)
            .bind(r.id).bind(&r.record_no).execute(&mut *tx).await.map_err(db)?;
        if cmd.clear_pause_window { clear_window(&mut tx, r.id).await?; }
        log(&mut tx, &r, &cmd.op_log_action, &cmd.operator, cmd.op_log_success,
            Some(&cmd.op_log_message), cmd.op_log_payload.as_deref()).await?;
        tx.commit().await.map_err(db)?;
        Ok(true)
    }

    async fn enqueue_due_paused_cleanups(&self, scan_limit: u32, max_enqueue: u32) -> AppResult<u64> {
        let ids: Vec<i64> = sqlx::query_scalar("SELECT w.`record_id` FROM `dnsr1_dns_pause_window` w
            WHERE w.`paused_at`<UTC_TIMESTAMP(6)-INTERVAL 72 HOUR AND w.`task_id` IS NULL
            AND NOT EXISTS (SELECT 1 FROM `dnsr1_dns_sync_task` t WHERE t.`record_id`=w.`record_id`
                AND t.`operation` IN ('DELETE','EXPIRE_DELETE') AND t.`status` IN ('PENDING','RUNNING','FAILED'))
            ORDER BY w.`paused_at`,w.`record_id` LIMIT ?")
            .bind(scan_limit).fetch_all(&self.pool).await.map_err(db)?;
        let mut count = 0;
        for id in ids {
            if count >= u64::from(max_enqueue) { break }
            let mut tx = self.pool.begin().await.map_err(db)?;
            let Some(r) = record(&mut tx, id, true).await? else { continue };
            let Some(w) = window(&mut tx, id, true).await? else { continue };
            if r.pending_delete_task_id.is_some() || r.del_flag != "0" || r.status != 1 || w.task_id.is_some() || !same_identity(&w, &r) { continue }
            if sqlx::query("SELECT `id` FROM `dnsr1_dns_sync_task` WHERE `record_id`=? AND `operation` IN ('DELETE','EXPIRE_DELETE')
                AND `status` IN ('PENDING','RUNNING','FAILED') LIMIT 1 FOR UPDATE")
                .bind(id).fetch_optional(&mut *tx).await.map_err(db)?.is_some() { continue }
            let mut r = r;
            r.record_version += 1;
            let payload = identity(&r, Some(w.id));
            let task = enqueue(&mut tx, &r, SYNC_OP_EXPIRE_DELETE, Some(&payload), "worker").await?;
            let result = sqlx::query("UPDATE `dnsr1_dns_pause_window` SET `task_id`=? WHERE `id`=? AND `record_id`=?
                AND `task_id` IS NULL AND `paused_at`<UTC_TIMESTAMP(6)-INTERVAL 72 HOUR")
                .bind(task).bind(w.id).bind(id).execute(&mut *tx).await.map_err(db)?;
            if result.rows_affected() != 1 { continue }
            sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`sync_status`='QUEUED',`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
                .bind(id).execute(&mut *tx).await.map_err(db)?;
            log(&mut tx, &r, "PAUSED_DELETE_QUEUED", "worker", true, None, Some(&payload)).await?;
            tx.commit().await.map_err(db)?;
            count += 1;
        }
        Ok(count)
    }

    async fn enqueue_due_expired_records(&self, batch_limit: u32, aggregate_enabled: bool, aggregate_ready: bool) -> AppResult<u64> {
        let ids: Vec<i64> = sqlx::query_scalar("SELECT `id` FROM `dnsr1_dns_record`
            WHERE `del_flag`='0' AND `pending_delete_task_id` IS NULL AND `status`<>2 AND `expire_time`<=UTC_TIMESTAMP(6) ORDER BY `expire_time`,`id` LIMIT ?")
            .bind(batch_limit).fetch_all(&self.pool).await.map_err(db)?;
        let mut count = 0;
        for id in ids {
            let mut tx = self.pool.begin().await.map_err(db)?;
            let Some(r) = record(&mut tx, id, true).await? else { continue };
            let local = r.aggregate_record_id.is_none() && !aggregate_enabled;
            let changed = sqlx::query("UPDATE `dnsr1_dns_record` SET `status`=2,`del_flag`=IF(?,'2','0'),
                `active_fqdn`=IF(?,NULL,`fqdn`),`record_version`=`record_version`+1,
                `sync_status`=IF(?,'LOCAL_ONLY','QUEUED'),`update_time`=UTC_TIMESTAMP(6)
                WHERE `id`=? AND `del_flag`='0' AND `pending_delete_task_id` IS NULL AND `status`<>2 AND `expire_time`<=UTC_TIMESTAMP(6)")
                .bind(local).bind(local).bind(local).bind(id).execute(&mut *tx).await.map_err(db)?;
            if changed.rows_affected() == 0 { continue }
            clear_window(&mut tx, id).await?;
            let mut r = r;
            r.record_version += 1;
            let payload = identity(&r, None);
            if !local {
                enqueue(&mut tx, &r, SYNC_OP_EXPIRE_DELETE, Some(&payload), "worker").await?;
            }
            let action = if local { "EXPIRE_LOCAL" } else { "EXPIRE_DELETE_QUEUED" };
            let note = (!local && !aggregate_ready).then_some("waiting for aggregate DNS");
            log(&mut tx, &r, action, "worker", true, note, Some(&payload)).await?;
            tx.commit().await.map_err(db)?;
            count += 1;
        }
        Ok(count)
    }

    async fn get_system_config_map(&self, tenant_id: i64, keys: &[&str]) -> AppResult<HashMap<String, String>> {
        if keys.is_empty() { return Ok(HashMap::new()) }
        let mut q = QueryBuilder::<MySql>::new("SELECT `config_key`,`config_value` FROM `dnsr1_system_config` WHERE `tenant_id`=");
        q.push_bind(tenant_id).push(" AND `config_key` IN (");
        let mut values = q.separated(",");
        for key in keys { values.push_bind((*key).to_owned()); }
        q.push(")");
        let rows = q.build_query_as::<(String,String)>().fetch_all(&self.pool).await.map_err(db)?;
        Ok(rows.into_iter().collect())
    }
}
