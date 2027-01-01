use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::serde_dt;

// ===================== DNS Record & Sync Constants =====================

pub const RECORD_STATUS_ENABLED: i32 = 0;
pub const RECORD_STATUS_PAUSED: i32 = 1;
pub const RECORD_STATUS_EXPIRED: i32 = 2;

pub const SYNC_OP_CREATE: &str = "CREATE";
pub const SYNC_OP_UPDATE: &str = "UPDATE";
pub const SYNC_OP_PAUSE: &str = "PAUSE";
pub const SYNC_OP_RESUME: &str = "RESUME";
pub const SYNC_OP_DELETE: &str = "DELETE";
pub const SYNC_OP_EXPIRE_DELETE: &str = "EXPIRE_DELETE";
pub const SYNC_OP_DELETED_CLEANUP: &str = "DELETED_CLEANUP";
pub const SYNC_OP_FORCE_REPAIR: &str = "FORCE_REPAIR";

/// Canonical 4-decimal currency rounding for point balances (`DECIMAL(18,4)`).
pub fn round_points(amount: Decimal) -> Decimal {
    use rust_decimal::RoundingStrategy;
    if amount <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    let rounded = amount.round_dp_with_strategy(4, RoundingStrategy::MidpointAwayFromZero);
    let min_positive = Decimal::new(1, 4);
    if rounded == Decimal::ZERO { min_positive } else { rounded }
}

pub const SYNC_STATUS_PENDING: &str = "PENDING";
pub const SYNC_STATUS_RUNNING: &str = "RUNNING";
pub const SYNC_STATUS_SUCCESS: &str = "SUCCESS";
pub const SYNC_STATUS_FAILED: &str = "FAILED";
pub const SYNC_STATUS_DEAD: &str = "DEAD";

pub const RECORD_SYNC_QUEUED: &str = "QUEUED";
pub const RECORD_SYNC_CREATING: &str = "CREATING";
pub const RECORD_SYNC_SYNCED: &str = "SYNCED";
pub const RECORD_SYNC_FAILED: &str = "FAILED";
pub const RECORD_SYNC_LOCAL_ONLY: &str = "LOCAL_ONLY";
pub const RECORD_SYNC_SKIPPED: &str = "SKIPPED";

pub const API_KEY_SCOPE_READ: &str = "dnsRead";
pub const API_KEY_SCOPE_CREATE: &str = "create";
pub const API_KEY_SCOPE_RESOLVE: &str = "resolve";
pub const API_KEY_SCOPE_RENEW: &str = "renew";
pub const API_KEY_SCOPE_DELETE: &str = "delete";

pub const ALL_API_KEY_SCOPES: &[&str] = &[
    API_KEY_SCOPE_READ,
    API_KEY_SCOPE_CREATE,
    API_KEY_SCOPE_RESOLVE,
    API_KEY_SCOPE_RENEW,
    API_KEY_SCOPE_DELETE,
];

// ===================== Domain Catalog & Plans & Tags =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainTagRecord {
    pub id: i64,
    pub tag_code: String,
    pub tag_name: String,
    pub tag_type: String,
    pub status: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainTagQuery {
    pub tag_code: Option<String>,
    pub tag_name: Option<String>,
    pub tag_type: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpsertDomainTagCmd {
    pub id: Option<i64>,
    pub tag_code: String,
    pub tag_name: String,
    pub tag_type: String,
    pub status: String,
    pub sort_order: i32,
    pub operator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscountTemplateRecord {
    pub id: i64,
    pub template_name: String,
    pub activity_name: Option<String>,
    pub monthly_rate: Decimal,
    pub quarterly_rate: Decimal,
    pub semiannual_rate: Decimal,
    pub yearly_rate: Decimal,
    pub status: String,
    pub sort_order: i32,
    pub tenant_id: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscountTemplateQuery {
    pub template_name: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpsertDiscountTemplateCmd {
    pub id: Option<i64>,
    pub template_name: String,
    pub activity_name: Option<String>,
    pub monthly_rate: Decimal,
    pub quarterly_rate: Decimal,
    pub semiannual_rate: Decimal,
    pub yearly_rate: Decimal,
    pub status: String,
    pub sort_order: i32,
    pub tenant_id: i64,
    pub operator: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordTypeQuery {
    pub type_code: Option<String>,
    pub type_name: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpsertRecordTypeCmd {
    pub id: Option<i64>,
    pub type_code: String,
    pub type_name: String,
    pub status: String,
    pub sort_order: i32,
    pub operator: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainPlanQuery {
    pub domain_id: Option<i64>,
    pub plan_name: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpsertDomainCmd {
    pub id: Option<i64>,
    pub aggregate_domain_id: Option<String>,
    pub domain_name: String,
    pub provider_code: String,
    pub provider_type: Option<String>,
    pub filing_number: Option<String>,
    pub filing_type: Option<String>,
    pub base_points: Decimal,
    pub require_real_name: bool,
    pub shared: bool,
    pub blocked_prefixes: Option<String>,
    pub group_id: Option<i64>,
    pub hidden_status: i32,
    pub tag: Option<String>,
    pub price_mode: String,
    pub discount_template_id: Option<i64>,
    pub status: String,
    pub sort_order: i32,
    pub tenant_id: i64,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct BatchUpdateDomainCmd {
    pub ids: Vec<i64>,
    pub status: Option<String>,
    pub hidden_status: Option<i32>,
    pub require_real_name: Option<bool>,
    pub shared: Option<bool>,
    pub group_id: Option<Option<i64>>,
    pub base_points: Option<Decimal>,
    pub blocked_prefixes: Option<String>,
    pub tag: Option<Option<String>>,
    pub price_mode: Option<String>,
    pub discount_template_id: Option<Option<i64>>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpsertDomainPlanCmd {
    pub id: Option<i64>,
    pub domain_id: i64,
    pub plan_name: String,
    pub days: i32,
    pub lowest_points: Decimal,
    pub sold_points: Decimal,
    pub renewal_points: Decimal,
    pub merchant_points: Decimal,
    pub status: String,
    pub sort_order: i32,
    pub tenant_id: i64,
    pub operator: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicDomainsQuery {
    #[serde(skip)]
    pub tenant_id: i64,
    #[serde(skip)]
    pub site_id: Option<i64>,
    pub group_type: Option<String>,
    pub sort_by: Option<String>,
    pub keyword: Option<String>,
    pub page_num: Option<u64>,
    pub page_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicDomainRow {
    pub id: i64,
    pub domain_name: String,
    pub filing_number: Option<String>,
    pub filing_type: Option<String>,
    pub base_points: Decimal,
    pub require_real_name: bool,
    pub tag: Option<String>,
    pub price_mode: String,
    pub status: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicDomainsPayload {
    pub group_type: String,
    pub sort_by: String,
    pub total: u64,
    pub group_counts: Value,
    pub rows: Vec<PublicDomainRow>,
}

// ===================== DNS Record Write Lifecycle =====================

#[derive(Debug, Clone)]
pub struct CreateDnsRecordCmd {
    pub target_user_id: i64,
    pub tenant_id: i64,
    pub domain_id: i64,
    pub plan_id: Option<i64>,
    pub record_no: String,
    pub host_record: String,
    pub fqdn: String,
    pub main_domain: String,
    pub provider_type: Option<String>,
    pub record_type: String,
    pub record_line: String,
    pub record_value: String,
    pub ttl: i32,
    pub expire_time: Option<DateTime<Utc>>,
    pub tag: Option<String>,
    pub charge_points: Decimal,
    pub ledger_no: Option<String>,
    pub idempotency_key: Option<String>,
    pub check_member_limits: bool,
    pub enqueue_sync: bool,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpdateDnsRecordCmd {
    pub record_id: i64,
    pub host_record: String,
    pub fqdn: String,
    pub record_type: String,
    pub record_line: String,
    pub record_value: String,
    pub ttl: i32,
    pub tag: Option<String>,
    pub status: Option<i32>,
    pub expire_time: Option<Option<DateTime<Utc>>>,
    pub charge_points: Decimal,
    pub ledger_no: Option<String>,
    pub idempotency_key: Option<String>,
    pub is_admin_override: bool,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct RenewDnsRecordCmd {
    pub record_id: i64,
    pub plan_id: i64,
    pub days: i32,
    pub charge_points: Decimal,
    pub ledger_no: Option<String>,
    pub idempotency_key: Option<String>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct PauseDnsRecordCmd {
    pub record_id: i64,
    pub reason: Option<String>,
    pub is_admin: bool,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct ResumeDnsRecordCmd {
    pub record_id: i64,
    pub business_remark: Option<String>,
    pub is_admin: bool,
    pub operator: String,
}

// ===================== Independent DNS API Keys =====================

#[derive(Debug, Clone)]
pub struct ApiKeyRecord {
    pub id: i64,
    pub user_id: i64,
    pub tenant_id: i64,
    pub key_prefix: String,
    pub key_hash: [u8; 32],
    pub name: String,
    pub scopes: Vec<String>,
    pub domain_ids: Option<Vec<i64>>,
    pub record_ids: Option<Vec<i64>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
}

/// Safe public view of an API key (never exposes raw secret or key_hash).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyView {
    pub id: i64,
    pub name: String,
    pub key_prefix: String,
    pub scopes: Vec<String>,
    pub domain_ids: Option<Vec<i64>>,
    pub record_ids: Option<Vec<i64>>,
    pub all_domains: bool,
    pub all_records: bool,
    pub active: bool,
    #[serde(with = "serde_dt::option")]
    pub expires_at: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub revoked_at: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub last_used_at: Option<DateTime<Utc>>,
}

impl ApiKeyRecord {
    pub fn to_view(&self, now: DateTime<Utc>) -> ApiKeyView {
        let active = self.revoked_at.is_none()
            && self.expires_at.is_none_or(|exp| exp > now);
        ApiKeyView {
            id: self.id,
            name: self.name.clone(),
            key_prefix: self.key_prefix.clone(),
            scopes: self.scopes.clone(),
            all_domains: self.domain_ids.is_none(),
            all_records: self.record_ids.is_none(),
            domain_ids: self.domain_ids.clone(),
            record_ids: self.record_ids.clone(),
            active,
            expires_at: self.expires_at,
            revoked_at: self.revoked_at,
            last_used_at: self.last_used_at,
        }
    }
}

/// Returned once at API key creation time with the plaintext token.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyCreatedView {
    pub key: ApiKeyView,
    pub token: String,
}

#[derive(Debug, Clone)]
pub struct CreateApiKeyCmd {
    pub user_id: i64,
    pub tenant_id: i64,
    pub key_prefix: String,
    pub key_hash: [u8; 32],
    pub name: String,
    pub scopes: Vec<String>,
    pub domain_ids: Option<Vec<i64>>,
    pub record_ids: Option<Vec<i64>>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct UpdateApiKeyCmd {
    pub id: i64,
    pub user_id: i64,
    pub tenant_id: i64,
    pub name: String,
    pub scopes: Vec<String>,
    pub domain_ids: Option<Vec<i64>>,
    pub record_ids: Option<Vec<i64>>,
    pub expires_at: Option<DateTime<Utc>>,
}

/// Resolved API key caller context for `/open-api/v1` and `/api/domain_name/api`.
#[derive(Debug, Clone)]
pub struct ApiKeyAuthContext {
    pub key_id: i64,
    pub user_id: i64,
    pub user_name: String,
    pub tenant_id: i64,
    pub key_prefix: String,
    pub key_hash_hex: String,
    pub scopes: Vec<String>,
    pub domain_ids: Option<Vec<i64>>,
    pub record_ids: Option<Vec<i64>>,
}

impl ApiKeyAuthContext {
    pub fn has_scope(&self, scope: &str) -> bool {
        self.scopes.iter().any(|s| s == scope)
    }

    pub fn allows_all_domains(&self) -> bool {
        self.domain_ids.is_none()
    }

    pub fn allows_domain(&self, domain_id: i64) -> bool {
        match &self.domain_ids {
            None => true,
            Some(ids) => ids.contains(&domain_id),
        }
    }

    pub fn allows_record(&self, record_id: i64) -> bool {
        match &self.record_ids {
            None => true,
            Some(ids) => ids.contains(&record_id),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ApiAccessLogEntry {
    pub endpoint: String,
    pub user_id: Option<i64>,
    pub tenant_id: i64,
    pub token_hash: Option<String>,
    pub success: bool,
    pub message: String,
    pub request_summary: String,
}

// ===================== Baota Reverse Proxy =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyNodeRecord {
    pub id: i64,
    pub node_code: String,
    pub node_name: String,
    pub node_url: String,
    pub entry_host: Option<String>,
    pub bt_config_ref: Option<String>,
    pub health_status: String,
    pub capacity_limit: i32,
    pub used_capacity: i32,
    #[serde(with = "serde_dt::option")]
    pub last_check_time: Option<DateTime<Utc>>,
    pub last_check_message: Option<String>,
    pub last_bt_status: Option<String>,
    pub status: String,
    #[serde(skip_serializing)]
    pub config_json: Option<String>,
    pub tenant_id: i64,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyNodeQuery {
    pub node_code: Option<String>,
    pub node_name: Option<String>,
    pub status: Option<String>,
    pub health_status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpsertProxyNodeCmd {
    pub id: Option<i64>,
    pub node_code: String,
    pub node_name: String,
    pub node_url: String,
    pub entry_host: Option<String>,
    pub bt_config_ref: Option<String>,
    pub capacity_limit: i32,
    pub status: String,
    pub config_json: Option<String>,
    pub tenant_id: i64,
    pub operator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxySiteRecord {
    pub id: i64,
    pub mapping_no: String,
    pub record_id: i64,
    pub user_id: i64,
    pub tenant_id: i64,
    pub node_id: i64,
    pub bt_site_id: Option<i64>,
    pub site_name: String,
    pub access_domain: String,
    pub origin_url: String,
    pub proxy_path: String,
    pub proxy_host_header: String,
    pub proxy_timeout_seconds: i32,
    pub cache_enabled: i32,
    pub ssl_enabled: i32,
    pub force_https: i32,
    pub rewrite_config_path: String,
    pub proxy_config: String,
    pub status: String,
    pub bind_status: String,
    pub proxy_status: String,
    pub last_action: Option<String>,
    pub last_success: i32,
    pub last_message: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub last_action_time: Option<DateTime<Utc>>,
    pub last_operation_id: Option<i64>,
    pub node_name: Option<String>,
    pub record_no: Option<String>,
    pub fqdn: Option<String>,
    pub user_name: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxySiteQuery {
    pub node_id: Option<i64>,
    pub record_id: Option<i64>,
    pub access_domain: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CreateProxySiteCmd {
    pub mapping_no: String,
    pub record_id: i64,
    pub user_id: i64,
    pub tenant_id: i64,
    pub node_id: i64,
    pub site_name: String,
    pub access_domain: String,
    pub origin_url: String,
    pub proxy_path: String,
    pub proxy_host_header: String,
    pub proxy_timeout_seconds: i32,
    pub cache_enabled: i32,
    pub ssl_enabled: i32,
    pub force_https: i32,
    pub rewrite_config_path: String,
    pub proxy_config: String,
    pub remark: Option<String>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpdateProxySiteStateCmd {
    pub site_id: i64,
    pub bt_site_id: Option<i64>,
    pub status: String,
    pub bind_status: String,
    pub proxy_status: String,
    pub last_action: String,
    pub last_success: i32,
    pub last_message: String,
    pub last_operation_id: Option<i64>,
    pub operator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyOperationLogRecord {
    pub id: i64,
    pub node_id: Option<i64>,
    pub proxy_site_id: Option<i64>,
    pub record_id: Option<i64>,
    pub mapping_no: Option<String>,
    pub operation: String,
    pub request_payload: Option<String>,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub success: i32,
    pub message: Option<String>,
    pub tenant_id: i64,
    pub node_name: Option<String>,
    pub site_name: Option<String>,
    pub access_domain: Option<String>,
    pub record_no: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyLogQuery {
    pub node_id: Option<i64>,
    pub proxy_site_id: Option<i64>,
    pub record_id: Option<i64>,
    pub operation: Option<String>,
}

#[derive(Debug, Clone)]
pub struct InsertProxyLogCmd {
    pub node_id: Option<i64>,
    pub proxy_site_id: Option<i64>,
    pub record_id: Option<i64>,
    pub mapping_no: Option<String>,
    pub operation: String,
    pub request_payload: Option<String>,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub success: bool,
    pub message: String,
    pub tenant_id: i64,
    pub operator: String,
}

// ===================== Sync Queue, Leases & Pause Windows =====================

#[derive(Debug, Clone)]
pub struct ClaimedJobLease {
    pub job_key: String,
    pub owner: [u8; 16],
    pub fencing_token: u64,
    pub lease_until: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct ClaimedSyncTask {
    pub id: i64,
    pub record_id: i64,
    pub record_no: String,
    pub operation: String,
    pub priority: i32,
    pub attempts: i32,
    pub max_attempts: i32,
    pub request_payload: Option<String>,
    pub record_version: u64,
    pub owner: [u8; 16],
    pub fencing_token: u64,
    pub lease_until: DateTime<Utc>,
    pub create_time: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DnsPauseWindowRecord {
    pub id: i64,
    pub record_id: i64,
    pub record_no: String,
    pub fqdn: String,
    pub user_id: i64,
    pub tenant_id: i64,
    pub domain_id: i64,
    pub paused_at: DateTime<Utc>,
    pub task_id: Option<i64>,
}

/// Snapshot loaded by the worker immediately before upstream execution.
#[derive(Debug, Clone)]
pub struct SyncExecutionContext {
    pub task_id: i64,
    pub record: Option<crate::models::DnsRecordItem>,
    pub domain_name: Option<String>,
    pub domain_aggregate_id: Option<String>,
    pub domain_provider_code: Option<String>,
    pub pause_window: Option<DnsPauseWindowRecord>,
    /// True if another record row shares the same FQDN with a higher ID or `del_flag = '0'`.
    pub has_reassigned_peer: bool,
    /// Current database UTC timestamp at snapshot read time.
    pub db_now: DateTime<Utc>,
}

/// Result of atomically reserving a destructive upstream sync (`DELETE`/`EXPIRE_DELETE`/`DELETED_CLEANUP`)
/// against live record version, pause window, peer ownership, and task lease fence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestructiveReserveResult {
    Reserved,
    StaleCancelled(String),
    OwnershipConflict(String),
    LeaseLost,
}

#[derive(Debug, Clone)]
pub enum SyncTaskOutcome {
    Success {
        message: String,
    },
    Retry {
        next_run_at: DateTime<Utc>,
        error: String,
        raise_max_attempts_to: Option<i32>,
    },
    Dead {
        error: String,
    },
}

#[derive(Debug, Clone)]
pub struct CompleteSyncTaskCmd {
    pub task_id: i64,
    pub owner: [u8; 16],
    pub fencing_token: u64,
    pub outcome: SyncTaskOutcome,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct ApplySyncRecordUpdate {
    pub task_id: i64,
    pub owner: [u8; 16],
    pub fencing_token: u64,
    pub record_id: i64,
    pub record_no: String,
    pub aggregate_record_id: Option<String>,
    pub sync_status: String,
    pub sync_error: Option<String>,
    pub mark_deleted: bool,
    pub clear_pause_window: bool,
    pub op_log_action: String,
    pub op_log_success: bool,
    pub op_log_message: String,
    pub op_log_payload: Option<String>,
    pub operator: String,
}
