use async_trait::async_trait;
use chrono::NaiveDateTime;
use rustdns_core::{auth::AuthContext, dns_models::*, error::{AppError, AppResult}, repos::ApiKeyRepo};
use sqlx::{MySqlConnection, Row, mysql::MySqlRow, types::Json};
use crate::{MySqlRepo, db};

fn decode(row: &MySqlRow) -> AppResult<ApiKeyRecord> {
    let time = |key: &str| row.try_get::<Option<NaiveDateTime>, _>(key)
        .map(|v| v.map(|d| d.and_utc())).map_err(db);
    let ids = |key: &str| row.try_get::<Option<Json<Vec<i64>>>, _>(key)
        .map(|v| v.map(|j| j.0)).map_err(db);
    Ok(ApiKeyRecord {
        id: row.try_get("id").map_err(db)?,
        user_id: row.try_get("user_id").map_err(db)?,
        tenant_id: row.try_get("tenant_id").map_err(db)?,
        key_prefix: row.try_get("key_prefix").map_err(db)?,
        key_hash: row.try_get::<Vec<u8>, _>("key_hash").map_err(db)?.try_into()
            .map_err(|_| AppError::Database("invalid key digest length".into()))?,
        name: row.try_get("name").map_err(db)?,
        scopes: row.try_get::<Json<Vec<String>>, _>("scopes_json").map_err(db)?.0,
        domain_ids: ids("domain_ids_json")?,
        record_ids: ids("record_ids_json")?,
        expires_at: time("expires_at")?,
        revoked_at: time("revoked_at")?,
        last_used_at: time("last_used_at")?,
    })
}

fn encode<T: serde::Serialize>(value: &T) -> AppResult<String> {
    serde_json::to_string(value).map_err(|_| AppError::Internal("invalid key metadata".into()))
}

async fn read_key(conn: &mut MySqlConnection, id: i64, user: i64, tenant: i64) -> AppResult<ApiKeyRecord> {
    let row = sqlx::query("SELECT * FROM `rustdns_api_key` WHERE `id`=? AND `user_id`=? AND `tenant_id`=? AND `revoked_at` IS NULL")
        .bind(id).bind(user).bind(tenant).fetch_one(conn).await.map_err(db)?;
    decode(&row)
}

#[async_trait]
impl ApiKeyRepo for MySqlRepo {

    async fn list_user_api_keys(&self, auth: &AuthContext) -> AppResult<Vec<ApiKeyRecord>> {
        sqlx::query("SELECT * FROM `rustdns_api_key` WHERE `user_id`=? AND `tenant_id`=? ORDER BY `id` DESC")
            .bind(auth.user_id).bind(auth.tenant_id).fetch_all(&self.pool).await.map_err(db)?
            .iter().map(decode).collect()
    }

    async fn create_api_key(&self, cmd: CreateApiKeyCmd) -> AppResult<ApiKeyRecord> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("SELECT `user_id` FROM `dnsr1_user_profile` WHERE `user_id`=? AND `tenant_id`=? FOR UPDATE")
            .bind(cmd.user_id).bind(cmd.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
        let active: u64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS UNSIGNED) FROM `rustdns_api_key`
            WHERE `user_id`=? AND `tenant_id`=? AND `revoked_at` IS NULL
            AND (`expires_at` IS NULL OR `expires_at`>UTC_TIMESTAMP(6))")
            .bind(cmd.user_id).bind(cmd.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
        if active >= 20 { return Err(AppError::BadRequest("最多同时启用 20 个 API 密钥".into())) }
        let id = sqlx::query("INSERT INTO `rustdns_api_key` (`user_id`,`tenant_id`,`key_prefix`,`key_hash`,`name`,
            `scopes_json`,`domain_ids_json`,`record_ids_json`,`expires_at`) VALUES (?,?,?,?,?,?,?,?,?)")
            .bind(cmd.user_id).bind(cmd.tenant_id).bind(cmd.key_prefix).bind(cmd.key_hash.to_vec()).bind(cmd.name)
            .bind(encode(&cmd.scopes)?).bind(cmd.domain_ids.as_ref().map(encode).transpose()?)
            .bind(cmd.record_ids.as_ref().map(encode).transpose()?).bind(cmd.expires_at.map(|v| v.naive_utc()))
            .execute(&mut *tx).await.map_err(db)?.last_insert_id() as i64;
        let key = read_key(&mut tx, id, cmd.user_id, cmd.tenant_id).await?;
        tx.commit().await.map_err(db)?;
        Ok(key)
    }

    async fn update_api_key(&self, cmd: UpdateApiKeyCmd) -> AppResult<ApiKeyRecord> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("UPDATE `rustdns_api_key` SET `name`=? ,`scopes_json`=?,`domain_ids_json`=?,`record_ids_json`=?,`expires_at`=?
            WHERE `id`=? AND `user_id`=? AND `tenant_id`=? AND `revoked_at` IS NULL")
            .bind(cmd.name).bind(encode(&cmd.scopes)?).bind(cmd.domain_ids.as_ref().map(encode).transpose()?)
            .bind(cmd.record_ids.as_ref().map(encode).transpose()?).bind(cmd.expires_at.map(|v| v.naive_utc()))
            .bind(cmd.id).bind(cmd.user_id).bind(cmd.tenant_id).execute(&mut *tx).await.map_err(db)?;
        let key = read_key(&mut tx, cmd.id, cmd.user_id, cmd.tenant_id).await?;
        tx.commit().await.map_err(db)?;
        Ok(key)
    }

    async fn revoke_api_key(&self, auth: &AuthContext, key_id: i64) -> AppResult<bool> {
        Ok(sqlx::query("UPDATE `rustdns_api_key` SET `revoked_at`=UTC_TIMESTAMP(6)
            WHERE `id`=? AND `user_id`=? AND `tenant_id`=? AND `revoked_at` IS NULL")
            .bind(key_id).bind(auth.user_id).bind(auth.tenant_id).execute(&self.pool).await.map_err(db)?.rows_affected() == 1)
    }

    async fn revoke_all_user_api_keys(&self, auth: &AuthContext) -> AppResult<u64> {
        Ok(sqlx::query("UPDATE `rustdns_api_key` SET `revoked_at`=UTC_TIMESTAMP(6)
            WHERE `user_id`=? AND `tenant_id`=? AND `revoked_at` IS NULL")
            .bind(auth.user_id).bind(auth.tenant_id).execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn resolve_active_api_key(&self, key_hash: &[u8; 32]) -> AppResult<Option<ApiKeyAuthContext>> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let row = sqlx::query("SELECT k.*,u.`user_name` FROM `rustdns_api_key` k
            JOIN `sys_user` u ON u.`user_id`=k.`user_id` AND u.`status`='0' AND u.`del_flag`='0'
            JOIN `dnsr1_user_profile` p ON p.`user_id`=k.`user_id` AND p.`tenant_id`=k.`tenant_id` AND p.`status`='0'
            WHERE k.`key_hash`=? AND k.`revoked_at` IS NULL AND (k.`expires_at` IS NULL OR k.`expires_at`>UTC_TIMESTAMP(6))
            AND (k.`tenant_id`=0 OR EXISTS (SELECT 1 FROM `dnsr1_tenant` t WHERE t.`id`=k.`tenant_id`
            AND t.`status`='0' AND t.`del_flag`='0' AND (t.`expire_time` IS NULL OR t.`expire_time`>UTC_TIMESTAMP(6))))
            FOR UPDATE").bind(key_hash.as_slice()).fetch_optional(&mut *tx).await.map_err(db)?;
        let Some(row) = row else { return Ok(None) };
        let key = decode(&row)?;
        sqlx::query("UPDATE `rustdns_api_key` SET `last_used_at`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(key.id).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(Some(ApiKeyAuthContext {
            key_id: key.id, user_id: key.user_id, user_name: row.try_get("user_name").map_err(db)?,
            tenant_id: key.tenant_id, key_prefix: key.key_prefix, key_hash_hex: hex::encode(key_hash),
            scopes: key.scopes, domain_ids: key.domain_ids, record_ids: key.record_ids,
        }))
    }

    async fn insert_api_access_log(&self, entry: ApiAccessLogEntry) -> AppResult<()> {
        let digest = entry.token_hash.filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()));
        sqlx::query("INSERT INTO `dnsr1_legacy_api_access_log`
            (`endpoint`,`user_id`,`tenant_id`,`token_hash`,`success`,`message`,`request_summary`)
            VALUES (?,?,?,?,?,LEFT(?,500),?)")
            .bind(entry.endpoint.split('?').next().unwrap_or_default()).bind(entry.user_id).bind(entry.tenant_id)
            .bind(digest).bind(entry.success).bind(crate::audit_text(&entry.message)).bind(crate::audit_text(&entry.request_summary))
            .execute(&self.pool).await.map_err(db)?;
        Ok(())
    }
}
