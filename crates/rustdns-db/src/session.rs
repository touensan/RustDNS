use async_trait::async_trait;
use chrono::{DateTime, NaiveDateTime, Utc};
use rustdns_core::{auth::TenantScope, error::{AppError, AppResult}, models::*, repos::SessionRepo, response::PageQuery};
use sqlx::{Row, mysql::MySqlRow};
use crate::{MySqlRepo, db, rows::DecodeRow, select::Select};

impl DecodeRow for OnlineSessionView {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            token_id: row.try_get("session_public_id")?,
            user_name: row.try_get("user_name")?,
            dept_name: row.try_get::<Option<String>, _>("dept_name")?.unwrap_or_default(),
            ipaddr: row.try_get("ip_addr")?,
            browser: row.try_get("ua_summary")?,
            os: String::new(),
            login_location: String::new(),
            login_time: row.try_get::<NaiveDateTime, _>("issued_at")?.and_utc().timestamp_millis(),
        })
    }
}

#[async_trait]
impl SessionRepo for MySqlRepo {
    async fn create_session(&self, session: NewSession) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        if session.tenant_id != 0 {
            sqlx::query("SELECT `status`,`del_flag`,`expire_time` FROM `dnsr1_tenant`
                WHERE `id`=? AND `status`='0' AND `del_flag`='0'
                AND (`expire_time` IS NULL OR `expire_time`>UTC_TIMESTAMP(6)) FOR UPDATE")
                .bind(session.tenant_id).fetch_optional(&mut *tx).await.map_err(db)?
                .ok_or_else(|| AppError::Forbidden("租户已停用或已过期".into()))?;
        }
        let mut users = vec![(session.user_id, session.auth_version)];
        let actor_session = match (session.impersonator_user_id, session.impersonator_sid_hash,
            session.impersonator_auth_version) {
            (None, None, None) => None,
            (Some(actor), Some(hash), Some(version)) if session.user_id != 1 && actor != session.user_id => {
                users.push((actor, version));
                users.sort_unstable_by_key(|&(id, _)| id);
                Some((actor, hash, version))
            }
            _ => return Err(AppError::Forbidden("代登凭据或目标无效".into())),
        };
        for (id, version) in users {
            sqlx::query("SELECT u.`user_id` FROM `sys_user` u JOIN `dnsr1_user_profile` p ON p.`user_id`=u.`user_id`
                WHERE u.`user_id`=? AND u.`auth_version`=? AND u.`status`='0' AND u.`del_flag`='0'
                AND p.`tenant_id`=? FOR UPDATE")
                .bind(id).bind(version).bind(session.tenant_id)
                .fetch_optional(&mut *tx).await.map_err(db)?
                .ok_or_else(|| AppError::Unauthorized("登录状态已失效".into()))?;
        }
        if let Some((actor, hash, version)) = actor_session {
            sqlx::query("SELECT `user_id` FROM `rustdns_session` WHERE `sid_hash`=? AND `user_id`=?
                AND `tenant_id`=? AND `auth_version`=? AND `revoked_at` IS NULL
                AND `expires_at`>UTC_TIMESTAMP(6) FOR UPDATE")
                .bind(hash.as_slice()).bind(actor).bind(session.tenant_id).bind(version)
                .fetch_optional(&mut *tx).await.map_err(db)?
                .ok_or_else(|| AppError::Unauthorized("代登会话已失效".into()))?;
        }
        sqlx::query("INSERT INTO `rustdns_session` (`sid_hash`,`session_public_id`,`tenant_id`,`user_id`,`impersonator_user_id`,
            `auth_version`,`issued_at`,`last_seen`,`expires_at`,`ip_addr`,`ua_summary`)
            VALUES (?,?,?,?,?,?,UTC_TIMESTAMP(6),UTC_TIMESTAMP(6),?,?,?)")
            .bind(session.sid_hash.as_slice()).bind(session.session_public_id).bind(session.tenant_id)
            .bind(session.user_id).bind(session.impersonator_user_id).bind(session.auth_version)
            .bind(session.expires_at.naive_utc()).bind(session.ip_addr).bind(session.ua_summary)
            .execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)
    }

    async fn get_active_session(&self, sid_hash: &[u8; 32]) -> AppResult<Option<SessionRecord>> {
        let Some(row) = sqlx::query("SELECT s.* FROM `rustdns_session` s JOIN `sys_user` u ON u.`user_id`=s.`user_id`
            JOIN `dnsr1_user_profile` p ON p.`user_id`=s.`user_id` AND p.`tenant_id`=s.`tenant_id`
            WHERE s.`sid_hash`=? AND s.`revoked_at` IS NULL AND s.`expires_at`>UTC_TIMESTAMP(6)
            AND (s.`tenant_id`=0 OR EXISTS (SELECT 1 FROM `dnsr1_tenant` t WHERE t.`id`=s.`tenant_id`
                AND t.`status`='0' AND t.`del_flag`='0' AND (t.`expire_time` IS NULL OR t.`expire_time`>UTC_TIMESTAMP(6))))
            AND u.`auth_version`=s.`auth_version` AND u.`status`='0' AND u.`del_flag`='0'")
            .bind(sid_hash.as_slice()).fetch_optional(&self.pool).await.map_err(db)?
        else { return Ok(None) };
        Ok(Some(SessionRecord {
            sid_hash: *sid_hash,
            session_public_id: row.try_get("session_public_id").map_err(db)?,
            tenant_id: row.try_get("tenant_id").map_err(db)?,
            user_id: row.try_get("user_id").map_err(db)?,
            impersonator_user_id: row.try_get("impersonator_user_id").map_err(db)?,
            auth_version: row.try_get("auth_version").map_err(db)?,
            issued_at: row.try_get::<NaiveDateTime, _>("issued_at").map_err(db)?.and_utc(),
            last_seen: row.try_get::<NaiveDateTime, _>("last_seen").map_err(db)?.and_utc(),
            expires_at: row.try_get::<NaiveDateTime, _>("expires_at").map_err(db)?.and_utc(),
            revoked_at: None,
            ip_addr: row.try_get("ip_addr").map_err(db)?,
            ua_summary: row.try_get("ua_summary").map_err(db)?,
        }))
    }

    async fn touch_session(&self, sid_hash: &[u8; 32], new_expires_at: DateTime<Utc>) -> AppResult<bool> {
        Ok(sqlx::query("UPDATE `rustdns_session` SET `last_seen`=UTC_TIMESTAMP(6),`expires_at`=?
            WHERE `sid_hash`=? AND `revoked_at` IS NULL AND `expires_at`>UTC_TIMESTAMP(6)")
            .bind(new_expires_at.naive_utc()).bind(sid_hash.as_slice()).execute(&self.pool).await.map_err(db)?.rows_affected() == 1)
    }

    async fn revoke_session(&self, sid_hash: &[u8; 32]) -> AppResult<bool> {
        Ok(sqlx::query("UPDATE `rustdns_session` SET `revoked_at`=UTC_TIMESTAMP(6) WHERE `sid_hash`=? AND `revoked_at` IS NULL")
            .bind(sid_hash.as_slice()).execute(&self.pool).await.map_err(db)?.rows_affected() == 1)
    }

    async fn revoke_by_public_id(&self, public_id: &str, scope: TenantScope) -> AppResult<bool> {
        let base = "UPDATE `rustdns_session` SET `revoked_at`=UTC_TIMESTAMP(6) WHERE `session_public_id`=? AND `revoked_at` IS NULL";
        let clause = match scope {
            TenantScope::PlatformAdmin => "",
            TenantScope::Tenant(_) => " AND `tenant_id`=?",
            TenantScope::SelfOnly { .. } => " AND `tenant_id`=? AND `user_id`=?",
        };
        let sql = format!("{base}{clause}");
        let query = sqlx::query(&sql).bind(public_id);
        let query = match scope {
            TenantScope::PlatformAdmin => query,
            TenantScope::Tenant(id) => query.bind(id),
            TenantScope::SelfOnly { tenant_id, user_id } => query.bind(tenant_id).bind(user_id),
        };
        Ok(query.execute(&self.pool).await.map_err(db)?.rows_affected() == 1)
    }

    async fn revoke_user_sessions(&self, user_id: i64) -> AppResult<u64> {
        Ok(sqlx::query("UPDATE `rustdns_session` SET `revoked_at`=UTC_TIMESTAMP(6)
            WHERE (`user_id`=? OR `impersonator_user_id`=?) AND `revoked_at` IS NULL")
            .bind(user_id).bind(user_id).execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn list_online_sessions(
        &self,
        query: &OnlineSessionQuery,
        page: &PageQuery,
        scope: TenantScope,
    ) -> AppResult<(Vec<OnlineSessionView>, u64)> {
        let mut s = Select::new("s.`session_public_id`,s.`ip_addr`,s.`ua_summary`,s.`issued_at`,u.`user_name`,d.`dept_name`",
            "FROM `rustdns_session` s JOIN `sys_user` u ON u.`user_id`=s.`user_id`
            LEFT JOIN `sys_dept` d ON d.`dept_id`=u.`dept_id`
            WHERE s.`revoked_at` IS NULL AND s.`expires_at`>UTC_TIMESTAMP(6)
            AND (s.`tenant_id`=0 OR EXISTS (SELECT 1 FROM `dnsr1_tenant` t WHERE t.`id`=s.`tenant_id`
                AND t.`status`='0' AND t.`del_flag`='0' AND (t.`expire_time` IS NULL OR t.`expire_time`>UTC_TIMESTAMP(6))))
            AND u.`status`='0' AND u.`del_flag`='0' AND u.`auth_version`=s.`auth_version`");
        s.scope(scope, "s.`tenant_id`=?", "s.`user_id`=?");
        s.text("s.`ip_addr` LIKE CONCAT('%',?,'%')", query.ipaddr.as_deref());
        s.text("u.`user_name` LIKE CONCAT('%',?,'%')", query.user_name.as_deref());
        s.page(&self.pool, page, "s.`last_seen` DESC,s.`sid_hash`", &[("loginTime","s.`issued_at`"),("userName","u.`user_name`")]).await
    }

    async fn purge_expired_sessions(&self, limit: u32) -> AppResult<u64> {
        Ok(sqlx::query("DELETE FROM `rustdns_session` WHERE `expires_at`<=UTC_TIMESTAMP(6) ORDER BY `expires_at`,`sid_hash` LIMIT ?")
            .bind(limit).execute(&self.pool).await.map_err(db)?.rows_affected())
    }
}
