use std::collections::HashMap;
use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::auth::{AuthContext, TenantScope};
use crate::dns_models::*;
use crate::error::AppResult;
use crate::models::*;
use crate::response::PageQuery;

/// Database bootstrap, idempotent MySQL 5.7+ schema migration, and readiness probes.
#[async_trait]
pub trait BootstrapRepo: Send + Sync {
    async fn run_migrations(&self) -> AppResult<u64>;

    async fn run_first_boot(
        &self,
        admin_username: &str,
        admin_email: &str,
        password_hash: &str,
    ) -> AppResult<FirstBootResult>;

    async fn check_ready(&self) -> AppResult<ReadyStatus>;
}

/// MySQL-backed revocable session store (zero Redis).
#[async_trait]
pub trait SessionRepo: Send + Sync {
    async fn create_session(&self, session: NewSession) -> AppResult<()>;

    async fn get_active_session(&self, sid_hash: &[u8; 32]) -> AppResult<Option<SessionRecord>>;

    async fn touch_session(&self, sid_hash: &[u8; 32], new_expires_at: DateTime<Utc>) -> AppResult<bool>;

    async fn revoke_session(&self, sid_hash: &[u8; 32]) -> AppResult<bool>;

    async fn revoke_by_public_id(&self, public_id: &str, scope: TenantScope) -> AppResult<bool>;

    async fn revoke_user_sessions(&self, user_id: i64) -> AppResult<u64>;

    async fn list_online_sessions(
        &self,
        query: &OnlineSessionQuery,
        page: &PageQuery,
        scope: TenantScope,
    ) -> AppResult<(Vec<OnlineSessionView>, u64)>;

    async fn purge_expired_sessions(&self, limit: u32) -> AppResult<u64>;
}

/// MySQL-backed single-use captcha / email verification code store.
#[async_trait]
pub trait CaptchaRepo: Send + Sync {
    async fn store_captcha(
        &self,
        challenge: [u8; 16],
        scope_hash: [u8; 32],
        answer_mac: [u8; 32],
        expires_at: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Atomically marks matching unexpired captcha as consumed; returns `true` iff exactly 1 row updated.
    async fn consume_captcha(
        &self,
        challenge: &[u8; 16],
        scope_hash: &[u8; 32],
        answer_mac: &[u8; 32],
    ) -> AppResult<bool>;

    /// Atomically consumes an unexpired captcha challenge regardless of answer and returns its stored MAC.
    /// Prevents brute-forcing a single challenge with multiple wrong guesses.
    async fn take_captcha(
        &self,
        challenge: &[u8; 16],
        scope_hash: &[u8; 32],
    ) -> AppResult<Option<[u8; 32]>>;

    async fn purge_expired_captchas(&self, limit: u32) -> AppResult<u64>;
}

/// MySQL-backed fixed-window rate limiter & login failure lockout store.
#[async_trait]
pub trait RateLimitRepo: Send + Sync {
    async fn check_locked(&self, scope_hash: &[u8; 32]) -> AppResult<RateLimitDecision>;

    async fn record_hit(
        &self,
        scope_hash: &[u8; 32],
        window_secs: u64,
        max_hits: u32,
        lock_secs: u64,
    ) -> AppResult<RateLimitDecision>;

    async fn reset_scope(&self, scope_hash: &[u8; 32]) -> AppResult<()>;

    async fn purge_expired_rate_limits(&self, limit: u32) -> AppResult<u64>;
}

/// Core RuoYi RBAC, user/tenant, dictionary, config, notice, and audit repository.
#[async_trait]
pub trait SystemRepo: Send + Sync {
    // ---- Auth lookups ----
    async fn find_user_by_login(&self, login: &str) -> AppResult<Option<UserRecord>>;
    async fn find_user_by_id(&self, user_id: i64) -> AppResult<Option<UserRecord>>;
    async fn get_user_roles(&self, user_id: i64) -> AppResult<Vec<RoleRecord>>;
    async fn get_user_permissions(&self, user_id: i64, is_admin: bool) -> AppResult<Vec<String>>;
    async fn get_user_menus(&self, user_id: i64, is_admin: bool) -> AppResult<Vec<MenuRecord>>;
    async fn update_user_login_meta(&self, user_id: i64, ip: &str) -> AppResult<()>;

    /// Updates password hash, bumps `auth_version`, and revokes all active sessions in one transaction.
    async fn update_user_password(&self, user_id: i64, new_hash: &str, operator: &str) -> AppResult<()>;

    /// Admin-scoped password reset: locks target inside the transaction, verifies tenant & protected-admin rules,
    /// updates password hash, bumps `auth_version`, and revokes all active sessions.
    async fn reset_user_password(
        &self,
        auth: &AuthContext,
        target_user_id: i64,
        new_hash: &str,
    ) -> AppResult<()>;

    async fn update_user_profile_self(
        &self,
        user_id: i64,
        nick_name: &str,
        email: &str,
        phonenumber: &str,
        sex: &str,
    ) -> AppResult<()>;

    async fn update_user_avatar(&self, user_id: i64, avatar_url: &str) -> AppResult<()>;

    async fn register_user(
        &self,
        user_name: &str,
        email: &str,
        password_hash: &str,
    ) -> AppResult<i64>;

    // ---- Users (Admin) ----
    async fn list_users(
        &self,
        auth: &AuthContext,
        query: &UserQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<UserView>, u64)>;

    async fn create_user(&self, auth: &AuthContext, cmd: CreateUserCmd) -> AppResult<i64>;
    async fn update_user(&self, auth: &AuthContext, cmd: UpdateUserCmd) -> AppResult<()>;
    async fn delete_users(&self, auth: &AuthContext, user_ids: &[i64]) -> AppResult<u64>;

    /// Changes `sys_user.status`; if disabled (`"1"`), revokes active sessions in the same transaction.
    async fn change_user_status(
        &self,
        auth: &AuthContext,
        user_id: i64,
        status: &str,
    ) -> AppResult<()>;

    async fn set_user_roles(
        &self,
        auth: &AuthContext,
        user_id: i64,
        role_ids: &[i64],
    ) -> AppResult<()>;

    // ---- Roles ----
    async fn list_roles(
        &self,
        auth: &AuthContext,
        query: &RoleQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<RoleRecord>, u64)>;
    async fn get_role(&self, auth: &AuthContext, role_id: i64) -> AppResult<Option<RoleRecord>>;
    async fn get_role_menu_ids(&self, role_id: i64) -> AppResult<Vec<i64>>;
    async fn create_role(&self, auth: &AuthContext, cmd: UpsertRoleCmd) -> AppResult<i64>;
    async fn update_role(&self, auth: &AuthContext, cmd: UpsertRoleCmd) -> AppResult<()>;
    async fn delete_roles(&self, auth: &AuthContext, role_ids: &[i64]) -> AppResult<u64>;
    async fn change_role_status(
        &self,
        auth: &AuthContext,
        role_id: i64,
        status: &str,
    ) -> AppResult<()>;

    // ---- Menus ----
    async fn list_menus(&self, auth: &AuthContext, query: &MenuQuery) -> AppResult<Vec<MenuRecord>>;
    async fn get_menu(&self, auth: &AuthContext, menu_id: i64) -> AppResult<Option<MenuRecord>>;
    async fn create_menu(&self, auth: &AuthContext, cmd: UpsertMenuCmd) -> AppResult<i64>;
    async fn update_menu(&self, auth: &AuthContext, cmd: UpsertMenuCmd) -> AppResult<()>;
    async fn delete_menu(&self, auth: &AuthContext, menu_id: i64) -> AppResult<()>;

    // ---- Depts & Posts ----
    async fn list_depts(&self, auth: &AuthContext) -> AppResult<Vec<DeptRecord>>;
    async fn get_dept(&self, dept_id: i64) -> AppResult<Option<DeptRecord>>;
    async fn list_posts(&self, auth: &AuthContext, page: &PageQuery) -> AppResult<(Vec<PostRecord>, u64)>;

    // ---- Dicts ----
    async fn list_dict_types(
        &self,
        query: &DictTypeQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DictTypeRecord>, u64)>;
    async fn get_dict_type(&self, dict_id: i64) -> AppResult<Option<DictTypeRecord>>;
    async fn create_dict_type(&self, cmd: UpsertDictTypeCmd) -> AppResult<i64>;
    async fn update_dict_type(&self, cmd: UpsertDictTypeCmd) -> AppResult<()>;
    async fn delete_dict_types(&self, dict_ids: &[i64]) -> AppResult<u64>;

    async fn list_dict_data(
        &self,
        query: &DictDataQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DictDataRecord>, u64)>;
    async fn get_dict_data_by_type(&self, dict_type: &str) -> AppResult<Vec<DictDataRecord>>;
    async fn create_dict_data(&self, cmd: UpsertDictDataCmd) -> AppResult<i64>;
    async fn update_dict_data(&self, cmd: UpsertDictDataCmd) -> AppResult<()>;
    async fn delete_dict_data(&self, dict_codes: &[i64]) -> AppResult<u64>;

    // ---- Configs ----
    async fn list_configs(
        &self,
        query: &ConfigQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<SysConfigRecord>, u64)>;
    async fn get_config_by_id(&self, config_id: i64) -> AppResult<Option<SysConfigRecord>>;
    async fn get_config_value_by_key(&self, config_key: &str) -> AppResult<Option<String>>;
    async fn create_config(&self, cmd: UpsertConfigCmd) -> AppResult<i64>;
    async fn update_config(&self, cmd: UpsertConfigCmd) -> AppResult<()>;
    async fn delete_configs(&self, config_ids: &[i64]) -> AppResult<u64>;

    // ---- Notices & Logs ----
    async fn list_notices(
        &self,
        query: &NoticeQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<NoticeRecord>, u64)>;
    async fn list_user_notices(
        &self,
        user_id: i64,
        page: &PageQuery,
    ) -> AppResult<(Vec<NoticeRecord>, u64, u64)>;
    async fn get_popup_notice(&self, user_id: i64, register_only: bool) -> AppResult<Option<NoticeRecord>>;
    async fn mark_notice_read(&self, user_id: i64, notice_id: i64) -> AppResult<()>;

    async fn list_oper_logs(
        &self,
        query: &OperLogQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<OperLogRecord>, u64)>;
    async fn insert_oper_log(&self, log: OperLogRecord) -> AppResult<()>;
    async fn clean_oper_logs(&self) -> AppResult<()>;

    async fn list_login_infos(
        &self,
        query: &LoginInfoQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<LoginInfoRecord>, u64)>;
    async fn insert_login_info(&self, info: LoginInfoRecord) -> AppResult<()>;
    async fn clean_login_infos(&self) -> AppResult<()>;

    // ---- Tenants & User Profiles ----
    async fn get_or_init_user_profile(&self, user_id: i64) -> AppResult<UserProfileRecord>;
    async fn get_user_member(&self, user_id: i64, tenant_id: i64) -> AppResult<Option<UserMemberRecord>>;
    async fn get_member_group(&self, group_id: i64) -> AppResult<Option<MemberGroupRecord>>;
    async fn list_member_groups(&self, auth: &AuthContext, page: &PageQuery) -> AppResult<(Vec<MemberGroupRecord>, u64)>;
    async fn get_tenant_by_id(&self, tenant_id: i64) -> AppResult<Option<TenantRecord>>;
    async fn list_tenants(
        &self,
        auth: &AuthContext,
        query: &TenantQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<TenantRecord>, u64)>;
    async fn create_tenant(&self, auth: &AuthContext, cmd: UpsertTenantCmd) -> AppResult<i64>;
    async fn update_tenant(&self, auth: &AuthContext, cmd: UpsertTenantCmd) -> AppResult<()>;
    async fn delete_tenant(&self, auth: &AuthContext, tenant_id: i64) -> AppResult<()>;

    async fn list_user_profiles(
        &self,
        auth: &AuthContext,
        query: &UserProfileQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<UserProfileRecord>, u64)>;

    async fn dismiss_new_user_guide(&self, user_id: i64) -> AppResult<()>;
    async fn list_site_messages(
        &self,
        auth: &AuthContext,
        page: &PageQuery,
    ) -> AppResult<(Vec<SiteMessageRecord>, u64)>;
    async fn mark_site_message_read(&self, auth: &AuthContext, message_id: i64) -> AppResult<bool>;
}

/// Wave 1 strictly read-only DNS repository enforcing tenant & ownership isolation.
#[async_trait]
pub trait DnsReadRepo: Send + Sync {
    async fn list_available_domains(
        &self,
        auth: &AuthContext,
        query: &DomainQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DomainRecord>, u64)>;

    async fn list_active_plans(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Vec<DomainPlanRecord>>;

    async fn list_record_types(&self) -> AppResult<Vec<RecordTypeRecord>>;

    /// Always forces `user_id = auth.user_id AND tenant_id = auth.tenant_id AND del_flag = '0'`.
    async fn list_user_records(
        &self,
        auth: &AuthContext,
        query: &DnsRecordQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DnsRecordItem>, u64)>;

    /// Always enforces owner + tenant check; returns `Ok(None)` if not owned by caller.
    async fn get_user_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<DnsRecordItem>>;

    /// Enforces `auth.admin_scope()` (platform admin or exact `tenant_id`).
    async fn list_admin_domains(
        &self,
        auth: &AuthContext,
        query: &DomainQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DomainRecord>, u64)>;

    /// Enforces `auth.admin_scope()` (platform admin or exact `tenant_id`).
    async fn list_admin_records(
        &self,
        auth: &AuthContext,
        query: &DnsRecordQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DnsRecordItem>, u64)>;

    /// Enforces `auth.admin_scope()`; returns `Ok(None)` on cross-tenant access.
    async fn get_admin_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<DnsRecordItem>>;
}

/// Minimal public portal reader for Wave 1 login/register/maintenance bootstrap.
#[async_trait]
pub trait PortalReadRepo: Send + Sync {
    async fn get_public_portal(&self, host: Option<&str>) -> AppResult<PublicPortalPayload>;
}

// ===================== Wave 2: DNS Write, API Keys, Proxy & Worker =====================

/// Wave 2 DNS write, catalog management, pause-window, and atomic record lifecycle repository.
#[async_trait]
pub trait DnsWriteRepo: Send + Sync {
    // ---- Record types ----
    async fn list_record_types_admin(
        &self,
        query: &RecordTypeQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<RecordTypeRecord>, u64)>;
    async fn create_record_type(&self, auth: &AuthContext, cmd: UpsertRecordTypeCmd) -> AppResult<i64>;
    async fn update_record_type(&self, auth: &AuthContext, cmd: UpsertRecordTypeCmd) -> AppResult<()>;
    async fn delete_record_type(&self, auth: &AuthContext, id: i64) -> AppResult<u64>;

    // ---- Domains & Public catalog ----
    async fn get_domain_by_id(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Option<DomainRecord>>;
    async fn get_visible_domain_for_user(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Option<DomainRecord>>;
    async fn create_domain(&self, auth: &AuthContext, cmd: UpsertDomainCmd) -> AppResult<i64>;
    async fn update_domain(&self, auth: &AuthContext, cmd: UpsertDomainCmd) -> AppResult<()>;
    async fn batch_update_domains(&self, auth: &AuthContext, cmd: BatchUpdateDomainCmd) -> AppResult<u64>;
    async fn delete_domain(&self, auth: &AuthContext, domain_id: i64) -> AppResult<u64>;
    async fn upsert_aggregate_domains(
        &self,
        auth: &AuthContext,
        domains: &[crate::adapters::AggregateDnsDomain],
    ) -> AppResult<u64>;
    async fn list_public_domains(&self, query: &PublicDomainsQuery) -> AppResult<PublicDomainsPayload>;

    // ---- Plans ----
    async fn list_admin_plans(
        &self,
        auth: &AuthContext,
        query: &DomainPlanQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DomainPlanRecord>, u64)>;
    async fn get_plan_by_id(&self, auth: &AuthContext, plan_id: i64) -> AppResult<Option<DomainPlanRecord>>;
    async fn create_plan(&self, auth: &AuthContext, cmd: UpsertDomainPlanCmd) -> AppResult<i64>;
    async fn update_plan(&self, auth: &AuthContext, cmd: UpsertDomainPlanCmd) -> AppResult<()>;
    async fn delete_plan(&self, auth: &AuthContext, plan_id: i64) -> AppResult<u64>;

    // ---- Tags ----
    async fn list_domain_tags(
        &self,
        query: &DomainTagQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DomainTagRecord>, u64)>;
    async fn create_domain_tag(&self, auth: &AuthContext, cmd: UpsertDomainTagCmd) -> AppResult<i64>;
    async fn update_domain_tag(&self, auth: &AuthContext, cmd: UpsertDomainTagCmd) -> AppResult<()>;
    async fn delete_domain_tag(&self, auth: &AuthContext, id: i64) -> AppResult<u64>;

    // ---- Discount templates ----
    async fn list_discount_templates(
        &self,
        auth: &AuthContext,
        query: &DiscountTemplateQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DiscountTemplateRecord>, u64)>;
    async fn create_discount_template(
        &self,
        auth: &AuthContext,
        cmd: UpsertDiscountTemplateCmd,
    ) -> AppResult<i64>;
    async fn update_discount_template(
        &self,
        auth: &AuthContext,
        cmd: UpsertDiscountTemplateCmd,
    ) -> AppResult<()>;
    async fn delete_discount_template(&self, auth: &AuthContext, id: i64) -> AppResult<u64>;

    // ---- DNS Record atomic lifecycle (record + pause_window + point_ledger + sync_task + op_log) ----
    async fn count_user_active_records(&self, user_id: i64, tenant_id: i64) -> AppResult<u64>;
    async fn create_dns_record(&self, auth: &AuthContext, cmd: CreateDnsRecordCmd) -> AppResult<DnsRecordItem>;
    async fn update_dns_record(&self, auth: &AuthContext, cmd: UpdateDnsRecordCmd) -> AppResult<DnsRecordItem>;
    async fn renew_dns_record(&self, auth: &AuthContext, cmd: RenewDnsRecordCmd) -> AppResult<DnsRecordItem>;
    async fn pause_dns_record(&self, auth: &AuthContext, cmd: PauseDnsRecordCmd) -> AppResult<u64>;
    async fn resume_dns_record(&self, auth: &AuthContext, cmd: ResumeDnsRecordCmd) -> AppResult<u64>;
    async fn delete_dns_record(
        &self,
        auth: &AuthContext,
        record_id: i64,
        is_admin: bool,
        operator: &str,
    ) -> AppResult<u64>;
    async fn soft_delete_dns_record(
        &self,
        auth: &AuthContext,
        record_id: i64,
        operator: &str,
    ) -> AppResult<u64>;
    async fn enqueue_manual_sync(
        &self,
        auth: &AuthContext,
        record_id: i64,
        deleted_cleanup: bool,
        operator: &str,
    ) -> AppResult<u64>;
    async fn get_latest_pause_reason(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<String>>;
}

/// Independent DNS API Key repository (`rustdns_api_key`, decoupled from Pages).
#[async_trait]
pub trait ApiKeyRepo: Send + Sync {
    async fn list_user_api_keys(&self, auth: &AuthContext) -> AppResult<Vec<ApiKeyRecord>>;
    async fn create_api_key(&self, cmd: CreateApiKeyCmd) -> AppResult<ApiKeyRecord>;
    async fn update_api_key(&self, cmd: UpdateApiKeyCmd) -> AppResult<ApiKeyRecord>;
    async fn revoke_api_key(&self, auth: &AuthContext, key_id: i64) -> AppResult<bool>;
    async fn revoke_all_user_api_keys(&self, auth: &AuthContext) -> AppResult<u64>;

    /// Resolves an active, non-expired, non-revoked key whose owning user AND tenant are both active,
    /// and touches `last_used_at`.
    async fn resolve_active_api_key(&self, key_hash: &[u8; 32]) -> AppResult<Option<ApiKeyAuthContext>>;

    /// Records sanitized open/legacy API call metadata (never plaintext tokens).
    async fn insert_api_access_log(&self, entry: ApiAccessLogEntry) -> AppResult<()>;
}

/// Baota reverse proxy node, site, and operation log repository.
#[async_trait]
pub trait ProxyRepo: Send + Sync {
    async fn list_proxy_nodes(
        &self,
        auth: &AuthContext,
        query: &ProxyNodeQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<ProxyNodeRecord>, u64)>;
    async fn get_proxy_node(&self, auth: &AuthContext, id: i64) -> AppResult<Option<ProxyNodeRecord>>;
    async fn create_proxy_node(&self, auth: &AuthContext, cmd: UpsertProxyNodeCmd) -> AppResult<i64>;
    async fn update_proxy_node(&self, auth: &AuthContext, cmd: UpsertProxyNodeCmd) -> AppResult<()>;
    async fn delete_proxy_node(&self, auth: &AuthContext, id: i64) -> AppResult<u64>;
    async fn update_proxy_node_health(
        &self,
        node_id: i64,
        health_status: &str,
        last_bt_status: &str,
        message: &str,
        operator: &str,
    ) -> AppResult<()>;

    async fn list_proxy_sites(
        &self,
        auth: &AuthContext,
        query: &ProxySiteQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<ProxySiteRecord>, u64)>;
    async fn get_proxy_site(&self, auth: &AuthContext, id: i64) -> AppResult<Option<ProxySiteRecord>>;
    async fn get_proxy_site_by_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<ProxySiteRecord>>;
    async fn create_proxy_site(&self, auth: &AuthContext, cmd: CreateProxySiteCmd) -> AppResult<i64>;
    async fn update_proxy_site_state(&self, cmd: UpdateProxySiteStateCmd) -> AppResult<()>;
    async fn delete_proxy_site(&self, auth: &AuthContext, id: i64) -> AppResult<u64>;
    async fn refresh_node_used_capacity(&self, node_id: i64) -> AppResult<()>;

    async fn insert_proxy_operation_log(&self, cmd: InsertProxyLogCmd) -> AppResult<i64>;
    async fn list_proxy_operation_logs(
        &self,
        auth: &AuthContext,
        query: &ProxyLogQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<ProxyOperationLogRecord>, u64)>;
}

/// MySQL 5.7.43+ compatible lease scheduler & DNS sync queue worker repository (zero `SKIP LOCKED`).
#[async_trait]
pub trait SyncWorkerRepo: Send + Sync {
    // ---- Job leases (`rustdns_job_lease`) ----
    async fn try_acquire_job_lease(
        &self,
        job_key: &str,
        owner: [u8; 16],
        lease_secs: u64,
    ) -> AppResult<Option<ClaimedJobLease>>;
    async fn renew_job_lease(
        &self,
        job_key: &str,
        owner: [u8; 16],
        fencing_token: u64,
        lease_secs: u64,
    ) -> AppResult<bool>;
    async fn release_job_lease(&self, job_key: &str, owner: [u8; 16], fencing_token: u64) -> AppResult<()>;

    // ---- Two-step optimistic sync queue claim & fencing ----
    async fn claim_due_sync_tasks(
        &self,
        owner: [u8; 16],
        limit: u32,
        lease_secs: u64,
    ) -> AppResult<Vec<ClaimedSyncTask>>;
    async fn renew_sync_task_lease(
        &self,
        task_id: i64,
        owner: [u8; 16],
        fencing_token: u64,
        lease_secs: u64,
    ) -> AppResult<bool>;
    async fn complete_sync_task(&self, cmd: CompleteSyncTaskCmd) -> AppResult<bool>;
    async fn reap_expired_running_tasks(&self, limit: u32) -> AppResult<u64>;

    // ---- Context loading, destructive reservation & fenced result persistence ----
    async fn load_sync_execution_context(&self, task_id: i64) -> AppResult<Option<SyncExecutionContext>>;
    async fn reserve_destructive_sync(
        &self,
        task_id: i64,
        owner: [u8; 16],
        fencing_token: u64,
        record_id: i64,
        pause_window_id: Option<i64>,
        expected_dns_id: Option<&str>,
        allow_archived: bool,
    ) -> AppResult<DestructiveReserveResult>;
    async fn apply_sync_record_update(&self, cmd: ApplySyncRecordUpdate) -> AppResult<bool>;

    // ---- Periodic cleanup enqueuers (72h continuous pause & expiry) ----
    async fn enqueue_due_paused_cleanups(&self, scan_limit: u32, max_enqueue: u32) -> AppResult<u64>;
    async fn enqueue_due_expired_records(
        &self,
        batch_limit: u32,
        aggregate_enabled: bool,
        aggregate_ready: bool,
    ) -> AppResult<u64>;

    // ---- Live system config lookup for adapters & worker pause switches ----
    async fn get_system_config_map(
        &self,
        tenant_id: i64,
        keys: &[&str],
    ) -> AppResult<HashMap<String, String>>;
}
