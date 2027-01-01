use crate::{
    MySqlRepo, db,
    system::{insert_registered_user, write_password},
};
use rustdns_core::{AppError, AppResult, AuthContext};
use rustdns_domain::mail::Settings;
use sqlx::{FromRow, MySqlConnection};
use subtle::ConstantTimeEq;

pub struct Proof {
    pub scope: [u8; 32],
    pub mac: [u8; 32],
}

fn invalid() -> AppError {
    AppError::BadRequest("邮箱验证码无效或已过期".into())
}

async fn consume(conn: &mut MySqlConnection, proof: Proof, version: i64) -> AppResult<()> {
    let mac:Option<Vec<u8>>=sqlx::query_scalar("SELECT answer_mac FROM rustdns_mail_challenge WHERE scope=? AND auth_version=? AND expires_at>UTC_TIMESTAMP(6) FOR UPDATE")
        .bind(proof.scope.as_slice()).bind(version).fetch_optional(&mut *conn).await.map_err(db)?;
    if !mac.is_some_and(|m| bool::from(m.as_slice().ct_eq(&proof.mac))) {
        return Err(invalid());
    }
    sqlx::query("DELETE FROM rustdns_mail_challenge WHERE scope=?")
        .bind(proof.scope.as_slice())
        .execute(conn)
        .await
        .map_err(db)?;
    Ok(())
}

async fn settings(conn: &mut MySqlConnection, tenant: i64, lock: bool) -> AppResult<Settings> {
    let query = "SELECT config_key,config_value FROM dnsr1_system_config WHERE tenant_id=? AND config_key LIKE 'mail.%'";
    let sql = if lock {
        format!("{query} LOCK IN SHARE MODE")
    } else {
        query.to_owned()
    };
    Ok(Settings(
        sqlx::query_as::<_, (String, String)>(&sql)
            .bind(tenant)
            .fetch_all(conn)
            .await
            .map_err(db)?
            .into_iter()
            .collect(),
    ))
}

async fn current(conn: &mut MySqlConnection, a: &AuthContext) -> AppResult<String> {
    if a.impersonator_user_id.is_some() {
        return Err(AppError::Forbidden("代登不能修改账号安全信息".into()));
    }
    let email:String=sqlx::query_scalar("SELECT LOWER(COALESCE(email,'')) FROM sys_user WHERE user_id=? AND status='0' AND del_flag='0' FOR UPDATE")
        .bind(a.user_id).fetch_one(&mut *conn).await.map_err(db)?;
    crate::billing::actor(conn, a).await?;
    Ok(email)
}

pub struct ProfileChange<'a> {
    pub nickname: &'a str,
    pub email: &'a str,
    pub phone: &'a str,
    pub sex: &'a str,
}

impl MySqlRepo {
    pub async fn mail_settings(&self, tenant: i64) -> AppResult<Settings> {
        let mut conn = self.pool.acquire().await.map_err(db)?;
        settings(&mut conn, tenant, false).await
    }

    pub async fn issue_mail_proof(&self, proof: Proof, version: i64) -> AppResult<()> {
        sqlx::query("INSERT INTO rustdns_mail_challenge(scope,answer_mac,auth_version,expires_at)
            VALUES(?,?,?,UTC_TIMESTAMP(6)+INTERVAL 10 MINUTE)
            ON DUPLICATE KEY UPDATE answer_mac=VALUES(answer_mac),auth_version=VALUES(auth_version),expires_at=VALUES(expires_at)")
            .bind(proof.scope.as_slice()).bind(proof.mac.as_slice()).bind(version).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    pub async fn register_with_mail(
        &self,
        name: &str,
        email: &str,
        hash: &str,
        proof: Option<Proof>,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let allowed:Option<String>=sqlx::query_scalar("SELECT config_value FROM sys_config WHERE config_key='sys.account.registerUser' LOCK IN SHARE MODE")
            .fetch_optional(&mut *tx).await.map_err(db)?;
        if !allowed.is_some_and(|v| v.eq_ignore_ascii_case("true")) {
            return Err(AppError::Forbidden("暂未开放注册".into()));
        }
        let cfg = settings(&mut tx, 0, true).await?;
        if !email.is_empty() || cfg.register() {
            cfg.normalize(email, true)?;
        }
        if cfg.register() != proof.is_some() {
            return Err(invalid());
        }
        if let Some(p) = proof {
            consume(&mut tx, p, 0).await?;
        }
        insert_registered_user(&mut tx, name, email, hash).await?;
        tx.commit().await.map_err(db)
    }

    pub async fn recover_with_mail(
        &self,
        id: i64,
        email: &str,
        hash: &str,
        proof: Proof,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let version:i64=sqlx::query_scalar("SELECT auth_version FROM sys_user WHERE user_id=? AND email=? AND status='0' AND del_flag='0' FOR UPDATE")
            .bind(id).bind(email).fetch_optional(&mut *tx).await.map_err(db)?.ok_or_else(invalid)?;
        if !settings(&mut tx, 0, true).await?.send() {
            return Err(invalid());
        }
        consume(&mut tx, proof, version).await?;
        write_password(&mut tx, id, hash, "mail-recovery").await?;
        tx.commit().await.map_err(db)
    }

    pub async fn profile_with_mail(
        &self,
        a: &AuthContext,
        v: ProfileChange<'_>,
        target: &str,
        proof: Proof,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let old = current(&mut tx, a).await?;
        let cfg = settings(&mut tx, 0, true).await?;
        if old != v.email {
            if !v.email.is_empty() {
                cfg.normalize(v.email, true)?;
            }
            if cfg.verify() {
                if target.is_empty() || target != if v.email.is_empty() { &old } else { v.email } {
                    return Err(invalid());
                }
                consume(&mut tx, proof, a.auth_version).await?;
            }
        }
        sqlx::query("UPDATE sys_user SET nick_name=?,email=NULLIF(?,''),phonenumber=?,sex=?,update_time=UTC_TIMESTAMP(6) WHERE user_id=? AND del_flag='0'")
            .bind(v.nickname).bind(v.email).bind(v.phone).bind(v.sex).bind(a.user_id).execute(&mut *tx).await.map_err(db)?;
        if old != v.email {
            sqlx::query("UPDATE sys_user SET auth_version=auth_version+1 WHERE user_id=?")
                .bind(a.user_id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
            sqlx::query("UPDATE rustdns_session SET revoked_at=UTC_TIMESTAMP(6) WHERE (user_id=? OR impersonator_user_id=?) AND revoked_at IS NULL")
                .bind(a.user_id).bind(a.user_id).execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }

    pub async fn password_with_mail(
        &self,
        a: &AuthContext,
        hash: &str,
        target: &str,
        proof: Proof,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let old = current(&mut tx, a).await?;
        if settings(&mut tx, 0, true).await?.verify() {
            if old.is_empty() || target != old {
                return Err(invalid());
            }
            consume(&mut tx, proof, a.auth_version).await?;
        }
        write_password(&mut tx, a.user_id, hash, &a.user_name).await?;
        tx.commit().await.map_err(db)
    }
}

#[derive(FromRow)]
pub struct Job {
    pub id: i64,
    pub event_key: String,
    pub kind: String,
    pub target: String,
    pub tenant_id: i64,
    pub user_id: i64,
    pub subject_ref: String,
    pub attempts: i32,
}

impl MySqlRepo {
    pub async fn collect_mail(&self) -> AppResult<()> {
        sqlx::query(
            "DELETE FROM rustdns_mail_challenge WHERE expires_at<=UTC_TIMESTAMP(6) LIMIT 100",
        )
        .execute(&self.pool)
        .await
        .map_err(db)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let items:Vec<(i64,i64,i64,String)>=sqlx::query_as("SELECT id,tenant_id,user_id,order_no FROM rustdns_payment_outbox WHERE status='PENDING' ORDER BY id LIMIT 100 FOR UPDATE")
            .fetch_all(&mut *tx).await.map_err(db)?;
        for (id, tenant, user, no) in items {
            for target in ["USER", "ADMIN"] {
                sqlx::query("INSERT INTO rustdns_mail_outbox(event_key,tenant_id,user_id,target,kind,subject_ref)
                    VALUES(?,?,?,?,'RECHARGE',?) ON DUPLICATE KEY UPDATE id=id")
                    .bind(format!("recharge:{id}")).bind(tenant).bind(user).bind(target).bind(&no).execute(&mut *tx).await.map_err(db)?;
            }
            sqlx::query(
                "UPDATE rustdns_payment_outbox SET status='QUEUED' WHERE id=? AND status='PENDING'",
            )
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        // Persist stable event identities. Concurrent producers can only enqueue once.
        for (kind, key, source) in [
            (
                "PAUSE",
                "CONCAT('pause:',w.id)",
                "JOIN dnsr1_dns_pause_window w ON w.record_id=r.id AND w.record_no=r.record_no WHERE r.status=1",
            ),
            (
                "EXPIRY",
                "CONCAT('expiry:',r.id,':',r.expire_time)",
                "WHERE r.status=0 AND r.expire_time>UTC_TIMESTAMP() AND r.expire_time<=UTC_TIMESTAMP()+INTERVAL 3 DAY",
            ),
            (
                "CREATE",
                "CONCAT('create:',r.id)",
                "WHERE r.create_time>=UTC_TIMESTAMP()-INTERVAL 1 DAY",
            ),
            (
                "ERROR",
                "CONCAT('error:',t.id)",
                "JOIN dnsr1_dns_sync_task t ON t.record_id=r.id AND t.status='DEAD' WHERE t.update_time>=UTC_TIMESTAMP()-INTERVAL 1 DAY",
            ),
        ] {
            for target in ["USER", "ADMIN"] {
                if kind == "ERROR" && target == "USER" {
                    continue;
                }
                let sql=format!("INSERT INTO rustdns_mail_outbox(event_key,tenant_id,user_id,target,kind,subject_ref)
                    SELECT {key},r.tenant_id,r.user_id,?,?,r.fqdn FROM dnsr1_dns_record r {source} AND r.del_flag='0'
                    AND NOT EXISTS(SELECT 1 FROM rustdns_mail_outbox b WHERE b.event_key={key} AND b.target=?)
                    ORDER BY r.id LIMIT 100 ON DUPLICATE KEY UPDATE event_key=VALUES(event_key)");
                sqlx::query(&sql)
                    .bind(target)
                    .bind(kind)
                    .bind(target)
                    .execute(&self.pool)
                    .await
                    .map_err(db)?;
            }
        }
        Ok(())
    }

    pub async fn claim_mail(&self, owner: &[u8; 16]) -> AppResult<Option<Job>> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let job=sqlx::query_as::<_,Job>("SELECT id,event_key,tenant_id,user_id,kind,target,subject_ref,attempts FROM rustdns_mail_outbox
            WHERE status IN ('PENDING','RUNNING') AND due_at<=UTC_TIMESTAMP(6) ORDER BY due_at,id LIMIT 1 FOR UPDATE")
            .fetch_optional(&mut *tx).await.map_err(db)?;
        if let Some(ref item) = job {
            sqlx::query("UPDATE rustdns_mail_outbox SET status='RUNNING',owner=?,attempts=attempts+1,due_at=UTC_TIMESTAMP(6)+INTERVAL 90 SECOND WHERE id=?")
                .bind(owner.as_slice()).bind(item.id).execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        Ok(job)
    }

    // A resumed record or extended expiry invalidates a queued reminder.
    pub async fn current_event(&self, j: &Job) -> AppResult<bool> {
        if j.tenant_id != 0
            && sqlx::query(
                "SELECT id FROM dnsr1_tenant WHERE id=? AND status='0' AND del_flag='0'
            AND (expire_time IS NULL OR expire_time>UTC_TIMESTAMP(6)) AND can_config_smtp=1",
            )
            .bind(j.tenant_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db)?
            .is_none()
        {
            return Ok(false);
        }
        let check = match j.kind.as_str() {
            "PAUSE" => {
                "JOIN dnsr1_dns_pause_window w ON w.record_id=r.id AND w.record_no=r.record_no WHERE r.status=1 AND CONCAT('pause:',w.id)=?"
            }
            "EXPIRY" => {
                "WHERE r.status=0 AND r.expire_time>UTC_TIMESTAMP(6) AND CONCAT('expiry:',r.id,':',r.expire_time)=?"
            }
            "CREATE" => "WHERE CONCAT('create:',r.id)=?",
            _ => return Ok(true),
        };
        let sql = format!(
            "SELECT r.id FROM dnsr1_dns_record r {check} AND r.del_flag='0' AND r.tenant_id=? AND r.user_id=? AND r.fqdn=? LIMIT 1"
        );
        Ok(sqlx::query(&sql)
            .bind(&j.event_key)
            .bind(j.tenant_id)
            .bind(j.user_id)
            .bind(&j.subject_ref)
            .fetch_optional(&self.pool)
            .await
            .map_err(db)?
            .is_some())
    }

    pub async fn mail_receipt(&self, key: &str) -> AppResult<bool> {
        Ok(sqlx::query("SELECT id FROM rustdns_mail_outbox WHERE event_key=? AND target='RECEIPT' AND status='SENT'")
            .bind(key).fetch_optional(&self.pool).await.map_err(db)?.is_some())
    }
    pub async fn save_mail_receipt(&self, key: &str, j: &Job) -> AppResult<()> {
        sqlx::query("INSERT INTO rustdns_mail_outbox(event_key,tenant_id,user_id,target,kind,subject_ref,status,sent_at)
            VALUES(?,?,?,'RECEIPT','DELIVERY',?,'SENT',UTC_TIMESTAMP(6)) ON DUPLICATE KEY UPDATE id=id")
            .bind(key).bind(j.tenant_id).bind(j.user_id).bind(j.id.to_string()).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    pub async fn recipient(&self, j: &Job) -> AppResult<Option<String>> {
        sqlx::query_scalar("SELECT u.email FROM sys_user u JOIN dnsr1_user_profile p ON u.user_id=p.user_id AND p.tenant_id=?
            WHERE u.user_id=? AND u.del_flag='0' AND u.status='0' AND u.email IS NOT NULL AND u.email<>''")
            .bind(j.tenant_id).bind(j.user_id).fetch_optional(&self.pool).await.map_err(db)
    }

    // A planned handoff between recipients must not consume a retry.
    pub async fn release_mail(&self, id: i64, owner: &[u8; 16]) -> AppResult<()> {
        sqlx::query("UPDATE rustdns_mail_outbox SET status='PENDING',owner=NULL,attempts=attempts-1,due_at=UTC_TIMESTAMP(6)
            WHERE id=? AND status='RUNNING' AND owner=? AND attempts>0 AND due_at>UTC_TIMESTAMP(6)")
            .bind(id).bind(owner.as_slice()).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    pub async fn finish_mail(&self, j: &Job, owner: &[u8; 16], status: &str) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let changed=sqlx::query("UPDATE rustdns_mail_outbox SET status=?,owner=NULL,sent_at=IF(?='SENT',UTC_TIMESTAMP(6),NULL),
            due_at=TIMESTAMPADD(SECOND,?,UTC_TIMESTAMP(6)) WHERE id=? AND status='RUNNING' AND owner=? AND due_at>UTC_TIMESTAMP(6)")
            .bind(status).bind(status).bind(30_i32<<j.attempts.clamp(0,5)).bind(j.id).bind(owner.as_slice())
            .execute(&mut *tx).await.map_err(db)?.rows_affected();
        if j.kind == "RECHARGE" && changed == 1 {
            sqlx::query("SELECT id FROM rustdns_payment_outbox WHERE order_no=? FOR UPDATE")
                .bind(&j.subject_ref)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
            let statuses: Vec<String> = sqlx::query_scalar(
                "SELECT status FROM rustdns_mail_outbox WHERE kind='RECHARGE' AND subject_ref=?",
            )
            .bind(&j.subject_ref)
            .fetch_all(&mut *tx)
            .await
            .map_err(db)?;
            let summary = if statuses
                .iter()
                .any(|s| matches!(s.as_str(), "RUNNING" | "PENDING"))
            {
                "QUEUED"
            } else if statuses.iter().any(|s| s == "DEAD") {
                "DEAD"
            } else if statuses.iter().any(|s| s == "SENT") {
                "SENT"
            } else {
                "SKIPPED"
            };
            sqlx::query("UPDATE rustdns_payment_outbox SET status=? WHERE order_no=?")
                .bind(summary)
                .bind(&j.subject_ref)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }
}
