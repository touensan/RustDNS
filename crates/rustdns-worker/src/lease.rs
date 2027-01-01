use std::{future::Future, time::Duration};

use rand::RngCore;
use rustdns_core::{AppResult, repos::SyncWorkerRepo};
use tokio::{sync::watch, time};
use tracing::warn;

pub fn random_owner() -> [u8; 16] {
    let mut owner = [0; 16];
    rand::rngs::OsRng.fill_bytes(&mut owner);
    owner
}

pub async fn run_leased_periodic_job<F, Fut, T>(
    repo: &dyn SyncWorkerRepo,
    job_key: &str,
    period_secs: u64,
    lease_secs: u64,
    mut stop: watch::Receiver<bool>,
    mut job: F,
) where
    F: FnMut() -> Fut,
    Fut: Future<Output = AppResult<T>>,
{
    let owner = random_owner();
    let lease_secs = lease_secs.max(1);
    let mut timer = time::interval(Duration::from_secs(period_secs.max(1)));
    timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    while !*stop.borrow_and_update() {
        tokio::select! {
            biased;
            changed = stop.changed() => {
                if changed.is_err() { break; }
                continue;
            }
            _ = timer.tick() => {}
        }
        let lease = match repo.try_acquire_job_lease(job_key, owner, lease_secs).await {
            Ok(Some(lease)) => lease,
            Ok(None) => continue,
            Err(_) => {
                warn!(job_key, "job lease acquisition failed");
                continue;
            }
        };
        // Finish an active tick on shutdown, including the fenced release.
        if !*stop.borrow() {
            let tick = job();
            tokio::pin!(tick);
            loop {
                tokio::select! {
                    result = &mut tick => {
                        if result.is_err() { warn!(job_key, "worker tick failed"); }
                        break;
                    }
                    _ = time::sleep(Duration::from_secs(lease_secs) / 2) => {
                        if !matches!(repo.renew_job_lease(job_key, owner, lease.fencing_token, lease_secs).await, Ok(true)) {
                            warn!(job_key, "job lease lost");
                            break;
                        }
                    }
                }
            }
        }
        if repo.release_job_lease(job_key, owner, lease.fencing_token).await.is_err() {
            warn!(job_key, "job lease release failed");
        }
    }
}
