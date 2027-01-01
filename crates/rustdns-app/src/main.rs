#![forbid(unsafe_code)]

mod bootstrap;

use std::{net::SocketAddr, sync::Arc};

use anyhow::{Result, anyhow};
use rustdns_auth::AuthService;
use rustdns_core::{
    AppConfig, FeatureCapabilities, NoopCdnSaasProvider, NoopRiskInspectionProvider,
};
use rustdns_db::MySqlRepo;
use rustdns_http::{AppState, build_router};
use tokio::{net::TcpListener, sync::watch};
use tracing::info;
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    let result = runtime.block_on(run());
    // Blocking export tasks must not extend systemd's 30-second stop window.
    runtime.shutdown_timeout(std::time::Duration::from_secs(1));
    result
}

async fn run() -> Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn")),
        )
        .init();

    match rustdns_adapters::plugins::catalog().await {
        Ok(_) => info!("PHP CLI plugin preflight passed"),
        Err(_) => tracing::warn!("DNS plugins unavailable. Check PHP CLI 8.1+, curl, openssl, mbstring, intl, zip, DOM and SimpleXML"),
    }
    let mut config = AppConfig::from_env().map_err(|_| {
        anyhow!("invalid RustDNS configuration, check database and firstBoot fields")
    })?;
    config
        .ensure_data_dirs()
        .map_err(|_| anyhow!("cannot initialize data directories"))?;
    let secret = config
        .load_or_init_jwt_secret()
        .map_err(|_| anyhow!("cannot initialize JWT secret"))?;
    if rustdns_db::identity::init_keyring(&config.data_dir.join("secrets")).is_err() {
        tracing::warn!("cannot prepare the identity encryption key, identity checks are unavailable");
    }
    let repo = Arc::new(
        MySqlRepo::connect(&config.db)
            .await
            .map_err(|_| anyhow!("MySQL connection failed"))?,
    );
    bootstrap::run_startup_bootstrap(repo.as_ref(), config.first_boot.take()).await?;

    config.jwt.secret_override = None;
    config.db.password.clear();
    config.db.url = None;
    let auth = Arc::new(AuthService::new(
        secret,
        config.jwt.clone(),
        repo.clone(),
        repo.clone(),
        repo.clone(),
        repo.clone(),
    ));
    let cfg_source = Arc::new(rustdns_adapters::DbIntegrationConfigSource::new(
        repo.clone(),
        config.aggregate_dns.clone(),
        config.bt_panel.clone(),
    ));
    let aggregate_dns = Arc::new(
        rustdns_adapters::HttpAggregateDnsClient::new(cfg_source.clone())
            .map_err(|_| anyhow!("cannot initialize aggregate DNS adapter"))?,
    );
    let listener = TcpListener::bind((config.host.as_str(), config.port)).await?;
    let (stop, receiver) = watch::channel(false);
    let worker = config.worker.enabled.then(|| {
        rustdns_worker::WorkerSupervisor::spawn(
            repo.clone(),
            repo.clone(),
            repo.clone(),
            repo.clone(),
            cfg_source,
            aggregate_dns.clone(),
            config.worker.clone(),
            receiver.clone(),
        )
    });
    let state = AppState {
        billing: Some(repo.clone()),
        config,
        features: FeatureCapabilities::open_source_default(),
        bootstrap: repo.clone(),
        auth,
        sessions: repo.clone(),
        system: repo.clone(),
        dns_read: repo.clone(),
        dns_write: repo.clone(),
        api_keys: repo.clone(),
        rate_limits: repo.clone(),
        portal_read: repo.clone(),
        aggregate_dns,
        risk_provider: Arc::new(NoopRiskInspectionProvider),
        cdn_provider: Arc::new(NoopCdnSaasProvider),
    };
    let identity = rustdns_http::spawn_identity_worker(state.clone(), receiver.clone());
    let mail = state.config.worker.enabled.then(|| rustdns_http::spawn_mail_worker(state.clone(), receiver.clone()));
    let jobs = state.config.worker.enabled.then(|| rustdns_http::spawn_jobs_worker(state.clone(), receiver.clone()));
    rustdns_http::resources::start(state.config.data_dir.clone(), receiver.clone());
    let router = build_router(state);

    info!(address = %listener.local_addr()?, "RustDNS listening");
    let mut stopping = receiver;
    let drain = async move {
        let signal = stop.clone();
        let result = axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            signal.send_replace(true);
        })
        .await;
        stop.send_replace(true);
        rustdns_http::drain_recovery_mail().await;
        for handle in [worker, Some(identity), mail, jobs].into_iter().flatten() {
            if handle.await.is_err() {
                tracing::error!("background worker failed during drain");
            }
        }
        Ok(result?)
    };
    tokio::select! {
        result = drain => result,
        _ = async {
            let _ = stopping.changed().await;
            tokio::time::sleep(std::time::Duration::from_secs(28)).await;
        } => Err(anyhow!("shutdown deadline exceeded; unfinished leases will expire")),
    }
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).expect("install SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = term.recv() => {},
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c()
        .await
        .expect("install Ctrl-C handler");
    info!("RustDNS shutting down");
}
