use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rustdns_core::{error::{AppError, AppResult}, repos::CaptchaRepo};
use sqlx::Row;
use crate::{MySqlRepo, db};

#[async_trait]
impl CaptchaRepo for MySqlRepo {
    async fn store_captcha(
        &self,
        challenge: [u8; 16],
        scope_hash: [u8; 32],
        answer_mac: [u8; 32],
        expires_at: DateTime<Utc>,
    ) -> AppResult<()> {
        sqlx::query("INSERT INTO `rustdns_captcha` (`challenge`,`scope_hash`,`answer_mac`,`expires_at`) VALUES (?,?,?,?)")
            .bind(challenge.as_slice()).bind(scope_hash.as_slice()).bind(answer_mac.as_slice())
            .bind(expires_at.naive_utc()).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn consume_captcha(
        &self,
        challenge: &[u8; 16],
        scope_hash: &[u8; 32],
        answer_mac: &[u8; 32],
    ) -> AppResult<bool> {
        let result = sqlx::query("UPDATE `rustdns_captcha` SET `consumed_at`=UTC_TIMESTAMP(6)
            WHERE `challenge`=? AND `scope_hash`=? AND `answer_mac`=? AND `consumed_at` IS NULL AND `expires_at`>UTC_TIMESTAMP(6)")
            .bind(challenge.as_slice()).bind(scope_hash.as_slice()).bind(answer_mac.as_slice())
            .execute(&self.pool).await.map_err(db)?;
        Ok(result.rows_affected() == 1)
    }

    async fn take_captcha(
        &self,
        challenge: &[u8; 16],
        scope_hash: &[u8; 32],
    ) -> AppResult<Option<[u8; 32]>> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let row = sqlx::query("SELECT `answer_mac` FROM `rustdns_captcha` WHERE `challenge`=? AND `scope_hash`=?
            AND `consumed_at` IS NULL AND `expires_at`>UTC_TIMESTAMP(6) FOR UPDATE")
            .bind(challenge.as_slice()).bind(scope_hash.as_slice())
            .fetch_optional(&mut *tx).await.map_err(db)?;
        let Some(row) = row else {
            tx.commit().await.map_err(db)?;
            return Ok(None);
        };
        let mac: Vec<u8> = row.try_get(0).map_err(db)?;
        let mac = mac.try_into().map_err(|_| AppError::Database("invalid captcha MAC".into()))?;
        let result = sqlx::query("UPDATE `rustdns_captcha` SET `consumed_at`=UTC_TIMESTAMP(6)
            WHERE `challenge`=? AND `consumed_at` IS NULL")
            .bind(challenge.as_slice()).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok((result.rows_affected() == 1).then_some(mac))
    }

    async fn purge_expired_captchas(&self, limit: u32) -> AppResult<u64> {
        Ok(sqlx::query("DELETE FROM `rustdns_captcha` WHERE `expires_at`<=UTC_TIMESTAMP(6) ORDER BY `expires_at`,`challenge` LIMIT ?")
            .bind(limit).execute(&self.pool).await.map_err(db)?.rows_affected())
    }
}
