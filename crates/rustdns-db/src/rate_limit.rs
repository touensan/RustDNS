use async_trait::async_trait;
use chrono::{NaiveDateTime, TimeDelta};
use rustdns_core::{error::{AppError, AppResult}, models::RateLimitDecision, repos::RateLimitRepo};
use sqlx::{MySqlConnection, Row};
use crate::{MySqlRepo, db};

struct Window {
    hits: u32,
    end: NaiveDateTime,
    blocked: Option<NaiveDateTime>,
    now: NaiveDateTime,
}

impl Window {
    fn locked(&self) -> Option<RateLimitDecision> {
        let until = self.blocked.filter(|t| *t > self.now)?;
        let micros = (until - self.now).num_microseconds()?;
        Some(RateLimitDecision::Locked { retry_after_secs: (micros as u64).div_ceil(1_000_000) })
    }

    fn after(&self, seconds: u64) -> AppResult<NaiveDateTime> {
        i64::try_from(seconds).ok().and_then(TimeDelta::try_seconds)
            .and_then(|d| self.now.checked_add_signed(d))
            .ok_or_else(|| AppError::BadRequest("限流时间超出范围".into()))
    }
}

async fn read(conn: &mut MySqlConnection, scope: &[u8]) -> AppResult<Option<Window>> {
    let Some(row) = sqlx::query("SELECT `hits`,`window_end`,`blocked_until` FROM `rustdns_rate_limit`
        WHERE `scope_hash`=? FOR UPDATE").bind(scope).fetch_optional(&mut *conn).await.map_err(db)?
    else { return Ok(None) };
    // Read the clock after waiting for the row lock.
    let now = sqlx::query("SELECT UTC_TIMESTAMP(6)").fetch_one(&mut *conn).await.map_err(db)?
        .try_get(0).map_err(db)?;
    Ok(Some(Window {
        hits: row.try_get("hits").map_err(db)?,
        end: row.try_get("window_end").map_err(db)?,
        blocked: row.try_get("blocked_until").map_err(db)?,
        now,
    }))
}

#[async_trait]
impl RateLimitRepo for MySqlRepo {
    async fn check_locked(&self, scope_hash: &[u8; 32]) -> AppResult<RateLimitDecision> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let decision = read(&mut tx, scope_hash).await?.and_then(|w| w.locked());
        tx.commit().await.map_err(db)?;
        // The read-only probe has no policy limit argument.
        Ok(decision.unwrap_or(RateLimitDecision::Allowed { remaining: 0 }))
    }

    async fn record_hit(
        &self,
        scope_hash: &[u8; 32],
        window_secs: u64,
        max_hits: u32,
        lock_secs: u64,
    ) -> AppResult<RateLimitDecision> {
        if window_secs == 0 || max_hits == 0 {
            return Err(AppError::BadRequest("限流窗口和次数必须为正".into()));
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("INSERT INTO `rustdns_rate_limit` (`scope_hash`,`window_end`,`purge_at`)
            VALUES (?,UTC_TIMESTAMP(6),UTC_TIMESTAMP(6)) ON DUPLICATE KEY UPDATE `hits`=`hits`")
            .bind(scope_hash.as_slice()).execute(&mut *tx).await.map_err(db)?;
        let mut w = read(&mut tx, scope_hash).await?.ok_or_else(|| AppError::Database("missing counter".into()))?;
        if let Some(decision) = w.locked() {
            tx.commit().await.map_err(db)?;
            return Ok(decision);
        }
        if w.end <= w.now || w.blocked.is_some() {
            w.end = w.after(window_secs)?;
            w.hits = 0;
            w.blocked = None;
        }
        // A positive lock duration is a failure counter. Zero permits exactly max_hits per window.
        let exhausted = w.hits >= max_hits;
        if !exhausted {
            w.hits += 1;
        }
        if w.hits >= max_hits && lock_secs > 0 {
            w.blocked = Some(w.after(lock_secs)?);
        } else if exhausted {
            w.blocked = Some(w.end);
        }
        sqlx::query("UPDATE `rustdns_rate_limit` SET `hits`=? ,`window_end`=?,`blocked_until`=?,`purge_at`=?
            WHERE `scope_hash`=?")
            .bind(w.hits).bind(w.end).bind(w.blocked).bind(w.end.max(w.blocked.unwrap_or(w.end)))
            .bind(scope_hash.as_slice()).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(w.locked().unwrap_or(RateLimitDecision::Allowed { remaining: max_hits.saturating_sub(w.hits) }))
    }

    async fn reset_scope(&self, scope_hash: &[u8; 32]) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        if let Some(w) = read(&mut tx, scope_hash).await? {
            if w.locked().is_some() {
                return Err(AppError::TooManyRequests("请稍后再试".into()));
            }
            sqlx::query("DELETE FROM `rustdns_rate_limit` WHERE `scope_hash`=?")
                .bind(scope_hash.as_slice()).execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }

    async fn purge_expired_rate_limits(&self, limit: u32) -> AppResult<u64> {
        Ok(sqlx::query("DELETE FROM `rustdns_rate_limit` WHERE `purge_at`<=UTC_TIMESTAMP(6)
            AND (`blocked_until` IS NULL OR `blocked_until`<=UTC_TIMESTAMP(6))
            ORDER BY `purge_at`,`scope_hash` LIMIT ?")
            .bind(limit).execute(&self.pool).await.map_err(db)?.rows_affected())
    }
}
