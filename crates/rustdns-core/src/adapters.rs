use std::collections::BTreeMap;
use std::fmt;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::AppResult;

// ===================== External Adapter Configs =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdapterConfigStatus {
    pub adapter: String,
    pub enabled: bool,
    pub ready: bool,
    pub base_url_configured: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub config_error: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Clone, Default)]
pub struct AggregateDnsConfig {
    pub enabled: bool,
    pub base_url: String,
    pub uid: String,
    pub secret_key: String,
    pub connect_timeout_secs: u64,
    pub read_timeout_secs: u64,
}

impl AggregateDnsConfig {
    pub fn is_ready(&self) -> bool {
        self.enabled
            && !self.base_url.trim().is_empty()
            && !self.uid.trim().is_empty()
            && !self.secret_key.trim().is_empty()
    }
}

impl fmt::Debug for AggregateDnsConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AggregateDnsConfig")
            .field("enabled", &self.enabled)
            .field("base_url", &self.base_url)
            .field("uid_configured", &!self.uid.trim().is_empty())
            .field("secret_key", &"<redacted>")
            .field("connect_timeout_secs", &self.connect_timeout_secs)
            .field("read_timeout_secs", &self.read_timeout_secs)
            .finish()
    }
}

#[derive(Clone, Default)]
pub struct BtPanelConfig {
    pub enabled: bool,
    pub base_url: String,
    pub api_key: String,
    pub connect_timeout_secs: u64,
    pub read_timeout_secs: u64,
}

impl BtPanelConfig {
    pub fn is_ready(&self) -> bool {
        self.enabled
            && !self.base_url.trim().is_empty()
            && !self.api_key.trim().is_empty()
    }
}

impl fmt::Debug for BtPanelConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BtPanelConfig")
            .field("enabled", &self.enabled)
            .field("base_url", &self.base_url)
            .field("api_key", &"<redacted>")
            .field("connect_timeout_secs", &self.connect_timeout_secs)
            .field("read_timeout_secs", &self.read_timeout_secs)
            .finish()
    }
}

/// Resolves live integration credentials (DB `dnsr1_system_config` + env fallback).
#[async_trait]
pub trait IntegrationConfigSource: Send + Sync {
    async fn aggregate_dns_config(&self) -> AppResult<AggregateDnsConfig>;
    async fn zone_config(&self, _zone: &str) -> AppResult<AggregateDnsConfig> {
        self.aggregate_dns_config().await
    }
    async fn bt_panel_config(&self) -> AppResult<BtPanelConfig>;
    async fn external_calls_paused(&self) -> AppResult<bool>;
}

// ===================== Aggregate DNS Adapter =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateDnsDomain {
    pub id: String,
    pub name: String,
    pub provider_code: String,
    pub provider_type: Option<String>,
    pub raw: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateDnsRecord {
    pub record_id: String,
    pub name: String,
    pub record_type: String,
    pub line: String,
    pub value: String,
    pub ttl: Option<i32>,
    pub status: Option<String>,
    pub raw: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateDnsListPage {
    pub total: usize,
    #[serde(default)]
    pub total_known: bool,
    pub rows: Vec<AggregateDnsRecord>,
}

#[derive(Debug, Clone)]
pub struct AggregateDnsRecordReq {
    pub domain_id: String,
    pub record_id: Option<String>,
    pub host_record: String,
    pub record_type: String,
    pub record_line: String,
    pub record_value: String,
    pub status: Option<String>,
    pub ttl: Option<i32>,
    pub provider_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateDnsWriteResult {
    pub record_id: Option<String>,
    pub raw: Value,
}

pub type BeforeSendHook<'a> = Box<
    dyn FnOnce() -> std::pin::Pin<Box<dyn std::future::Future<Output = AppResult<()>> + Send + 'a>>
        + Send
        + 'a,
>;

#[async_trait]
pub trait AggregateDnsClient: Send + Sync {
    async fn certificates_for_zone(&self, _zone: &str, _offset:usize) -> AppResult<Vec<Value>> { Err(crate::error::AppError::BadRequest("不支持此证书来源".into())) }
    async fn config_status(&self) -> AdapterConfigStatus;

    async fn list_domains(
        &self,
        offset: usize,
        limit: usize,
        extra: &BTreeMap<String, String>,
    ) -> AppResult<Vec<AggregateDnsDomain>>;

    async fn get_domain(&self, domain_id: &str) -> AppResult<Option<AggregateDnsDomain>>;

    async fn list_records(
        &self,
        domain_id: &str,
        subdomain: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> AppResult<AggregateDnsListPage>;

    async fn create_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult>;

    /// Like `create_record`, but invokes `before_send` strictly after all local/config/pause/URL/client
    /// pre-send checks succeed and immediately before transmitting the HTTP request.
    async fn create_record_fenced(
        &self,
        req: &AggregateDnsRecordReq,
        before_send: BeforeSendHook<'_>,
    ) -> AppResult<AggregateDnsWriteResult> {
        before_send().await?;
        self.create_record(req).await
    }

    async fn update_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult>;

    async fn update_record_status(
        &self,
        domain_id: &str,
        record_id: &str,
        status: &str,
    ) -> AppResult<Value>;

    async fn delete_record(&self, domain_id: &str, record_id: &str) -> AppResult<Value>;
}

// ===================== Baota Panel Adapter =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BtPanelResponse {
    pub status_code: u16,
    pub success: bool,
    pub message: String,
    pub body: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BtSiteSummary {
    pub id: i64,
    pub name: String,
    pub path: String,
    pub status: String,
}

#[async_trait]
pub trait BtPanelClient: Send + Sync {
    async fn config_status(&self) -> AdapterConfigStatus;

    async fn get_network_status(&self) -> AppResult<BtPanelResponse>;

    async fn list_sites(&self, page: u32, limit: u32, search: &str) -> AppResult<Vec<BtSiteSummary>>;

    async fn add_site(
        &self,
        domain: &str,
        site_path: &str,
        php_version: &str,
        remark: &str,
    ) -> AppResult<BtPanelResponse>;

    async fn add_domain(&self, site_id: i64, site_name: &str, domain: &str) -> AppResult<BtPanelResponse>;

    async fn get_file_body(&self, path: &str) -> AppResult<BtPanelResponse>;

    async fn save_file_body(&self, path: &str, data: &str) -> AppResult<BtPanelResponse>;

    async fn reload_nginx(&self) -> AppResult<BtPanelResponse>;

    async fn start_site(&self, site_id: i64, site_name: &str) -> AppResult<BtPanelResponse>;

    async fn stop_site(&self, site_id: i64, site_name: &str) -> AppResult<BtPanelResponse>;
}
