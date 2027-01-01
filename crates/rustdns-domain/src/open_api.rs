use crate::{DnsService, bad, denied, dns::RecordInput, missing};
use rustdns_core::{AppError, AppResult, AuthContext, PageQuery, dns_models::*, models::*, repos::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Balance, Domains, Plans, Types, AnonymousTypes, Records, Record, Create, Update, Renew, Delete, Reasons,
}

impl Action {
    fn scope(self) -> &'static str {
        match self {
            Self::Create => API_KEY_SCOPE_CREATE,
            Self::Update => API_KEY_SCOPE_RESOLVE,
            Self::Renew => API_KEY_SCOPE_RENEW,
            Self::Delete => API_KEY_SCOPE_DELETE,
            _ => API_KEY_SCOPE_READ,
        }
    }
}

pub struct OpenLegacyApiService {
    dns: DnsService,
    keys: Arc<dyn ApiKeyRepo>,
    system: Arc<dyn SystemRepo>,
    read: Arc<dyn DnsReadRepo>,
    write: Arc<dyn DnsWriteRepo>,
    limits: Arc<dyn RateLimitRepo>,
}

fn unauthorized() -> AppError { AppError::Unauthorized("API 密钥无效或已过期".into()) }

fn owner(k: &ApiKeyAuthContext) -> AuthContext {
    AuthContext {
        user_id: k.user_id, user_name: k.user_name.clone(), nick_name: k.user_name.clone(),
        tenant_id: k.tenant_id, is_platform_admin: false, impersonator_user_id: None,
        roles: vec![], permissions: vec![], session_public_id: String::new(),
        sid_hash: [0; 32], auth_version: 0,
    }
}

fn allowed(k: &ApiKeyAuthContext, r: &DnsRecordItem) -> bool {
    r.user_id == k.user_id && r.tenant_id == k.tenant_id && r.del_flag == "0"
        && k.allows_domain(r.domain_id) && k.allows_record(r.id)
}

fn record(r: &DnsRecordItem) -> Value {
    let status = match r.status { 0 => "enabled", 1 => "paused", 2 => "expired", _ => "unknown" };
    json!({
        "id": r.id, "recordId": r.id, "name": r.host_record, "type": r.record_type,
        "line": r.record_line, "value": r.record_value, "domainNameId": r.domain_id,
        "domain": r.main_domain, "mainDomain": r.main_domain, "fqdn": r.fqdn,
        "expireDate": r.expire_time.map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string()),
        "status": status, "statusCode": r.status, "wxstatus": 0, "qqstatus": 0
    })
}

impl OpenLegacyApiService {
    pub fn new(dns: DnsService, keys: Arc<dyn ApiKeyRepo>, system: Arc<dyn SystemRepo>,
        read: Arc<dyn DnsReadRepo>, write: Arc<dyn DnsWriteRepo>, limits: Arc<dyn RateLimitRepo>) -> Self {
        Self { dns, keys, system, read, write, limits }
    }

    async fn limit(&self, bucket: &str) -> AppResult<()> {
        let hash: [u8;32] = Sha256::digest(bucket.as_bytes()).into();
        match self.limits.record_hit(&hash, 60, 120, 60).await? {
            RateLimitDecision::Allowed { .. } => Ok(()),
            RateLimitDecision::Locked { .. } => Err(AppError::TooManyRequests("请求过于频繁".into())),
        }
    }

    pub async fn call(&self, action: Action, endpoint: &'static str, ip: &str, token: &str,
        x: RecordInput, page: Option<PageQuery>) -> AppResult<Value> {
        // Only allowlisted numeric metadata ever reaches the audit table.
        let summary = json!({"id":x.id, "domainId":x.domain_id, "planId":x.plan_id}).to_string();
        let mut caller = None;
        let mut token_hash = None;
        let result = async {
            self.limit(&format!("dns:ip:{ip}")).await?;
            if action == Action::AnonymousTypes { return self.types().await; }
            if token.trim().is_empty() { return Err(unauthorized()); }
            let hash: [u8;32] = Sha256::digest(token.as_bytes()).into();
            let hex = hex::encode(hash);
            token_hash = Some(hex.clone());
            self.limit(&format!("dns:key:{hex}")).await?;
            let k = self.keys.resolve_active_api_key(&hash).await?.ok_or_else(unauthorized)?;
            caller = Some((k.user_id, k.tenant_id));
            if !k.has_scope(action.scope()) { return Err(denied()); }
            self.dispatch(&k, action, x, page).await
        }.await;
        let log = ApiAccessLogEntry {
            endpoint: endpoint.into(), user_id: caller.map(|c| c.0), tenant_id: caller.map_or(0, |c| c.1),
            token_hash, success: result.is_ok(), request_summary: summary.chars().take(1000).collect(),
            message: result.as_ref().map_or_else(|e| e.business_code().to_string(), |_| "OK".into()),
        };
        if self.keys.insert_api_access_log(log).await.is_err() {
            tracing::warn!("DNS API access log write failed");
        }
        result
    }

    async fn types(&self) -> AppResult<Value> {
        Ok(json!(self.read.list_record_types().await?.into_iter().filter(|t| t.status == "0")
            .map(|t| t.type_code).collect::<Vec<_>>()))
    }

    async fn dispatch(&self, k: &ApiKeyAuthContext, action: Action, x: RecordInput, page: Option<PageQuery>) -> AppResult<Value> {
        let a = owner(k);
        let mut p = page.clone().unwrap_or(PageQuery { page_size: 200, ..Default::default() });
        p.clamped_page_num().checked_mul(p.clamped_page_size()).ok_or_else(bad)?;
        match action {
            Action::Balance => {
                let profile = self.system.get_or_init_user_profile(a.user_id).await?;
                if profile.user_id != a.user_id || profile.tenant_id != a.tenant_id { return Err(denied()); }
                Ok(json!({"points":profile.point_balance}))
            }
            Action::Domains => {
                let mut out = vec![];
                loop {
                    let (rows, total) = self.read.list_available_domains(&a, &DomainQuery::default(), &p).await?;
                    let done = rows.is_empty() || p.offset().saturating_add(rows.len() as u64) >= total;
                    out.extend(rows.iter().filter(|d| d.tenant_id == k.tenant_id && d.status == "0" && k.allows_domain(d.id))
                        .map(|d| json!({"id":d.id,"domain":d.domain_name,"domainName":d.domain_name,
                            "filingNumber":d.filing_number,"status":d.status})));
                    if done || page.is_some() { break; }
                    p.page_num += 1;
                }
                Ok(Value::Array(out))
            }
            Action::Plans => {
                let id = x.domain_id.or(x.id).ok_or_else(bad)?;
                if !k.allows_domain(id) { return Err(denied()); }
                self.dns.visible_domain(&a, id).await?;
                let plans = self.read.list_active_plans(&a, id).await?;
                Ok(Value::Array(plans.iter().filter(|p| p.tenant_id == k.tenant_id && p.domain_id == id && p.status == "0")
                    .map(|p| json!({"monthsId":p.id,"id":p.id,"days":p.days,"points":p.sold_points,
                        "renewalPoints":p.renewal_points,"name":p.plan_name})).collect()))
            }
            Action::Types | Action::AnonymousTypes => self.types().await,
            Action::Records => {
                if x.domain_id.is_some_and(|id| !k.allows_domain(id)) { return Err(denied()); }
                let q = DnsRecordQuery { user_id: Some(a.user_id), domain_id: x.domain_id, ..Default::default() };
                let mut out = vec![];
                loop {
                    let (rows, total) = self.read.list_user_records(&a, &q, &p).await?;
                    let done = rows.is_empty() || p.offset().saturating_add(rows.len() as u64) >= total;
                    out.extend(rows.iter().filter(|r| allowed(k, r)).map(record));
                    if done || page.is_some() { break; }
                    p.page_num += 1;
                }
                Ok(Value::Array(out))
            }
            Action::Create => {
                let domain = x.domain_id.ok_or_else(bad)?;
                if !k.allows_domain(domain) { return Err(denied()); }
                let r = self.dns.create_user_record(&a, x).await?;
                Ok(json!({"recordId":r.id}))
            }
            _ => {
                let id = x.id.ok_or_else(bad)?;
                if !k.allows_record(id) { return Err(denied()); }
                let r = self.dns.user_record(&a, id).await?;
                if !allowed(k, &r) { return Err(denied()); }
                match action {
                    Action::Record => Ok(record(&r)),
                    Action::Update => {
                        self.dns.update_user_record(&a, id, x).await?;
                        Ok(json!({"recordId":id}))
                    }
                    Action::Renew => {
                        let r = self.dns.renew_user_record(&a, id, x).await?;
                        Ok(json!({"recordId":id,"orderId":id,
                            "expireTime":r.expire_time.map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string())}))
                    }
                    Action::Delete => {
                        self.dns.delete_user_record(&a, id).await?;
                        Ok(json!({"recordId":id,"deleted":true}))
                    }
                    Action::Reasons => {
                        let reason = self.write.get_latest_pause_reason(&a, id).await?
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or_else(|| if r.status == 1 { "解析已暂停".into() } else { String::new() });
                        Ok(json!({"reason":reason}))
                    }
                    _ => Err(missing()),
                }
            }
        }
    }
}
