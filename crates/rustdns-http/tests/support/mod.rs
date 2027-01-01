use super::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rustdns_core::{models::*, repos::*, dns_models::*};
use std::collections::HashMap;
use std::sync::{Mutex, atomic::{AtomicBool,AtomicI64,Ordering::Relaxed}};

type Challenge = ([u8;32], [u8;32], DateTime<Utc>);

#[derive(Default)]
pub(super) struct Memory {
    pub keys: Mutex<Vec<ApiKeyRecord>>,
    pub access: Mutex<Vec<ApiAccessLogEntry>>,
    pub creates: Mutex<Vec<CreateDnsRecordCmd>>,
    pub platform: AtomicBool,
    pub panel_error: AtomicBool,
    pub panel_enabled: AtomicBool,
    pub node_health: Mutex<Option<(String, String)>>,
    pub site: Mutex<Option<ProxySiteRecord>>,
    pub refreshes: AtomicI64,
    pub proxy_logs: Mutex<Vec<InsertProxyLogCmd>>,
    pub ready: AtomicBool,
    pub captcha: AtomicBool,
    pub disabled: AtomicBool,
    pub version: AtomicI64,
    pub failures: Mutex<HashMap<[u8;32], (u32, u32, DateTime<Utc>)>>,
    pub tenant_disabled: AtomicBool,
    pub tenant_expired: AtomicBool,
    pub target_disabled: AtomicBool,
    pub target_password: Mutex<Option<String>>,
    pub target_version: AtomicI64,
    pub sessions: Mutex<HashMap<[u8;32], SessionRecord>>,
    pub permissions: Mutex<Vec<String>>,
    pub logs: Mutex<Vec<LoginInfoRecord>>,
    pub operations: Mutex<Vec<OperLogRecord>>,
    codes: Mutex<HashMap<[u8;16], Challenge>>,
}

impl Memory {
    fn user(&self, user_id: i64) -> UserRecord {
        static HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let (disabled, version, password) = if user_id == 3 {
            (&self.target_disabled, &self.target_version, self.target_password.lock().unwrap().clone())
        } else {
            (&self.disabled, &self.version, None)
        };
        UserRecord {
            user_id, dept_id: None, user_name: if user_id == 2 { "alice".into() } else { format!("user{user_id}") },
            nick_name: "Alice".into(), user_type: "01".into(), email: String::new(), phonenumber: String::new(),
            sex: "0".into(), avatar: String::new(),
            password_hash: password.unwrap_or_else(|| HASH.get_or_init(|| AuthService::hash_password("test-password").unwrap()).clone()),
            status: if disabled.load(Relaxed) { "1" } else { "0" }.into(), del_flag: "0".into(),
            login_ip: String::new(), login_date: None, pwd_update_date: None, auth_version: version.load(Relaxed),
            create_by: String::new(), create_time: None, update_by: String::new(), update_time: None, remark: None,
        }
    }
}

fn menu(id: i64, parent: i64, path: &str, ty: &str, component: &str) -> MenuRecord {
    MenuRecord {
        menu_id: id, menu_name: path.into(), parent_id: parent, order_num: 0, path: path.into(),
        component: Some(component.into()), query: None, route_name: String::new(), is_frame: "1".into(),
        is_cache: "0".into(), menu_type: ty.into(), visible: "0".into(), status: "0".into(), perms: None,
        icon: String::new(), create_time: None, remark: None,
    }
}

fn record(id: i64) -> DnsRecordItem {
    DnsRecordItem {
        record_version: 1, pending_delete_task_id: (id == 7).then_some(99),
        id, record_no: format!("row-{id}"), user_id: if id == 2 { 3 } else { 2 }, domain_id: 1,
        plan_id: None, aggregate_record_id: None, host_record: "www".into(), fqdn: "www.example.org".into(),
        main_domain: "example.org".into(), provider_type: None, record_type: "A".into(), record_line: "default".into(),
        record_value: "192.0.2.1".into(), ttl: 300,
        expire_time: matches!(id, 5 | 6).then(Utc::now), status: i32::from(id == 6), sync_status: "SYNCED".into(),
        sync_error: None, tag: None, pause_reason: None, ssl_enabled: false, force_https: false, ssl_status: None,
        tenant_id: if id == 3 { 8 } else { 7 }, del_flag: if id == 4 { "2" } else { "0" }.into(),
        user_name: None, domain_name: None, plan_name: None, create_time: None, update_time: None,
    }
}

#[async_trait]
#[allow(unused_variables)]
impl BootstrapRepo for Memory {
    async fn run_migrations(&self) -> AppResult<u64> {
        panic!("unexpected BootstrapRepo::run_migrations")
    }
    async fn run_first_boot(&self, admin_username: &str, admin_email: &str, password_hash: &str) -> AppResult<FirstBootResult> {
        panic!("unexpected BootstrapRepo::run_first_boot")
    }
    async fn check_ready(&self) -> AppResult<ReadyStatus> {
        Ok(ReadyStatus { db_ok: self.ready.load(Relaxed), migration_version: 1, installed: true, data_dir_ok: true })
    }
}

#[async_trait]
#[allow(unused_variables)]
impl SessionRepo for Memory {
    async fn create_session(&self, session: NewSession) -> AppResult<()> {
        let s = session;
        assert_ne!(s.session_public_id, hex::encode(s.sid_hash));
        assert_eq!(s.session_public_id.len(), 32);
        let mut sessions = self.sessions.lock().unwrap();
        match (s.impersonator_user_id, s.impersonator_sid_hash, s.impersonator_auth_version) {
            (None, None, None) => {}
            (Some(id), Some(hash), Some(version)) if sessions.get(&hash).is_some_and(|admin|
                admin.user_id == id && admin.tenant_id == s.tenant_id && admin.auth_version == version
                && admin.revoked_at.is_none() && admin.expires_at > Utc::now()
                && self.user(id).auth_version == version) => {}
            _ => return Err(AppError::Forbidden("代登授权失效".into())),
        }
        sessions.insert(s.sid_hash, SessionRecord {
            sid_hash: s.sid_hash, session_public_id: s.session_public_id, user_id: s.user_id,
            tenant_id: s.tenant_id, impersonator_user_id: s.impersonator_user_id, auth_version: s.auth_version,
            issued_at: Utc::now(), last_seen: Utc::now(), expires_at: s.expires_at, revoked_at: None,
            ip_addr: s.ip_addr, ua_summary: s.ua_summary,
        });
        Ok(())
    }
    async fn get_active_session(&self, sid_hash: &[u8; 32]) -> AppResult<Option<SessionRecord>> {
        Ok(self.sessions.lock().unwrap().get(sid_hash).cloned())
    }
    async fn touch_session(&self, sid_hash: &[u8; 32], new_expires_at: DateTime<Utc>) -> AppResult<bool> {
        let mut sessions = self.sessions.lock().unwrap();
        let Some(row) = sessions.get_mut(sid_hash) else { return Ok(false) };
        row.expires_at = new_expires_at;
        Ok(true)
    }
    async fn revoke_session(&self, sid_hash: &[u8; 32]) -> AppResult<bool> {
        let mut sessions = self.sessions.lock().unwrap();
        let Some(row) = sessions.get_mut(sid_hash) else { return Ok(false) };
        row.revoked_at = Some(Utc::now());
        Ok(true)
    }
    async fn revoke_by_public_id(&self, public_id: &str, scope: TenantScope) -> AppResult<bool> {
        panic!("unexpected SessionRepo::revoke_by_public_id")
    }
    async fn revoke_user_sessions(&self, user_id: i64) -> AppResult<u64> {
        panic!("unexpected SessionRepo::revoke_user_sessions")
    }
    async fn list_online_sessions(&self, query: &OnlineSessionQuery, page: &PageQuery, scope: TenantScope) -> AppResult<(Vec<OnlineSessionView>, u64)> {
        panic!("unexpected SessionRepo::list_online_sessions")
    }
    async fn purge_expired_sessions(&self, limit: u32) -> AppResult<u64> {
        panic!("unexpected SessionRepo::purge_expired_sessions")
    }
}

#[async_trait]
#[allow(unused_variables)]
impl CaptchaRepo for Memory {
    async fn store_captcha(&self, challenge: [u8; 16], scope_hash: [u8; 32], answer_mac: [u8; 32], expires_at: DateTime<Utc>) -> AppResult<()> {
        assert!((110..=120).contains(&(expires_at - Utc::now()).num_seconds()));
        self.codes.lock().unwrap().insert(challenge, (scope_hash, answer_mac, expires_at));
        Ok(())
    }
    async fn consume_captcha(&self, challenge: &[u8; 16], scope_hash: &[u8; 32], answer_mac: &[u8; 32]) -> AppResult<bool> {
        let mut codes = self.codes.lock().unwrap();
        let valid = codes.get(challenge).is_some_and(|(scope,mac,expires)|
            scope == scope_hash && mac == answer_mac && *expires > Utc::now());
        if valid { codes.remove(challenge); }
        Ok(valid)
    }
    async fn take_captcha(&self, challenge: &[u8;16], scope_hash: &[u8;32]) -> AppResult<Option<[u8;32]>> {
        let mut codes = self.codes.lock().unwrap();
        if codes.get(challenge).is_some_and(|(scope, _, expires)| scope == scope_hash && *expires > Utc::now()) {
            return Ok(codes.remove(challenge).map(|(_, mac, _)| mac));
        }
        Ok(None)
    }
    async fn purge_expired_captchas(&self, limit: u32) -> AppResult<u64> {
        panic!("unexpected CaptchaRepo::purge_expired_captchas")
    }
}

#[async_trait]
#[allow(unused_variables)]
impl RateLimitRepo for Memory {
    async fn check_locked(&self, scope_hash: &[u8; 32]) -> AppResult<RateLimitDecision> {
        let failures = self.failures.lock().unwrap();
        Ok(match failures.get(scope_hash) {
            Some((hits, max, until)) if *until > Utc::now() && hits >= max =>
                RateLimitDecision::Locked { retry_after_secs: 60 },
            _ => RateLimitDecision::Allowed { remaining: 1 },
        })
    }
    async fn record_hit(&self, scope_hash: &[u8; 32], window_secs: u64, max_hits: u32, lock_secs: u64) -> AppResult<RateLimitDecision> {
        {
            let mut failures = self.failures.lock().unwrap();
            let now = Utc::now();
            let fresh = (0, max_hits, now + chrono::Duration::seconds(window_secs as i64));
            let row = failures.entry(*scope_hash).or_insert(fresh);
            if row.2 <= now { *row = fresh; }
            row.0 += 1;
            if row.0 == max_hits { row.2 = now + chrono::Duration::seconds(lock_secs as i64); }
        }
        self.check_locked(scope_hash).await
    }
    async fn reset_scope(&self, scope_hash: &[u8; 32]) -> AppResult<()> {
        self.failures.lock().unwrap().remove(scope_hash);
        Ok(())
    }
    async fn purge_expired_rate_limits(&self, limit: u32) -> AppResult<u64> {
        let mut failures = self.failures.lock().unwrap();
        let mut removed = 0;
        failures.retain(|_, row| {
            if row.2 > Utc::now() || removed >= limit { return true; }
            removed += 1;
            false
        });
        Ok(removed.into())
    }
}

#[async_trait]
#[allow(unused_variables)]
impl SystemRepo for Memory {
    async fn find_user_by_login(&self, login: &str) -> AppResult<Option<UserRecord>> {
        Ok((login == "alice").then(|| self.user(2)))
    }
    async fn find_user_by_id(&self, user_id: i64) -> AppResult<Option<UserRecord>> {
        Ok((2..=4).contains(&user_id).then(|| self.user(user_id)))
    }
    async fn get_user_roles(&self, user_id: i64) -> AppResult<Vec<RoleRecord>> {
        Ok(vec![RoleRecord {
            role_id: 2, role_key: if self.platform.load(Relaxed) { "admin" } else { "member" }.into(), role_name: "Member".into(), role_sort: 1,
            data_scope: "5".into(), menu_check_strictly: true, dept_check_strictly: true,
            status: "0".into(), del_flag: "0".into(), remark: None, create_time: None,
        }])
    }
    async fn get_user_permissions(&self, user_id: i64, is_admin: bool) -> AppResult<Vec<String>> {
        Ok(self.permissions.lock().unwrap().clone())
    }
    async fn get_user_menus(&self, user_id: i64, is_admin: bool) -> AppResult<Vec<MenuRecord>> {
        Ok(vec![menu(1,0,"dnsr1","M",""), menu(2,1,"records","C","dnsr1/records/index"),
            menu(3,1,"risk","C","dnsr1/risk/index"), menu(4,1,"pages","C","pages/index")])
    }
    async fn update_user_login_meta(&self, user_id: i64, ip: &str) -> AppResult<()> {
        Ok(())
    }
    async fn update_user_password(&self, user_id: i64, new_hash: &str, operator: &str) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_user_password")
    }
    async fn reset_user_password(&self, auth: &AuthContext, target_user_id: i64, new_hash: &str) -> AppResult<()> {
        if target_user_id != 3 || !auth.can_access_tenant(7) || auth.user_id == target_user_id {
            return Err(AppError::Forbidden("目标不可用".into()));
        }
        let mut sessions = self.sessions.lock().unwrap();
        *self.target_password.lock().unwrap() = Some(new_hash.into());
        self.target_version.fetch_add(1, Relaxed);
        for row in sessions.values_mut().filter(|s| s.user_id == target_user_id) {
            row.revoked_at = Some(Utc::now());
        }
        Ok(())
    }
    async fn update_user_profile_self(&self, user_id: i64, nick_name: &str, email: &str, phonenumber: &str, sex: &str) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_user_profile_self")
    }
    async fn update_user_avatar(&self, user_id: i64, avatar_url: &str) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_user_avatar")
    }
    async fn register_user(&self, user_name: &str, email: &str, password_hash: &str) -> AppResult<i64> {
        panic!("unexpected SystemRepo::register_user")
    }
    async fn list_users(&self, auth: &AuthContext, query: &UserQuery, page: &PageQuery) -> AppResult<(Vec<UserView>, u64)> {
        panic!("unexpected SystemRepo::list_users")
    }
    async fn create_user(&self, auth: &AuthContext, cmd: CreateUserCmd) -> AppResult<i64> {
        panic!("unexpected SystemRepo::create_user")
    }
    async fn update_user(&self, auth: &AuthContext, cmd: UpdateUserCmd) -> AppResult<()> {
        assert_eq!(cmd.user_id, 3);
        if let Some(status) = cmd.status { self.target_disabled.store(status == "1", Relaxed); }
        Ok(())
    }
    async fn delete_users(&self, auth: &AuthContext, user_ids: &[i64]) -> AppResult<u64> {
        panic!("unexpected SystemRepo::delete_users")
    }
    async fn change_user_status(&self, auth: &AuthContext, user_id: i64, status: &str) -> AppResult<()> {
        panic!("unexpected SystemRepo::change_user_status")
    }
    async fn set_user_roles(&self, auth: &AuthContext, user_id: i64, role_ids: &[i64]) -> AppResult<()> {
        panic!("unexpected SystemRepo::set_user_roles")
    }
    async fn list_roles(&self, auth: &AuthContext, query: &RoleQuery, page: &PageQuery) -> AppResult<(Vec<RoleRecord>, u64)> {
        panic!("unexpected SystemRepo::list_roles")
    }
    async fn get_role(&self, auth: &AuthContext, role_id: i64) -> AppResult<Option<RoleRecord>> {
        panic!("unexpected SystemRepo::get_role")
    }
    async fn get_role_menu_ids(&self, role_id: i64) -> AppResult<Vec<i64>> {
        panic!("unexpected SystemRepo::get_role_menu_ids")
    }
    async fn create_role(&self, auth: &AuthContext, cmd: UpsertRoleCmd) -> AppResult<i64> {
        panic!("unexpected SystemRepo::create_role")
    }
    async fn update_role(&self, auth: &AuthContext, cmd: UpsertRoleCmd) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_role")
    }
    async fn delete_roles(&self, auth: &AuthContext, role_ids: &[i64]) -> AppResult<u64> {
        panic!("unexpected SystemRepo::delete_roles")
    }
    async fn change_role_status(&self, auth: &AuthContext, role_id: i64, status: &str) -> AppResult<()> {
        panic!("unexpected SystemRepo::change_role_status")
    }
    async fn list_menus(&self, auth: &AuthContext, query: &MenuQuery) -> AppResult<Vec<MenuRecord>> {
        panic!("unexpected SystemRepo::list_menus")
    }
    async fn get_menu(&self, auth: &AuthContext, menu_id: i64) -> AppResult<Option<MenuRecord>> {
        panic!("unexpected SystemRepo::get_menu")
    }
    async fn create_menu(&self, auth: &AuthContext, cmd: UpsertMenuCmd) -> AppResult<i64> {
        panic!("unexpected SystemRepo::create_menu")
    }
    async fn update_menu(&self, auth: &AuthContext, cmd: UpsertMenuCmd) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_menu")
    }
    async fn delete_menu(&self, auth: &AuthContext, menu_id: i64) -> AppResult<()> {
        panic!("unexpected SystemRepo::delete_menu")
    }
    async fn list_depts(&self, auth: &AuthContext) -> AppResult<Vec<DeptRecord>> {
        panic!("unexpected SystemRepo::list_depts")
    }
    async fn get_dept(&self, dept_id: i64) -> AppResult<Option<DeptRecord>> {
        panic!("unexpected SystemRepo::get_dept")
    }
    async fn list_posts(&self, auth: &AuthContext, page: &PageQuery) -> AppResult<(Vec<PostRecord>, u64)> {
        panic!("unexpected SystemRepo::list_posts")
    }
    async fn list_dict_types(&self, query: &DictTypeQuery, page: &PageQuery) -> AppResult<(Vec<DictTypeRecord>, u64)> {
        panic!("unexpected SystemRepo::list_dict_types")
    }
    async fn get_dict_type(&self, dict_id: i64) -> AppResult<Option<DictTypeRecord>> {
        panic!("unexpected SystemRepo::get_dict_type")
    }
    async fn create_dict_type(&self, cmd: UpsertDictTypeCmd) -> AppResult<i64> {
        panic!("unexpected SystemRepo::create_dict_type")
    }
    async fn update_dict_type(&self, cmd: UpsertDictTypeCmd) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_dict_type")
    }
    async fn delete_dict_types(&self, dict_ids: &[i64]) -> AppResult<u64> {
        panic!("unexpected SystemRepo::delete_dict_types")
    }
    async fn list_dict_data(&self, query: &DictDataQuery, page: &PageQuery) -> AppResult<(Vec<DictDataRecord>, u64)> {
        panic!("unexpected SystemRepo::list_dict_data")
    }
    async fn get_dict_data_by_type(&self, dict_type: &str) -> AppResult<Vec<DictDataRecord>> {
        panic!("unexpected SystemRepo::get_dict_data_by_type")
    }
    async fn create_dict_data(&self, cmd: UpsertDictDataCmd) -> AppResult<i64> {
        panic!("unexpected SystemRepo::create_dict_data")
    }
    async fn update_dict_data(&self, cmd: UpsertDictDataCmd) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_dict_data")
    }
    async fn delete_dict_data(&self, dict_codes: &[i64]) -> AppResult<u64> {
        panic!("unexpected SystemRepo::delete_dict_data")
    }
    async fn list_configs(&self, query: &ConfigQuery, page: &PageQuery) -> AppResult<(Vec<SysConfigRecord>, u64)> {
        panic!("unexpected SystemRepo::list_configs")
    }
    async fn get_config_by_id(&self, config_id: i64) -> AppResult<Option<SysConfigRecord>> {
        panic!("unexpected SystemRepo::get_config_by_id")
    }
    async fn get_config_value_by_key(&self, config_key: &str) -> AppResult<Option<String>> {
        Ok(match config_key {
            "sys.account.captchaEnabled" => Some(self.captcha.load(Relaxed).to_string()),
            "sys.account.registerUser" => Some("true".into()),
            "sys.login.blackIPList" => Some("10.2.*.*".into()),
            _ => None,
        })
    }
    async fn create_config(&self, cmd: UpsertConfigCmd) -> AppResult<i64> {
        panic!("unexpected SystemRepo::create_config")
    }
    async fn update_config(&self, cmd: UpsertConfigCmd) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_config")
    }
    async fn delete_configs(&self, config_ids: &[i64]) -> AppResult<u64> {
        panic!("unexpected SystemRepo::delete_configs")
    }
    async fn list_notices(&self, query: &NoticeQuery, page: &PageQuery) -> AppResult<(Vec<NoticeRecord>, u64)> {
        panic!("unexpected SystemRepo::list_notices")
    }
    async fn list_user_notices(&self, user_id: i64, page: &PageQuery) -> AppResult<(Vec<NoticeRecord>, u64, u64)> {
        panic!("unexpected SystemRepo::list_user_notices")
    }
    async fn get_popup_notice(&self, user_id: i64, register_only: bool) -> AppResult<Option<NoticeRecord>> {
        panic!("unexpected SystemRepo::get_popup_notice")
    }
    async fn mark_notice_read(&self, user_id: i64, notice_id: i64) -> AppResult<()> {
        panic!("unexpected SystemRepo::mark_notice_read")
    }
    async fn list_oper_logs(&self, query: &OperLogQuery, page: &PageQuery) -> AppResult<(Vec<OperLogRecord>, u64)> {
        panic!("unexpected SystemRepo::list_oper_logs")
    }
    async fn insert_oper_log(&self, log: OperLogRecord) -> AppResult<()> {
        self.operations.lock().unwrap().push(log);
        Ok(())
    }
    async fn clean_oper_logs(&self) -> AppResult<()> {
        panic!("unexpected SystemRepo::clean_oper_logs")
    }
    async fn list_login_infos(&self, query: &LoginInfoQuery, page: &PageQuery) -> AppResult<(Vec<LoginInfoRecord>, u64)> {
        panic!("unexpected SystemRepo::list_login_infos")
    }
    async fn insert_login_info(&self, info: LoginInfoRecord) -> AppResult<()> {
        self.logs.lock().unwrap().push(info);
        Ok(())
    }
    async fn clean_login_infos(&self) -> AppResult<()> {
        panic!("unexpected SystemRepo::clean_login_infos")
    }
    async fn get_or_init_user_profile(&self, user_id: i64) -> AppResult<UserProfileRecord> {
        Ok(UserProfileRecord {
            user_id, tenant_id: if self.platform.load(Relaxed) { 0 } else if user_id == 4 { 8 } else { 7 }, parent_user_id: None,
            user_category: "member".into(), realname_status: 0, real_name_masked: None, idcard_masked: None,
            phone_auth_status: 0, new_user_guide_dismissed: false, exchange_spotlight_dismissed: false,
            register_source: None, status: "0".into(), user_name: None, nick_name: None, email: None,
            point_balance: Default::default(), member_group_id: None, member_group_name: None, tenant_name: None,
        })
    }
    async fn get_user_member(&self, user_id: i64, tenant_id: i64) -> AppResult<Option<UserMemberRecord>> {
        Ok(Some(UserMemberRecord { id: 1, user_id, group_id: 1, tenant_id, start_time: None,
            expire_time: None, status: "0".into(), group_name: None }))
    }
    async fn get_member_group(&self, group_id: i64) -> AppResult<Option<MemberGroupRecord>> {
        Ok(Some(MemberGroupRecord { id: group_id, tenant_id: 7, group_code: "vip".into(), group_name: "VIP".into(),
            lowest_points: 0.into(), sold_points: 0.into(), discount_rate: rust_decimal::Decimal::new(5, 1),
            max_records: 1, require_real_name: false, allow_hidden_domain: false, default_flag: false,
            status: "0".into(), sort_order: 0 }))
    }
    async fn list_member_groups(&self, auth: &AuthContext, page: &PageQuery) -> AppResult<(Vec<MemberGroupRecord>, u64)> {
        panic!("unexpected SystemRepo::list_member_groups")
    }
    async fn get_tenant_by_id(&self, tenant_id: i64) -> AppResult<Option<TenantRecord>> {
        Ok(matches!(tenant_id, 7 | 8).then(|| TenantRecord {
            id: tenant_id, owner_user_id: 2, tenant_code: tenant_id.to_string(), tenant_name: "Test".into(),
            tenant_type: "test".into(), contact_name: None, contact_phone: None, bind_domain: None,
            expire_time: self.tenant_expired.load(Relaxed).then(Utc::now), commission_rate: Default::default(),
            status: if self.tenant_disabled.load(Relaxed) { "1" } else { "0" }.into(),
            can_edit_site_info: false, can_bind_own_domain: false, can_manage_own_domains: false,
            can_config_payment: false, can_config_smtp: false, can_view_own_users: false,
            can_manage_own_users: false, can_view_orders: false, can_view_records: false,
            del_flag: "0".into(), create_time: None,
        }))
    }
    async fn list_tenants(&self, auth: &AuthContext, query: &TenantQuery, page: &PageQuery) -> AppResult<(Vec<TenantRecord>, u64)> {
        panic!("unexpected SystemRepo::list_tenants")
    }
    async fn create_tenant(&self, auth: &AuthContext, cmd: UpsertTenantCmd) -> AppResult<i64> {
        panic!("unexpected SystemRepo::create_tenant")
    }
    async fn update_tenant(&self, auth: &AuthContext, cmd: UpsertTenantCmd) -> AppResult<()> {
        panic!("unexpected SystemRepo::update_tenant")
    }
    async fn delete_tenant(&self, auth: &AuthContext, tenant_id: i64) -> AppResult<()> {
        panic!("unexpected SystemRepo::delete_tenant")
    }
    async fn list_user_profiles(&self, auth: &AuthContext, query: &UserProfileQuery, page: &PageQuery) -> AppResult<(Vec<UserProfileRecord>, u64)> {
        panic!("unexpected SystemRepo::list_user_profiles")
    }
    async fn dismiss_new_user_guide(&self, user_id: i64) -> AppResult<()> {
        panic!("unexpected SystemRepo::dismiss_new_user_guide")
    }
    async fn list_site_messages(&self, auth: &AuthContext, page: &PageQuery) -> AppResult<(Vec<SiteMessageRecord>, u64)> {
        panic!("unexpected SystemRepo::list_site_messages")
    }
    async fn mark_site_message_read(&self, auth: &AuthContext, message_id: i64) -> AppResult<bool> {
        panic!("unexpected SystemRepo::mark_site_message_read")
    }
}

#[async_trait]
#[allow(unused_variables)]
impl DnsReadRepo for Memory {
    async fn list_available_domains(&self, auth: &AuthContext, query: &DomainQuery, page: &PageQuery) -> AppResult<(Vec<DomainRecord>, u64)> {
        Ok((vec![self.get_visible_domain_for_user(auth, 1).await?.unwrap()], 1))
    }
    async fn list_active_plans(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Vec<DomainPlanRecord>> {
        Ok(vec![DomainPlanRecord { id: 5, domain_id, plan_name: "Monthly".into(), days: 30,
            lowest_points: 6.into(), sold_points: 10.into(), renewal_points: 8.into(), merchant_points: 0.into(),
            status: "0".into(), sort_order: 0, tenant_id: 7, domain_name: None }])
    }
    async fn list_record_types(&self) -> AppResult<Vec<RecordTypeRecord>> {
        Ok(vec![RecordTypeRecord { id: 1, type_code: "A".into(), type_name: "IPv4".into(),
            status: "0".into(), sort_order: 0 }])
    }
    async fn list_user_records(&self, auth: &AuthContext, query: &DnsRecordQuery, page: &PageQuery) -> AppResult<(Vec<DnsRecordItem>, u64)> {
        assert_eq!(query.user_id, Some(auth.user_id));
        assert!(!query.deleted_only);
        Ok((vec![record(1)], 1))
    }
    async fn get_user_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<DnsRecordItem>> {
        // Intentionally return even foreign rows to exercise the HTTP ownership guard.
        Ok(Some(record(record_id)))
    }
    async fn list_admin_domains(&self, auth: &AuthContext, query: &DomainQuery, page: &PageQuery) -> AppResult<(Vec<DomainRecord>, u64)> {
        panic!("unexpected DnsReadRepo::list_admin_domains")
    }
    async fn list_admin_records(&self, auth: &AuthContext, query: &DnsRecordQuery, page: &PageQuery) -> AppResult<(Vec<DnsRecordItem>, u64)> {
        panic!("unexpected DnsReadRepo::list_admin_records")
    }
    async fn get_admin_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<DnsRecordItem>> {
        Ok(Some(record(record_id)))
    }
}

#[async_trait]
#[allow(unused_variables)]
impl PortalReadRepo for Memory {
    async fn get_public_portal(&self, host: Option<&str>) -> AppResult<PublicPortalPayload> {
        Ok(PublicPortalPayload {
            site: json!({}), stats: json!({}), features: Default::default(), notices: vec![],
            actions: json!({}), template: String::new(), maintenance: json!({"enabled":false}),
        })
    }
}

#[async_trait]
#[allow(unused_variables)]
impl DnsWriteRepo for Memory {
    async fn list_record_types_admin(&self, query: &rustdns_core::dns_models::RecordTypeQuery, page: &PageQuery) -> AppResult<(Vec<RecordTypeRecord>, u64)> { unimplemented!() }
    async fn create_record_type(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertRecordTypeCmd) -> AppResult<i64> { unimplemented!() }
    async fn update_record_type(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertRecordTypeCmd) -> AppResult<()> { unimplemented!() }
    async fn delete_record_type(&self, auth: &AuthContext, id: i64) -> AppResult<u64> { unimplemented!() }
    async fn get_domain_by_id(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Option<DomainRecord>> {
        self.get_visible_domain_for_user(auth, domain_id).await
    }
    async fn get_visible_domain_for_user(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Option<DomainRecord>> {
        Ok(Some(DomainRecord {
            id: domain_id, aggregate_domain_id: None, domain_name: "example.org".into(),
            provider_code: "test".into(), provider_type: None, filing_number: None, filing_type: None,
            base_points: 0.into(), require_real_name: domain_id == 9, risk_detection_enabled: false,
            shared: false, blocked_prefixes: Some("admin".into()), group_id: None, hidden_status: 0,
            tag: None, price_mode: "FIXED".into(), discount_template_id: None, status: "0".into(),
            sort_order: 0, tenant_id: if domain_id == 8 { 8 } else { 7 }, create_time: None,
        }))
    }
    async fn create_domain(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDomainCmd) -> AppResult<i64> { unimplemented!() }
    async fn update_domain(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDomainCmd) -> AppResult<()> { unimplemented!() }
    async fn batch_update_domains(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::BatchUpdateDomainCmd) -> AppResult<u64> { unimplemented!() }
    async fn delete_domain(&self, auth: &AuthContext, domain_id: i64) -> AppResult<u64> { unimplemented!() }
    async fn upsert_aggregate_domains(&self, auth: &AuthContext, domains: &[rustdns_core::adapters::AggregateDnsDomain]) -> AppResult<u64> { unimplemented!() }
    async fn list_public_domains(&self, query: &rustdns_core::dns_models::PublicDomainsQuery) -> AppResult<rustdns_core::dns_models::PublicDomainsPayload> {
        Ok(PublicDomainsPayload { group_type: "all".into(), sort_by: "default".into(),
            total: 0, group_counts: json!({}), rows: vec![] })
    }
    async fn list_admin_plans(&self, auth: &AuthContext, query: &rustdns_core::dns_models::DomainPlanQuery, page: &PageQuery) -> AppResult<(Vec<DomainPlanRecord>, u64)> { unimplemented!() }
    async fn get_plan_by_id(&self, auth: &AuthContext, plan_id: i64) -> AppResult<Option<DomainPlanRecord>> { unimplemented!() }
    async fn create_plan(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDomainPlanCmd) -> AppResult<i64> { unimplemented!() }
    async fn update_plan(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDomainPlanCmd) -> AppResult<()> { unimplemented!() }
    async fn delete_plan(&self, auth: &AuthContext, plan_id: i64) -> AppResult<u64> { unimplemented!() }
    async fn list_domain_tags(&self, query: &rustdns_core::dns_models::DomainTagQuery, page: &PageQuery) -> AppResult<(Vec<rustdns_core::dns_models::DomainTagRecord>, u64)> { unimplemented!() }
    async fn create_domain_tag(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDomainTagCmd) -> AppResult<i64> { unimplemented!() }
    async fn update_domain_tag(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDomainTagCmd) -> AppResult<()> { unimplemented!() }
    async fn delete_domain_tag(&self, auth: &AuthContext, id: i64) -> AppResult<u64> { unimplemented!() }
    async fn list_discount_templates(&self, auth: &AuthContext, query: &rustdns_core::dns_models::DiscountTemplateQuery, page: &PageQuery) -> AppResult<(Vec<rustdns_core::dns_models::DiscountTemplateRecord>, u64)> { unimplemented!() }
    async fn create_discount_template(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDiscountTemplateCmd) -> AppResult<i64> { unimplemented!() }
    async fn update_discount_template(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertDiscountTemplateCmd) -> AppResult<()> { unimplemented!() }
    async fn delete_discount_template(&self, auth: &AuthContext, id: i64) -> AppResult<u64> { unimplemented!() }
    async fn count_user_active_records(&self, user_id: i64, tenant_id: i64) -> AppResult<u64> {
        Ok(self.creates.lock().unwrap().len() as u64)
    }
    async fn create_dns_record(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::CreateDnsRecordCmd) -> AppResult<DnsRecordItem> {
        assert_eq!((cmd.target_user_id, cmd.tenant_id), (auth.user_id, auth.tenant_id));
        self.creates.lock().unwrap().push(cmd);
        Ok(record(1))
    }
    async fn update_dns_record(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpdateDnsRecordCmd) -> AppResult<DnsRecordItem> {
        assert!(!cmd.is_admin_override);
        Ok(record(cmd.record_id))
    }
    async fn renew_dns_record(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::RenewDnsRecordCmd) -> AppResult<DnsRecordItem> {
        assert_eq!(cmd.charge_points, rust_decimal::Decimal::from(6));
        Ok(record(cmd.record_id))
    }
    async fn pause_dns_record(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::PauseDnsRecordCmd) -> AppResult<u64> {
        Ok(1)
    }
    async fn resume_dns_record(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::ResumeDnsRecordCmd) -> AppResult<u64> {
        Ok(1)
    }
    async fn delete_dns_record(&self, auth: &AuthContext, record_id: i64, is_admin: bool, operator: &str) -> AppResult<u64> {
        Ok(1)
    }
    async fn soft_delete_dns_record(&self, auth: &AuthContext, record_id: i64, operator: &str) -> AppResult<u64> { unimplemented!() }
    async fn enqueue_manual_sync(&self, auth: &AuthContext, record_id: i64, deleted_cleanup: bool, operator: &str) -> AppResult<u64> { unimplemented!() }
    async fn get_latest_pause_reason(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<String>> {
        Ok(None)
    }
}

#[async_trait]
#[allow(unused_variables)]
impl ApiKeyRepo for Memory {
    async fn list_user_api_keys(&self, auth: &AuthContext) -> AppResult<Vec<rustdns_core::dns_models::ApiKeyRecord>> {
        Ok(self.keys.lock().unwrap().clone())
    }
    async fn create_api_key(&self, cmd: rustdns_core::dns_models::CreateApiKeyCmd) -> AppResult<rustdns_core::dns_models::ApiKeyRecord> {
        let mut keys = self.keys.lock().unwrap();
        let k = ApiKeyRecord { id: keys.len() as i64 + 1, user_id: cmd.user_id, tenant_id: cmd.tenant_id,
            key_prefix: cmd.key_prefix, key_hash: cmd.key_hash, name: cmd.name, scopes: cmd.scopes,
            domain_ids: cmd.domain_ids, record_ids: cmd.record_ids, expires_at: cmd.expires_at,
            revoked_at: None, last_used_at: None };
        keys.push(k.clone());
        Ok(k)
    }
    async fn update_api_key(&self, cmd: rustdns_core::dns_models::UpdateApiKeyCmd) -> AppResult<rustdns_core::dns_models::ApiKeyRecord> {
        let mut keys = self.keys.lock().unwrap();
        let k = keys.iter_mut().find(|k| k.id == cmd.id && k.user_id == cmd.user_id && k.tenant_id == cmd.tenant_id).unwrap();
        k.name = cmd.name;
        k.scopes = cmd.scopes;
        k.domain_ids = cmd.domain_ids;
        k.record_ids = cmd.record_ids;
        k.expires_at = cmd.expires_at;
        Ok(k.clone())
    }
    async fn revoke_api_key(&self, auth: &AuthContext, key_id: i64) -> AppResult<bool> {
        let mut keys = self.keys.lock().unwrap();
        let k = keys.iter_mut().find(|k| k.id == key_id && k.user_id == auth.user_id && k.tenant_id == auth.tenant_id).unwrap();
        k.revoked_at = Some(Utc::now());
        Ok(true)
    }
    async fn revoke_all_user_api_keys(&self, auth: &AuthContext) -> AppResult<u64> {
        let mut count = 0;
        for k in self.keys.lock().unwrap().iter_mut().filter(|k| k.user_id == auth.user_id && k.tenant_id == auth.tenant_id) {
            k.revoked_at = Some(Utc::now());
            count += 1;
        }
        Ok(count)
    }
    async fn resolve_active_api_key(&self, key_hash: &[u8; 32]) -> AppResult<Option<rustdns_core::dns_models::ApiKeyAuthContext>> {
        Ok(self.keys.lock().unwrap().iter().find(|k| &k.key_hash == key_hash && k.to_view(Utc::now()).active)
            .map(|k| ApiKeyAuthContext { key_id: k.id, user_id: k.user_id, user_name: "alice".into(),
                tenant_id: k.tenant_id, key_prefix: k.key_prefix.clone(), key_hash_hex: hex::encode(key_hash),
                scopes: k.scopes.clone(), domain_ids: k.domain_ids.clone(), record_ids: k.record_ids.clone() }))
    }
    async fn insert_api_access_log(&self, entry: rustdns_core::dns_models::ApiAccessLogEntry) -> AppResult<()> {
        self.access.lock().unwrap().push(entry);
        Ok(())
    }
}

#[async_trait]
#[allow(unused_variables)]
impl ProxyRepo for Memory {
    async fn list_proxy_nodes(&self, auth: &AuthContext, query: &rustdns_core::dns_models::ProxyNodeQuery, page: &PageQuery) -> AppResult<(Vec<rustdns_core::dns_models::ProxyNodeRecord>, u64)> { unimplemented!() }
    async fn get_proxy_node(&self, auth: &AuthContext, id: i64) -> AppResult<Option<rustdns_core::dns_models::ProxyNodeRecord>> {
        let health = self.node_health.lock().unwrap().clone();
        Ok(Some(ProxyNodeRecord { id, node_code: "test".into(), node_name: "test".into(),
            node_url: "https://example.org".into(), entry_host: None, bt_config_ref: None,
            health_status: health.as_ref().map(|h| h.0.clone()).unwrap_or_default(),
            capacity_limit: 1, used_capacity: 0, last_check_time: None, last_check_message: None,
            last_bt_status: health.map(|h| h.1), status: "0".into(), config_json: Some(r#"{"token":"never-expose"}"#.into()),
            tenant_id: if id == 8 { 8 } else { 7 }, create_time: None }))
    }
    async fn create_proxy_node(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertProxyNodeCmd) -> AppResult<i64> { unimplemented!() }
    async fn update_proxy_node(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::UpsertProxyNodeCmd) -> AppResult<()> { unimplemented!() }
    async fn delete_proxy_node(&self, auth: &AuthContext, id: i64) -> AppResult<u64> { unimplemented!() }
    async fn update_proxy_node_health(&self, node_id: i64, health_status: &str, last_bt_status: &str, message: &str, operator: &str) -> AppResult<()> {
        *self.node_health.lock().unwrap() = Some((health_status.into(),last_bt_status.into()));
        Ok(())
    }
    async fn list_proxy_sites(&self, auth: &AuthContext, query: &rustdns_core::dns_models::ProxySiteQuery, page: &PageQuery) -> AppResult<(Vec<rustdns_core::dns_models::ProxySiteRecord>, u64)> { unimplemented!() }
    async fn get_proxy_site(&self, auth: &AuthContext, id: i64) -> AppResult<Option<rustdns_core::dns_models::ProxySiteRecord>> {
        Ok(self.site.lock().unwrap().clone().filter(|s| s.id == id))
    }
    async fn get_proxy_site_by_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<rustdns_core::dns_models::ProxySiteRecord>> {
        Ok(self.site.lock().unwrap().clone().filter(|s| s.record_id == record_id))
    }
    async fn create_proxy_site(&self, auth: &AuthContext, cmd: rustdns_core::dns_models::CreateProxySiteCmd) -> AppResult<i64> {
        let mut site = self.site.lock().unwrap();
        assert!(site.is_none());
        *site = Some(ProxySiteRecord {
            id: 11, mapping_no: cmd.mapping_no, record_id: cmd.record_id, user_id: cmd.user_id,
            tenant_id: cmd.tenant_id, node_id: cmd.node_id, bt_site_id: None, site_name: cmd.site_name,
            access_domain: cmd.access_domain, origin_url: cmd.origin_url, proxy_path: cmd.proxy_path,
            proxy_host_header: cmd.proxy_host_header, proxy_timeout_seconds: cmd.proxy_timeout_seconds,
            cache_enabled: cmd.cache_enabled, ssl_enabled: cmd.ssl_enabled, force_https: cmd.force_https,
            rewrite_config_path: cmd.rewrite_config_path, proxy_config: cmd.proxy_config,
            status: String::new(), bind_status: String::new(), proxy_status: String::new(),
            last_action: None, last_success: 0, last_message: None, last_action_time: None,
            last_operation_id: None, node_name: None, record_no: None, fqdn: None, user_name: None, create_time: None,
        });
        Ok(11)
    }
    async fn update_proxy_site_state(&self, cmd: rustdns_core::dns_models::UpdateProxySiteStateCmd) -> AppResult<()> {
        let mut site = self.site.lock().unwrap();
        let s = site.as_mut().unwrap();
        assert_eq!(s.id, cmd.site_id);
        s.bt_site_id = cmd.bt_site_id;
        s.status = cmd.status;
        s.proxy_status = cmd.proxy_status;
        s.bind_status = cmd.bind_status;
        s.last_action = Some(cmd.last_action);
        s.last_success = cmd.last_success;
        s.last_operation_id = cmd.last_operation_id;
        Ok(())
    }
    async fn delete_proxy_site(&self, auth: &AuthContext, id: i64) -> AppResult<u64> {
        assert_eq!(self.site.lock().unwrap().take().unwrap().id, id);
        Ok(1)
    }
    async fn refresh_node_used_capacity(&self, node_id: i64) -> AppResult<()> {
        self.refreshes.fetch_add(1, Relaxed);
        Ok(())
    }
    async fn insert_proxy_operation_log(&self, cmd: rustdns_core::dns_models::InsertProxyLogCmd) -> AppResult<i64> {
        self.proxy_logs.lock().unwrap().push(cmd);
        Ok(1)
    }
    async fn list_proxy_operation_logs(&self, auth: &AuthContext, query: &rustdns_core::dns_models::ProxyLogQuery, page: &PageQuery) -> AppResult<(Vec<rustdns_core::dns_models::ProxyOperationLogRecord>, u64)> { unimplemented!() }
}

#[async_trait]
#[allow(unused_variables)]
impl rustdns_core::adapters::AggregateDnsClient for Memory {
    async fn config_status(&self) -> rustdns_core::adapters::AdapterConfigStatus {
        rustdns_core::adapters::AdapterConfigStatus { adapter: "aggregateDns".into(), config_error: None, enabled: false, ready: false, base_url_configured: false, notes: vec![] }
    }
    async fn list_domains(&self, offset: usize, limit: usize, extra: &std::collections::BTreeMap<String, String>) -> AppResult<Vec<rustdns_core::adapters::AggregateDnsDomain>> { unimplemented!() }
    async fn get_domain(&self, domain_id: &str) -> AppResult<Option<rustdns_core::adapters::AggregateDnsDomain>> { unimplemented!() }
    async fn list_records(&self, domain_id: &str, subdomain: Option<&str>, offset: usize, limit: usize) -> AppResult<rustdns_core::adapters::AggregateDnsListPage> {
        Ok(rustdns_core::adapters::AggregateDnsListPage { total: 0, total_known: true, rows: vec![] })
    }
    async fn create_record(&self, req: &rustdns_core::adapters::AggregateDnsRecordReq) -> AppResult<rustdns_core::adapters::AggregateDnsWriteResult> { unimplemented!() }
    async fn update_record(&self, req: &rustdns_core::adapters::AggregateDnsRecordReq) -> AppResult<rustdns_core::adapters::AggregateDnsWriteResult> { unimplemented!() }
    async fn update_record_status(&self, domain_id: &str, record_id: &str, status: &str) -> AppResult<serde_json::Value> { unimplemented!() }
    async fn delete_record(&self, domain_id: &str, record_id: &str) -> AppResult<serde_json::Value> { unimplemented!() }
}

#[async_trait]
#[allow(unused_variables)]
impl rustdns_core::adapters::BtPanelClient for Memory {
    async fn config_status(&self) -> rustdns_core::adapters::AdapterConfigStatus {
        rustdns_core::adapters::AdapterConfigStatus { adapter: "btPanel".into(),
            config_error: self.panel_error.load(Relaxed).then(|| "read failed".into()),
            enabled: self.panel_enabled.load(Relaxed), ready: true, base_url_configured: true, notes: vec![] }
    }
    async fn get_network_status(&self) -> AppResult<rustdns_core::adapters::BtPanelResponse> { unimplemented!() }
    async fn list_sites(&self, page: u32, limit: u32, search: &str) -> AppResult<Vec<rustdns_core::adapters::BtSiteSummary>> {
        Ok(vec![rustdns_core::adapters::BtSiteSummary {
            id: 42, name: "www.example.org".into(), path: "/www/wwwroot/www.example.org".into(), status: "1".into(),
        }])
    }
    async fn add_site(&self, domain: &str, site_path: &str, php_version: &str, remark: &str) -> AppResult<rustdns_core::adapters::BtPanelResponse> { unimplemented!() }
    async fn add_domain(&self, site_id: i64, site_name: &str, domain: &str) -> AppResult<rustdns_core::adapters::BtPanelResponse> { unimplemented!() }
    async fn get_file_body(&self, path: &str) -> AppResult<rustdns_core::adapters::BtPanelResponse> { unimplemented!() }
    async fn save_file_body(&self, path: &str, data: &str) -> AppResult<rustdns_core::adapters::BtPanelResponse> { unimplemented!() }
    async fn reload_nginx(&self) -> AppResult<rustdns_core::adapters::BtPanelResponse> { unimplemented!() }
    async fn start_site(&self, site_id: i64, site_name: &str) -> AppResult<rustdns_core::adapters::BtPanelResponse> { unimplemented!() }
    async fn stop_site(&self, site_id: i64, site_name: &str) -> AppResult<rustdns_core::adapters::BtPanelResponse> {
        assert_eq!(site_id, 42);
        Err(AppError::ServiceUnavailable("stop failed".into()))
    }
}
