//! MySQL 5.7 fencing-lease background scheduler and queue workers.
#![forbid(unsafe_code)]

pub mod backoff;
pub mod cleanup_worker;
pub mod lease;
pub mod sync_worker;

#[cfg(test)]
mod tests;

use std::sync::Arc;
use rustdns_core::{
    AggregateDnsClient, IntegrationConfigSource, WorkerConfig,
    repos::{CaptchaRepo, RateLimitRepo, SessionRepo, SyncWorkerRepo},
};
use tokio::{sync::watch, task::JoinHandle};

pub use cleanup_worker::{run_expiry_cleanup_tick, run_paused_cleanup_tick, run_stale_reaper_tick};
pub use sync_worker::DnsSyncWorker;
use lease::run_leased_periodic_job;

pub struct WorkerSupervisor;

impl WorkerSupervisor {
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        sessions: Arc<dyn SessionRepo>,
        captchas: Arc<dyn CaptchaRepo>,
        limits: Arc<dyn RateLimitRepo>,
        repo: Arc<dyn SyncWorkerRepo>,
        source: Arc<dyn IntegrationConfigSource>,
        dns: Arc<dyn AggregateDnsClient>,
        cfg: WorkerConfig,
        stop: watch::Receiver<bool>,
    ) -> JoinHandle<()> {
        tokio::spawn(async move {
            let worker = DnsSyncWorker::new(repo.clone(), dns, source.clone(),
                1, cfg.sync_lease_secs);
            let repo = repo.as_ref();
            let source = source.as_ref();
            let ttl = cfg.sync_lease_secs;
            tokio::join!(
                run_leased_periodic_job(repo, "dnsr1:sync:drain", cfg.sync_poll_secs, ttl,
                    stop.clone(), || worker.drain_until_stopped(cfg.sync_batch_size, &stop)),
                run_leased_periodic_job(repo, "dnsr1:sync:reaper", 60, ttl,
                    stop.clone(), || run_stale_reaper_tick(repo)),
                async {
                    if cfg.paused_cleanup_enabled {
                        run_leased_periodic_job(repo, "dnsr1:cleanup:paused72h", 60, ttl,
                            stop.clone(), || run_paused_cleanup_tick(repo, source)).await;
                    }
                },
                async {
                    if cfg.expiry_cleanup_enabled {
                        run_leased_periodic_job(repo, "dnsr1:expiry", 600, ttl,
                            stop.clone(), || run_expiry_cleanup_tick(repo, source)).await;
                    }
                },
                run_leased_periodic_job(repo, "dnsr1:infra:purge", 300, ttl,
                    stop.clone(), || cleanup_worker::purge(sessions.as_ref(), captchas.as_ref(), limits.as_ref())),
            );
        })
    }
}
