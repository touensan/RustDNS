use rustdns_core::{
    AppResult, IntegrationConfigSource,
    repos::{CaptchaRepo, RateLimitRepo, SessionRepo, SyncWorkerRepo},
};

pub async fn run_paused_cleanup_tick(
    repo: &dyn SyncWorkerRepo,
    source: &dyn IntegrationConfigSource,
) -> AppResult<u64> {
    if source.external_calls_paused().await? {
        return Ok(0);
    }
    repo.enqueue_due_paused_cleanups(40, 8).await
}

pub async fn run_expiry_cleanup_tick(
    repo: &dyn SyncWorkerRepo,
    source: &dyn IntegrationConfigSource,
) -> AppResult<u64> {
    if source.external_calls_paused().await? {
        return Ok(0);
    }
    let cfg = source.aggregate_dns_config().await?;
    repo.enqueue_due_expired_records(200, cfg.enabled, cfg.is_ready()).await
}

pub async fn run_stale_reaper_tick(repo: &dyn SyncWorkerRepo) -> AppResult<u64> {
    repo.reap_expired_running_tasks(100).await
}

pub(crate) async fn purge(
    sessions: &dyn SessionRepo,
    captchas: &dyn CaptchaRepo,
    limits: &dyn RateLimitRepo,
) -> AppResult<()> {
    let (a, b, c) = tokio::join!(
        sessions.purge_expired_sessions(500),
        captchas.purge_expired_captchas(500),
        limits.purge_expired_rate_limits(500),
    );
    a?;
    b?;
    c?;
    Ok(())
}
