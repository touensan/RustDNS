//! Axum HTTP router, RuoYi/DNSR1 API compatibility, static & SPA fallback.
#![forbid(unsafe_code)]

use std::sync::Arc;

use axum::Router;
use rustdns_auth::AuthService;
use rustdns_core::adapters::AggregateDnsClient;
use rustdns_core::config::AppConfig;
use rustdns_core::features::FeatureCapabilities;
use rustdns_core::repos::{
    ApiKeyRepo, BootstrapRepo, DnsReadRepo, DnsWriteRepo, PortalReadRepo,
    RateLimitRepo, SessionRepo, SystemRepo,
};
use rustdns_core::{CdnSaasProvider, RiskInspectionProvider};

#[derive(Clone)]
pub struct AppState {
    pub billing: Option<Arc<rustdns_db::MySqlRepo>>,
    pub config: AppConfig,
    pub features: FeatureCapabilities,
    pub bootstrap: Arc<dyn BootstrapRepo>,
    pub auth: Arc<AuthService>,
    pub sessions: Arc<dyn SessionRepo>,
    pub system: Arc<dyn SystemRepo>,
    pub dns_read: Arc<dyn DnsReadRepo>,
    pub dns_write: Arc<dyn DnsWriteRepo>,
    pub api_keys: Arc<dyn ApiKeyRepo>,
    pub rate_limits: Arc<dyn RateLimitRepo>,
    pub portal_read: Arc<dyn PortalReadRepo>,
    pub aggregate_dns: Arc<dyn AggregateDnsClient>,
    pub risk_provider: Arc<dyn RiskInspectionProvider>,
    pub cdn_provider: Arc<dyn CdnSaasProvider>,
}

pub mod error;
pub mod resources;
pub mod extract;
mod routes;

pub fn build_router(state: AppState) -> Router {
    use axum::routing::{any, get};
    use routes::*;
    let mut api = plugins::router().merge(sheets::router()).merge(org::router()).merge(notice::router()).merge(tenant_extra::router()).merge(seo::router()).merge(mail::router()).merge(spi::router(&state)).merge(dashboard::router()).merge(jobs::router()).merge(auth::router()).merge(system::router()).merge(monitor::router())
        .merge(tenant::router()).merge(dns_read::router()).merge(files::router())
        .merge(dns_write::router()).merge(api_key::router())
        .merge(open_api::router())
        .merge(billing::router()).merge(payment::router()).merge(identity::router())
        .merge(finance_config::router()).merge(reconciliation::router());
    for prefix in [
        "/dnsr1/proxy", "/dnsr1/commercial-license", "/dnsr1/pages", "/open-api/pages", "/dnsr1/registration",
        "/dnsr1/ai", "/dnsr1/risk", "/dnsr1/account-risk", "/dnsr1/rewards/rainyun",
        "/dnsr1/public/rewards", "/dnsr1/integration-test", "/dnsr1/stage", "/dnsr1/version/update",
        "/monitor/cache", "/monitor/druid", "/tool/swagger", "/tool/gen",
    ] {
        api = api.route(prefix, any(error::disabled))
            .route(&format!("{prefix}/"), any(error::disabled))
            .route(&format!("{prefix}/{{*p}}"), any(error::disabled));
    }
    Router::new()
        .route("/ready", get(static_spa::ready))
        .route("/login", get(static_spa::entry_page))
        .route("/register", get(static_spa::entry_page))
        .route("/forgot-password", get(static_spa::entry_page))
        .route("/system/user", get(static_spa::spa_page))
        .route("/system/dept", get(static_spa::spa_page))
        .route("/system/post", get(static_spa::spa_page))
        .route("/system/role", get(static_spa::spa_page))
        .route("/system/menu", get(static_spa::spa_page))
        .route("/system/config", get(static_spa::spa_page))
        .route("/monitor/job", get(static_spa::spa_page))
        .nest("/prod-api", api.clone().fallback(error::missing))
        .merge(api)
        .route("/profile/{*path}", get(static_spa::profile))
        .method_not_allowed_fallback(error::wrong_method)
        .fallback(static_spa::serve)
        .with_state(state)
}

pub use routes::{identity::spawn_identity_worker,mail::{drain_recovery_mail, spawn_mail_worker},jobs::spawn_jobs_worker};
