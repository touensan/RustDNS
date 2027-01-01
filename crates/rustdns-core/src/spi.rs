use async_trait::async_trait;
use http::HeaderMap;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("provider is disabled")]
    Disabled,
    #[error("provider unavailable: {0}")]
    Unavailable(String),
    #[error("invalid callback signature: {0}")]
    InvalidSignature(String),
    #[error("protocol error: {0}")]
    Protocol(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskInspectionSubmitReq {
    pub tenant_id: i64,
    pub resource_ref: String,
    pub revision: i64,
    pub event_id: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskInspectionReceipt {
    pub external_id: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskInspectionStatus {
    pub external_id: String,
    pub status: String,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskCallbackEvent {
    pub event_id: String,
    pub tenant_id: i64,
    pub external_id: String,
    pub status: String,
    pub summary: Option<String>,
}

/// Neutral SPI for optional external cloud risk inspection (future Pro SaaS integration).
///
/// Safety invariant: disabled, timed-out, or errored inspection responses MUST NEVER trigger
/// local DNS pause, user ban, deletion, or billing penalties.
#[async_trait]
pub trait RiskInspectionProvider: Send + Sync {
    fn provider_code(&self) -> &'static str;
    fn is_enabled(&self) -> bool;

    /// A configured provider is not by itself a grant for every tenant.
    fn tenant_enabled(&self, _tenant: i64) -> bool { false }

    /// Resolve a live or retiring verification key locally. Never perform network I/O here.
    fn callback_key(&self, _tenant: i64, _key_id: &str) -> Option<[u8; 32]> { None }

    /// Half-open recovery may only run a read-only probe, never a provisioning call.
    async fn probe(&self, _tenant: i64) -> Result<(), ProviderError> {
        Err(ProviderError::Unavailable("no health probe".into()))
    }

    async fn submit_inspection(
        &self,
        req: RiskInspectionSubmitReq,
    ) -> Result<RiskInspectionReceipt, ProviderError>;

    async fn query_status(&self, external_id: &str) -> Result<RiskInspectionStatus, ProviderError>;

    fn verify_callback(
        &self,
        headers: &HeaderMap,
        raw_body: &[u8],
    ) -> Result<RiskCallbackEvent, ProviderError>;
}

/// Default MIT open-source no-op implementation.
#[derive(Debug, Default, Clone)]
pub struct NoopRiskInspectionProvider;

#[async_trait]
impl RiskInspectionProvider for NoopRiskInspectionProvider {
    fn provider_code(&self) -> &'static str {
        "noop"
    }

    fn is_enabled(&self) -> bool {
        false
    }

    async fn submit_inspection(
        &self,
        _req: RiskInspectionSubmitReq,
    ) -> Result<RiskInspectionReceipt, ProviderError> {
        Err(ProviderError::Disabled)
    }

    async fn query_status(&self, _external_id: &str) -> Result<RiskInspectionStatus, ProviderError> {
        Err(ProviderError::Disabled)
    }

    fn verify_callback(
        &self,
        _headers: &HeaderMap,
        _raw_body: &[u8],
    ) -> Result<RiskCallbackEvent, ProviderError> {
        Err(ProviderError::Disabled)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdnEnsureSiteReq {
    pub tenant_id: i64,
    pub fqdn: String,
    pub origin_value: String,
    pub revision: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdnSiteBinding {
    pub external_site_id: String,
    pub cname_target: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdnCertBindReq {
    pub tenant_id: i64,
    pub external_site_id: String,
    pub ssl_enabled: bool,
    pub force_https: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdnCertStatus {
    pub ssl_enabled: bool,
    pub force_https: bool,
    pub status: String,
}

/// Neutral SPI for external CDN provisioning (future Pro SaaS unlimited-traffic/domain CDN).
#[async_trait]
pub trait CdnSaasProvider: Send + Sync {
    fn provider_code(&self) -> &'static str;
    fn is_enabled(&self) -> bool;

    /// A configured provider is not by itself a grant for every tenant.
    fn tenant_enabled(&self, _tenant: i64) -> bool { false }

    /// Resolve a live or retiring verification key locally. Never perform network I/O here.
    fn callback_key(&self, _tenant: i64, _key_id: &str) -> Option<[u8; 32]> { None }

    /// Half-open recovery may only run a read-only probe, never a provisioning call.
    async fn probe(&self, _tenant: i64) -> Result<(), ProviderError> {
        Err(ProviderError::Unavailable("no health probe".into()))
    }

    async fn ensure_site(&self, req: CdnEnsureSiteReq) -> Result<CdnSiteBinding, ProviderError>;
    async fn update_site_status(
        &self,
        external_site_id: &str,
        enabled: bool,
    ) -> Result<(), ProviderError>;
    async fn delete_site(&self, external_site_id: &str) -> Result<(), ProviderError>;
    async fn bind_certificate(&self, req: CdnCertBindReq) -> Result<CdnCertStatus, ProviderError>;
}

/// Default MIT open-source no-op implementation.
#[derive(Debug, Default, Clone)]
pub struct NoopCdnSaasProvider;

#[async_trait]
impl CdnSaasProvider for NoopCdnSaasProvider {
    fn provider_code(&self) -> &'static str {
        "noop"
    }

    fn is_enabled(&self) -> bool {
        false
    }

    async fn ensure_site(&self, _req: CdnEnsureSiteReq) -> Result<CdnSiteBinding, ProviderError> {
        Err(ProviderError::Disabled)
    }

    async fn update_site_status(
        &self,
        _external_site_id: &str,
        _enabled: bool,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::Disabled)
    }

    async fn delete_site(&self, _external_site_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::Disabled)
    }

    async fn bind_certificate(&self, _req: CdnCertBindReq) -> Result<CdnCertStatus, ProviderError> {
        Err(ProviderError::Disabled)
    }
}
