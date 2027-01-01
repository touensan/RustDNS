use std::{net::{IpAddr, Ipv4Addr}, sync::Arc};
use chrono::{Duration, Utc};
use rustdns_core::{AppError, AppResult, AuthContext, JwtConfig, models::*, repos::*};
use sha2::{Digest, Sha256};
use crate::jwt::Claims;

#[derive(Clone)]
pub struct AuthService {
    pub(crate) secret: String,
    cfg: JwtConfig,
    sessions: Arc<dyn SessionRepo>,
    pub(crate) captchas: Arc<dyn CaptchaRepo>,
    limits: Arc<dyn RateLimitRepo>,
    system: Arc<dyn SystemRepo>,
}

fn expired() -> AppError {
    AppError::Unauthorized("登录已失效，请重新登录".into())
}

fn active(user: &UserRecord) -> bool {
    user.status == "0" && user.del_flag == "0"
}

fn denied(list: &str, ip: &str) -> bool {
    list.split([',',';',' ','\n']).map(str::trim).filter(|s| !s.is_empty()).any(|pattern| {
        if pattern == ip || pattern == "*" { return true; }
        if let Some((lo, hi)) = pattern.split_once('-') {
            if let (Ok(lo), Ok(hi), Ok(addr)) = (lo.parse::<Ipv4Addr>(), hi.parse::<Ipv4Addr>(), ip.parse::<Ipv4Addr>()) {
                return (lo..=hi).contains(&addr);
            }
        }
        pattern.split('.').count() == 4 && ip.split('.').count() == 4
            && pattern.split('.').zip(ip.split('.')).all(|(p,v)| p == "*" || p == v)
    })
}

impl AuthService {
    pub fn new(jwt_secret: String, jwt_cfg: JwtConfig, sessions: Arc<dyn SessionRepo>,
        captchas: Arc<dyn CaptchaRepo>, rate_limits: Arc<dyn RateLimitRepo>, system: Arc<dyn SystemRepo>) -> Self {
        Self { secret: jwt_secret, cfg: jwt_cfg, sessions, captchas, limits: rate_limits, system }
    }

    pub(crate) async fn flag(&self, key: &str, default: bool) -> AppResult<bool> {
        Ok(self.system.get_config_value_by_key(key).await?
            .map_or(default, |v| v.eq_ignore_ascii_case("true")))
    }

    async fn matches(password: &str, user: &UserRecord) -> AppResult<bool> {
        let hash = user.password_hash.clone();
        let plain = password.to_owned();
        tokio::task::spawn_blocking(move || Self::verify_password(&plain, &hash))
            .await.map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn hash_async(plain: String) -> AppResult<String> {
        tokio::task::spawn_blocking(move || Self::hash_password(&plain))
            .await.map_err(|e| AppError::Internal(e.to_string()))?
    }

    async fn log(&self, name: &str, ip: &str, ua: &str, success: bool, msg: &str) -> AppResult<()> {
        self.system.insert_login_info(LoginInfoRecord {
            info_id: 0, user_name: name.chars().take(50).collect(), ipaddr: ip.into(),
            browser: ua.chars().take(50).collect(), os: String::new(), login_location: String::new(),
            status: if success { "0" } else { "1" }.into(), msg: msg.into(), login_time: Some(Utc::now()),
        }).await
    }

    async fn tenant_active(&self, id: i64) -> AppResult<bool> {
        if id == 0 { return Ok(true); }
        Ok(self.system.get_tenant_by_id(id).await?.is_some_and(|t|
            t.status == "0" && t.del_flag == "0" && t.expire_time.is_none_or(|exp| exp > Utc::now())))
    }

    async fn issue(&self, user: &UserRecord, tenant_id: i64, operator: Option<&AuthContext>,
        ip: &str, ua: &str) -> AppResult<String> {
        let claims = Claims { login_user_key: hex::encode(rand::random::<[u8;32]>()), sub: user.user_name.clone() };
        let token = claims.sign(self.secret.as_bytes())?;
        let sid_hash = claims.hash();
        self.sessions.create_session(NewSession {
            sid_hash, session_public_id: hex::encode(rand::random::<[u8;16]>()),
            tenant_id, user_id: user.user_id, auth_version: user.auth_version,
            impersonator_user_id: operator.map(|a| a.user_id),
            impersonator_sid_hash: operator.map(|a| a.sid_hash),
            impersonator_auth_version: operator.map(|a| a.auth_version),
            expires_at: Utc::now() + Duration::minutes(self.cfg.expire_minutes),
            ip_addr: ip.into(), ua_summary: ua.chars().take(160).collect(),
        }).await?;
        let audit = async {
            if operator.is_none() {
                self.system.update_user_login_meta(user.user_id, ip).await?;
            }
            let msg = match operator.map(|a| a.user_id) {
                Some(id) => {
                    let msg = format!("管理员 {id} 代登用户 {}", user.user_id);
                    self.system.insert_oper_log(OperLogRecord {
                        oper_id: 0, title: "管理员代登".into(), business_type: 0,
                        method: "AuthService::impersonate".into(), request_method: "POST".into(),
                        operator_type: 1, oper_name: id.to_string(), dept_name: String::new(),
                        oper_url: format!("/system/user/impersonate/{}", user.user_id),
                        oper_ip: ip.into(), oper_location: String::new(),
                        oper_param: serde_json::json!({"impersonatorUserId": id, "userId": user.user_id,
                            "tenantId":tenant_id}).to_string(),
                        json_result: String::new(), status: 0, error_msg: String::new(),
                        oper_time: Some(Utc::now()), cost_time: 0,
                    }).await?;
                    msg
                }
                None => "登录成功".into(),
            };
            self.log(&user.user_name, ip, ua, true, &msg).await
        }.await;
        if let Err(e) = audit {
            self.sessions.revoke_session(&sid_hash).await?;
            return Err(e);
        }
        Ok(token)
    }

    pub async fn login(&self, username: &str, password: &str, code: &str, uuid: &str,
        ip: &str, ua: &str) -> AppResult<String> {
        let name = username.trim();
        let blocked = self.system.get_config_value_by_key("sys.login.blackIPList").await?.unwrap_or_default();
        if denied(&blocked, ip) {
            self.log(name, ip, ua, false, "IP 禁止访问").await?;
            return Err(AppError::Forbidden("IP 禁止访问".into()));
        }
        let scope = |key: &str| -> [u8;32] { Sha256::digest(format!("login:{}", key.to_lowercase())).into() };
        let mut key = scope(name);
        let addr = ip.parse::<IpAddr>().map(|v| v.to_canonical().to_string()).unwrap_or_default();
        let ip_key: [u8;32] = Sha256::digest(format!("login-ip:{addr}")).into();
        let locked = || AppError::TooManyRequests("登录失败次数过多，请稍后再试".into());
        let burst_key: [u8;32] = Sha256::digest(format!("login-burst:{addr}")).into();
        if matches!(self.limits.record_hit(&burst_key, 60, 25, 60).await?, RateLimitDecision::Locked { .. }) {
            return Err(locked());
        }
        for bucket in [&ip_key, &key] {
            if matches!(self.limits.check_locked(bucket).await?, RateLimitDecision::Locked { .. }) {
                return Err(locked());
            }
        }
        let user = self.system.find_user_by_login(name).await?;
        if let Some(u) = &user {
            let canonical = scope(&u.user_name);
            if key != canonical && matches!(self.limits.check_locked(&canonical).await?, RateLimitDecision::Locked { .. }) {
                return Err(locked());
            }
            key = canonical;
        }
        let error = match self.check_code(uuid, code).await {
            Err(e @ AppError::BadRequest(_)) => e,
            Err(e) => return Err(e),
            Ok(()) => {
                if let Some(u) = user.filter(active) && Self::matches(password, &u).await? {
                    let profile = self.system.get_or_init_user_profile(u.user_id).await?;
                    if self.tenant_active(profile.tenant_id).await? {
                        // A successful login must not clear other accounts' IP failures.
                        self.limits.reset_scope(&key).await?;
                        return self.issue(&u, profile.tenant_id, None, ip, ua).await;
                    }
                    AppError::Forbidden("租户不可用".into())
                } else {
                    AppError::BadRequest("用户名或密码错误".into())
                }
            }
        };
        let secs = self.cfg.lock_minutes.max(1) as u64 * 60;
        for (bucket, threshold) in [(&key, self.cfg.max_login_retries), (&ip_key, 20)] {
            self.limits.record_hit(bucket, secs, threshold, secs).await?;
        }
        self.log(name, ip, ua, false, &error.to_string()).await?;
        Err(error)
    }

    pub async fn authenticate(&self, header: &str) -> AppResult<AuthContext> {
        let claims = Claims::parse(header, self.secret.as_bytes())?;
        let sid_hash = claims.hash();
        let s = self.sessions.get_active_session(&sid_hash).await?
            .filter(|s| s.revoked_at.is_none() && s.expires_at > Utc::now() && s.sid_hash == sid_hash)
            .ok_or_else(expired)?;
        let u = self.system.find_user_by_id(s.user_id).await?
            .filter(|u| active(u) && u.auth_version == s.auth_version && u.user_name == claims.sub)
            .ok_or_else(expired)?;
        if self.system.get_or_init_user_profile(u.user_id).await?.tenant_id != s.tenant_id
            || !self.tenant_active(s.tenant_id).await? {
            self.sessions.revoke_session(&sid_hash).await?;
            return Err(expired());
        }
        let roles: Vec<_> = self.system.get_user_roles(u.user_id).await?.into_iter()
            .filter(|r| r.status == "0" && r.del_flag == "0").map(|r| r.role_key).collect();
        let admin = u.user_id == 1 || roles.iter().any(|r| r == "admin");
        let permissions = self.system.get_user_permissions(u.user_id, admin).await?;
        let now = Utc::now();
        if s.expires_at <= now || (s.expires_at - now <= Duration::minutes(self.cfg.refresh_threshold_minutes)
            && !self.sessions.touch_session(&sid_hash, now + Duration::minutes(self.cfg.expire_minutes)).await?) {
            return Err(expired());
        }
        Ok(AuthContext {
            user_id: u.user_id, user_name: u.user_name, nick_name: u.nick_name, tenant_id: s.tenant_id,
            is_platform_admin: admin && s.tenant_id == 0, impersonator_user_id: s.impersonator_user_id,
            roles, permissions, session_public_id: s.session_public_id, sid_hash, auth_version: s.auth_version,
        })
    }

    pub async fn logout(&self, auth: &AuthContext) -> AppResult<()> {
        self.sessions.revoke_session(&auth.sid_hash).await?;
        Ok(())
    }

    pub async fn impersonate(&self, auth: &AuthContext, id: i64, ip: &str, ua: &str) -> AppResult<String> {
        let forbidden = || AppError::Forbidden("不允许代登该用户".into());
        if !auth.has_permission("dnsr1:user:profile:edit") || id == 1 || id == auth.user_id
            || auth.impersonator_user_id.is_some() {
            return Err(forbidden());
        }
        let user = self.system.find_user_by_id(id).await?.filter(active).ok_or_else(forbidden)?;
        let tenant = self.system.get_or_init_user_profile(id).await?.tenant_id;
        if tenant != auth.tenant_id || !self.tenant_active(tenant).await?
            || self.system.get_user_roles(id).await?.iter().any(|r| r.role_key == "admin")
            || self.system.get_user_permissions(id, false).await?.iter().any(|p| p == "*:*:*") {
            return Err(forbidden());
        }
        self.issue(&user, tenant, Some(auth), ip, ua).await
    }

    pub async fn unlock_screen(&self, auth: &AuthContext, password: &str) -> AppResult<()> {
        let user = self.system.find_user_by_id(auth.user_id).await?
            .filter(|u| active(u) && u.auth_version == auth.auth_version).ok_or_else(expired)?;
        if !Self::matches(password, &user).await? {
            return Err(AppError::BadRequest("密码错误".into()));
        }
        Ok(())
    }

    pub fn validate_username(name: &str) -> AppResult<()> {
        if !(2..=30).contains(&name.trim().chars().count()) || name.contains(['<','>','@'])
            || name.chars().any(char::is_control) {
            return Err(AppError::BadRequest("用户名格式不正确".into()));
        }
        Ok(())
    }

    pub fn validate_email(email: &str) -> AppResult<()> {
        if email.is_empty() { return Ok(()); }
        if !email.chars().any(|c| c.is_whitespace() || c.is_control())
            && let Some((local, domain)) = email.split_once('@')
            && !local.is_empty() && !domain.contains('@') && domain.contains('.')
            && domain.split('.').all(|label| !label.is_empty()) {
            return Ok(());
        }
        Err(AppError::BadRequest("邮箱格式不正确".into()))
    }

    pub async fn register(&self, username: &str, password: &str, email: &str, code: &str, uuid: &str) -> AppResult<i64> {
        if !self.flag("sys.account.registerUser", false).await? {
            return Err(AppError::Forbidden("当前系统未开放注册".into()));
        }
        let name = username.trim();
        Self::validate_username(name)?;
        Self::validate_email(email.trim())?;
        if !(5..=20).contains(&password.chars().count()) {
            return Err(AppError::BadRequest("用户名或密码格式不正确".into()));
        }
        self.check_code(uuid, code).await?;
        let hash = Self::hash_async(password.to_owned()).await?;
        self.system.register_user(name, email.trim(), &hash).await
    }
}


impl AuthService {
    pub async fn mail_captcha(&self,uuid:&str,code:&str)->AppResult<()>{
        self.check_code(uuid,code).await
    }

    pub fn mail_code_mac(&self,purpose:&str,user:i64,email:&str,code:&str)->[u8;32]{
        use hmac::{Hmac,Mac};
        let mut m=Hmac::<Sha256>::new_from_slice(self.secret.as_bytes()).expect("HMAC key length");
        m.update(format!("rustdns/mail/v1/{purpose}/{user}/{email}\0{code}").as_bytes());
        m.finalize().into_bytes().into()
    }
}
