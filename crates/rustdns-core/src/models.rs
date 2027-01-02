use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::features::FeatureCapabilities;
use crate::serde_dt;

// ===================== Bootstrap & Ready =====================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirstBootResult {
    Initialized { admin_user_id: i64 },
    AlreadyInstalled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadyStatus {
    pub db_ok: bool,
    pub migration_version: u64,
    pub installed: bool,
    pub data_dir_ok: bool,
}

// ===================== Auth & Sessions =====================

#[derive(Debug, Clone)]
pub struct UserRecord {
    pub user_id: i64,
    pub dept_id: Option<i64>,
    pub user_name: String,
    pub nick_name: String,
    pub user_type: String,
    pub email: String,
    pub phonenumber: String,
    pub sex: String,
    pub avatar: String,
    pub password_hash: String,
    pub status: String,
    pub del_flag: String,
    pub login_ip: String,
    pub login_date: Option<DateTime<Utc>>,
    pub pwd_update_date: Option<DateTime<Utc>>,
    pub auth_version: i64,
    pub create_by: String,
    pub create_time: Option<DateTime<Utc>>,
    pub update_by: String,
    pub update_time: Option<DateTime<Utc>>,
    pub remark: Option<String>,
}

/// Safe public projection of `sys_user` (never serializes password hashes).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserView {
    pub user_id: i64,
    pub dept_id: Option<i64>,
    pub user_name: String,
    pub nick_name: String,
    pub email: String,
    pub phonenumber: String,
    pub sex: String,
    pub avatar: String,
    pub status: String,
    pub del_flag: String,
    pub login_ip: String,
    #[serde(with = "serde_dt::option")]
    pub login_date: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub pwd_update_date: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
    pub remark: Option<String>,
    pub admin: bool,
    pub dept: Option<DeptRecord>,
    pub roles: Vec<RoleRecord>,
}

impl UserRecord {
    pub fn to_view(&self, dept: Option<DeptRecord>, roles: Vec<RoleRecord>) -> UserView {
        let admin = self.user_id == 1 || roles.iter().any(|r| r.role_key == "admin");
        UserView {
            user_id: self.user_id,
            dept_id: self.dept_id,
            user_name: self.user_name.clone(),
            nick_name: self.nick_name.clone(),
            email: self.email.clone(),
            phonenumber: self.phonenumber.clone(),
            sex: self.sex.clone(),
            avatar: self.avatar.clone(),
            status: self.status.clone(),
            del_flag: self.del_flag.clone(),
            login_ip: self.login_ip.clone(),
            login_date: self.login_date,
            pwd_update_date: self.pwd_update_date,
            create_time: self.create_time,
            remark: self.remark.clone(),
            admin,
            dept,
            roles,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NewSession {
    pub sid_hash: [u8; 32],
    pub session_public_id: String,
    pub tenant_id: i64,
    pub user_id: i64,
    pub impersonator_user_id: Option<i64>,
    pub impersonator_sid_hash: Option<[u8; 32]>,
    pub impersonator_auth_version: Option<i64>,
    pub auth_version: i64,
    pub expires_at: DateTime<Utc>,
    pub ip_addr: String,
    pub ua_summary: String,
}

#[derive(Debug, Clone)]
pub struct SessionRecord {
    pub sid_hash: [u8; 32],
    pub session_public_id: String,
    pub tenant_id: i64,
    pub user_id: i64,
    pub impersonator_user_id: Option<i64>,
    pub auth_version: i64,
    pub issued_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub ip_addr: String,
    pub ua_summary: String,
}

/// Online user row compatible with RuoYi `views/monitor/online/index.vue`.
/// `tokenId` is a non-secret `session_public_id`, never a raw JWT or session secret.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineSessionView {
    pub token_id: String,
    pub user_name: String,
    pub dept_name: String,
    pub ipaddr: String,
    pub login_location: String,
    pub browser: String,
    pub os: String,
    pub login_time: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitDecision {
    Allowed { remaining: u32 },
    Locked { retry_after_secs: u64 },
}

// ===================== RBAC & System =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleRecord {
    pub role_id: i64,
    pub role_name: String,
    pub role_key: String,
    pub role_sort: i32,
    pub data_scope: String,
    pub menu_check_strictly: bool,
    pub dept_check_strictly: bool,
    pub status: String,
    pub del_flag: String,
    pub remark: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuRecord {
    pub menu_id: i64,
    pub menu_name: String,
    pub parent_id: i64,
    pub order_num: i32,
    pub path: String,
    pub component: Option<String>,
    pub query: Option<String>,
    pub route_name: String,
    pub is_frame: String,
    pub is_cache: String,
    pub menu_type: String,
    pub visible: String,
    pub status: String,
    pub perms: Option<String>,
    pub icon: String,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
    pub remark: Option<String>,
}

/// Vue router node returned by `GET /getRouters`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouterVo {
    pub name: String,
    pub path: String,
    pub hidden: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect: Option<String>,
    pub component: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub always_show: Option<bool>,
    pub meta: RouterMetaVo,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub children: Vec<RouterVo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouterMetaVo {
    pub title: String,
    pub icon: String,
    pub no_cache: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeptRecord {
    pub dept_id: i64,
    pub parent_id: i64,
    pub ancestors: String,
    pub dept_name: String,
    pub order_num: i32,
    pub leader: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub status: String,
    pub del_flag: String,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRecord {
    pub post_id: i64,
    pub post_code: String,
    pub post_name: String,
    pub post_sort: i32,
    pub status: String,
    pub remark: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictTypeRecord {
    pub dict_id: i64,
    pub dict_name: String,
    pub dict_type: String,
    pub status: String,
    pub remark: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictDataRecord {
    pub dict_code: i64,
    pub dict_sort: i32,
    pub dict_label: String,
    pub dict_value: String,
    pub dict_type: String,
    pub css_class: Option<String>,
    pub list_class: Option<String>,
    pub is_default: String,
    pub status: String,
    pub remark: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SysConfigRecord {
    pub config_id: i64,
    pub config_name: String,
    pub config_key: String,
    pub config_value: String,
    pub config_type: String,
    pub remark: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoticeRecord {
    pub notice_id: i64,
    pub notice_title: String,
    pub notice_type: String,
    pub notice_content: String,
    pub status: String,
    pub popup_flag: bool,
    pub register_popup_flag: bool,
    pub popup_daily_flag: bool,
    pub top_flag: bool,
    pub is_read: bool,
    pub create_by: String,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub publish_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperLogRecord {
    pub oper_id: i64,
    pub title: String,
    pub business_type: i32,
    pub method: String,
    pub request_method: String,
    pub operator_type: i32,
    pub oper_name: String,
    pub dept_name: String,
    pub oper_url: String,
    pub oper_ip: String,
    pub oper_location: String,
    pub oper_param: String,
    pub json_result: String,
    pub status: i32,
    pub error_msg: String,
    #[serde(with = "serde_dt::option")]
    pub oper_time: Option<DateTime<Utc>>,
    pub cost_time: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInfoRecord {
    pub info_id: i64,
    pub user_name: String,
    pub ipaddr: String,
    pub login_location: String,
    pub browser: String,
    pub os: String,
    pub status: String,
    pub msg: String,
    #[serde(with = "serde_dt::option")]
    pub login_time: Option<DateTime<Utc>>,
}

// ===================== Tenant & Profile =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantRecord {
    pub id: i64,
    pub owner_user_id: i64,
    pub tenant_code: String,
    pub tenant_name: String,
    pub tenant_type: String,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub bind_domain: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub expire_time: Option<DateTime<Utc>>,
    pub commission_rate: Decimal,
    pub status: String,
    pub can_edit_site_info: bool,
    pub can_bind_own_domain: bool,
    pub can_manage_own_domains: bool,
    pub can_config_payment: bool,
    pub can_config_smtp: bool,
    pub can_view_own_users: bool,
    pub can_manage_own_users: bool,
    pub can_view_orders: bool,
    pub can_view_records: bool,
    pub del_flag: String,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberGroupRecord {
    pub id: i64,
    pub tenant_id: i64,
    pub group_code: String,
    pub group_name: String,
    pub lowest_points: Decimal,
    pub sold_points: Decimal,
    pub discount_rate: Decimal,
    pub max_records: i32,
    pub require_real_name: bool,
    pub allow_hidden_domain: bool,
    pub default_flag: bool,
    pub status: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserMemberRecord {
    pub id: i64,
    pub user_id: i64,
    pub group_id: i64,
    pub tenant_id: i64,
    #[serde(with = "serde_dt::option")]
    pub start_time: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub expire_time: Option<DateTime<Utc>>,
    pub status: String,
    pub group_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserProfileRecord {
    pub user_id: i64,
    pub tenant_id: i64,
    pub parent_user_id: Option<i64>,
    pub user_category: String,
    pub realname_status: i32,
    pub real_name_masked: Option<String>,
    pub idcard_masked: Option<String>,
    pub phone_auth_status: i32,
    pub new_user_guide_dismissed: bool,
    pub exchange_spotlight_dismissed: bool,
    pub register_source: Option<String>,
    pub status: String,
    pub user_name: Option<String>,
    pub nick_name: Option<String>,
    pub email: Option<String>,
    pub point_balance: Decimal,
    pub member_group_id: Option<i64>,
    pub member_group_name: Option<String>,
    pub tenant_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteMessageRecord {
    pub id: i64,
    pub user_id: i64,
    pub tenant_id: i64,
    pub msg_title: String,
    pub msg_content: String,
    pub msg_type: String,
    pub read_status: i32,
    #[serde(with = "serde_dt::option")]
    pub read_time: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

// ===================== DNS Read-Only (Wave 1) =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainRecord {
    pub id: i64,
    pub aggregate_domain_id: Option<String>,
    pub domain_name: String,
    pub provider_code: String,
    pub provider_type: Option<String>,
    pub filing_number: Option<String>,
    pub filing_type: Option<String>,
    pub base_points: Decimal,
    pub require_real_name: bool,
    pub risk_detection_enabled: bool,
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
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainPlanRecord {
    pub id: i64,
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
    pub domain_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordTypeRecord {
    pub id: i64,
    pub type_code: String,
    pub type_name: String,
    pub status: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsRecordItem {
    pub id: i64,
    pub record_no: String,
    pub user_id: i64,
    pub domain_id: i64,
    pub plan_id: Option<i64>,
    pub aggregate_record_id: Option<String>,
    pub host_record: String,
    pub fqdn: String,
    pub main_domain: String,
    pub provider_type: Option<String>,
    pub record_type: String,
    pub record_line: String,
    pub record_value: String,
    pub ttl: i32,
    #[serde(with = "serde_dt::option")]
    pub expire_time: Option<DateTime<Utc>>,
    pub status: i32,
    pub sync_status: String,
    pub sync_error: Option<String>,
    pub tag: Option<String>,
    pub pause_reason: Option<String>,
    pub ssl_enabled: bool,
    pub force_https: bool,
    pub ssl_status: Option<String>,
    pub tenant_id: i64,
    pub del_flag: String,
    #[serde(default)]
    pub record_version: u64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pending_delete_task_id: Option<i64>,
    pub user_name: Option<String>,
    pub domain_name: Option<String>,
    pub plan_name: Option<String>,
    #[serde(with = "serde_dt::option")]
    pub create_time: Option<DateTime<Utc>>,
    #[serde(with = "serde_dt::option")]
    pub update_time: Option<DateTime<Utc>>,
}

// ===================== Portal Minimal (Wave 1) =====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicPortalPayload {
    pub site: Value,
    pub stats: Value,
    pub features: FeatureCapabilities,
    pub notices: Vec<Value>,
    pub actions: Value,
    pub template: String,
    pub maintenance: Value,
}

// ===================== Queries & Mutations =====================

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserQuery {
    pub user_name: Option<String>,
    pub phonenumber: Option<String>,
    pub status: Option<String>,
    pub dept_id: Option<i64>,
    #[serde(rename = "params[beginTime]")]
    pub begin_time: Option<String>,
    #[serde(rename = "params[endTime]")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleQuery {
    pub role_name: Option<String>,
    pub role_key: Option<String>,
    pub status: Option<String>,
    #[serde(rename = "params[beginTime]")]
    pub begin_time: Option<String>,
    #[serde(rename = "params[endTime]")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuQuery {
    pub menu_name: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictTypeQuery {
    pub dict_name: Option<String>,
    pub dict_type: Option<String>,
    pub status: Option<String>,
    #[serde(rename = "params[beginTime]")]
    pub begin_time: Option<String>,
    #[serde(rename = "params[endTime]")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictDataQuery {
    pub dict_type: Option<String>,
    pub dict_label: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigQuery {
    pub config_name: Option<String>,
    pub config_key: Option<String>,
    pub config_type: Option<String>,
    #[serde(rename = "params[beginTime]")]
    pub begin_time: Option<String>,
    #[serde(rename = "params[endTime]")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoticeQuery {
    pub notice_title: Option<String>,
    pub notice_type: Option<String>,
    pub create_by: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperLogQuery {
    pub title: Option<String>,
    pub oper_name: Option<String>,
    pub business_type: Option<i32>,
    pub status: Option<i32>,
    #[serde(rename = "params[beginTime]")]
    pub begin_time: Option<String>,
    #[serde(rename = "params[endTime]")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInfoQuery {
    pub ipaddr: Option<String>,
    pub user_name: Option<String>,
    pub status: Option<String>,
    #[serde(rename = "params[beginTime]")]
    pub begin_time: Option<String>,
    #[serde(rename = "params[endTime]")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineSessionQuery {
    pub ipaddr: Option<String>,
    pub user_name: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantQuery {
    pub tenant_code: Option<String>,
    pub tenant_name: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserProfileQuery {
    pub user_name: Option<String>,
    pub email: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainQuery {
    pub keyword: Option<String>,
    pub domain_id: Option<i64>,
    pub domain_name: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsRecordQuery {
    pub domain_id: Option<i64>,
    pub user_id: Option<i64>,
    pub fqdn: Option<String>,
    pub host_record: Option<String>,
    pub record_type: Option<String>,
    pub record_value: Option<String>,
    pub status: Option<i32>,
    pub sync_status: Option<String>,
    pub deleted_only: bool,
}

#[derive(Debug, Clone)]
pub struct CreateUserCmd {
    pub dept_id: Option<i64>,
    pub user_name: String,
    pub nick_name: String,
    pub email: String,
    pub phonenumber: String,
    pub sex: String,
    pub password_hash: String,
    pub status: String,
    pub remark: Option<String>,
    pub role_ids: Vec<i64>,
    pub tenant_id: i64,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpdateUserCmd {
    pub user_id: i64,
    pub dept_id: Option<i64>,
    pub nick_name: String,
    pub email: String,
    pub phonenumber: String,
    pub sex: String,
    pub status: Option<String>,
    pub remark: Option<String>,
    pub role_ids: Option<Vec<i64>>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpsertRoleCmd {
    pub role_id: Option<i64>,
    pub role_name: String,
    pub role_key: String,
    pub role_sort: i32,
    pub data_scope: String,
    pub menu_check_strictly: bool,
    pub dept_check_strictly: bool,
    pub status: String,
    pub remark: Option<String>,
    pub menu_ids: Vec<i64>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpsertMenuCmd {
    pub menu_id: Option<i64>,
    pub parent_id: i64,
    pub menu_name: String,
    pub order_num: i32,
    pub path: String,
    pub component: Option<String>,
    pub query: Option<String>,
    pub route_name: String,
    pub is_frame: String,
    pub is_cache: String,
    pub menu_type: String,
    pub visible: String,
    pub status: String,
    pub perms: Option<String>,
    pub icon: String,
    pub remark: Option<String>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpsertDictTypeCmd {
    pub dict_id: Option<i64>,
    pub dict_name: String,
    pub dict_type: String,
    pub status: String,
    pub remark: Option<String>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpsertDictDataCmd {
    pub dict_code: Option<i64>,
    pub dict_sort: i32,
    pub dict_label: String,
    pub dict_value: String,
    pub dict_type: String,
    pub css_class: Option<String>,
    pub list_class: Option<String>,
    pub is_default: String,
    pub status: String,
    pub remark: Option<String>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpsertConfigCmd {
    pub config_id: Option<i64>,
    pub config_name: String,
    pub config_key: String,
    pub config_value: String,
    pub config_type: String,
    pub remark: Option<String>,
    pub operator: String,
}

#[derive(Debug, Clone)]
pub struct UpsertTenantCmd {
    pub id: Option<i64>,
    pub owner_user_id: i64,
    pub tenant_code: String,
    pub tenant_name: String,
    pub tenant_type: String,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub bind_domain: Option<String>,
    pub expire_time: Option<DateTime<Utc>>,
    pub commission_rate: Decimal,
    pub status: String,
    pub can_edit_site_info: bool,
    pub can_bind_own_domain: bool,
    pub can_manage_own_domains: bool,
    pub can_config_payment: bool,
    pub can_config_smtp: bool,
    pub can_view_own_users: bool,
    pub can_manage_own_users: bool,
    pub can_view_orders: bool,
    pub can_view_records: bool,
    pub operator: String,
}
