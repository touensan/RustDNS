use crate::{bad, denied, missing, require, required, tenant, validator::*};
use rustdns_core::{AppError, AppResult, AuthContext, TenantScope, PageQuery, adapters::*, dns_models::*, repos::*};
use serde::Deserialize;
use std::{net::{IpAddr, ToSocketAddrs}, sync::Arc};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait OriginResolver: Send + Sync {
    async fn lookup(&self, host: &str, port: u16) -> std::io::Result<Vec<IpAddr>>;
}

struct SystemResolver;

#[async_trait::async_trait]
impl OriginResolver for SystemResolver {
    async fn lookup(&self, host: &str, port: u16) -> std::io::Result<Vec<IpAddr>> {
        Ok((host, port).to_socket_addrs()?.map(|addr| addr.ip()).collect())
    }
}

pub struct ProxyService {
    repo: Arc<dyn ProxyRepo>,
    read: Arc<dyn DnsReadRepo>,
    panel: Arc<dyn BtPanelClient>,
    resolver: Arc<dyn OriginResolver>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeInput {
    pub id: Option<i64>,
    pub node_code: String,
    pub node_name: String,
    pub node_url: String,
    pub entry_host: Option<String>,
    pub bt_config_ref: Option<String>,
    pub capacity_limit: Option<i32>,
    pub status: Option<String>,
    pub config_json: Option<String>,
    pub tenant_id: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionInput {
    pub node_id: i64,
    pub record_id: i64,
    pub origin_url: String,
    pub proxy_path: Option<String>,
    pub proxy_host_header: Option<String>,
    pub proxy_timeout_seconds: Option<i32>,
    pub cache_enabled: Option<i32>,
    pub ssl_enabled: Option<i32>,
    pub force_https: Option<i32>,
    pub remark: Option<String>,
}

fn platform(a: &AuthContext) -> AppResult<()> {
    (a.admin_scope() == TenantScope::PlatformAdmin).then_some(()).ok_or_else(denied)
}

fn validate_config(raw: &str) -> AppResult<()> {
    if raw.is_empty() { return Ok(()); }
    if raw.len() > 2048 { return Err(bad()); }
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|_| bad())?;
    let Some(map) = value.as_object() else { return Err(bad()) };
    for (k, v) in map {
        let valid = match k.as_str() {
            "region" => v.as_str().is_some_and(|s| s.chars().count() <= 64 && !s.chars().any(char::is_control)),
            "note" => v.as_str().is_some_and(|s| s.chars().count() <= 256 && !s.chars().any(char::is_control)),
            "timeout" => v.as_i64().is_some_and(|n| (1..=3600).contains(&n)),
            "tags" => v.as_array().is_some_and(|items| items.len() <= 16 && items.iter().all(|item|
                item.as_str().is_some_and(|s| !s.is_empty() && s.chars().count() <= 32 && !s.chars().any(char::is_control)))),
            _ => false,
        };
        if !valid { return Err(bad()); }
    }
    Ok(())
}

fn panel_error() -> AppError { AppError::ServiceUnavailable("宝塔面板操作失败".into()) }
fn checked(response: BtPanelResponse) -> AppResult<()> {
    (response.success && (200..300).contains(&response.status_code)).then_some(()).ok_or_else(panel_error)
}

impl ProxyService {
    pub fn new(repo: Arc<dyn ProxyRepo>, read: Arc<dyn DnsReadRepo>, panel: Arc<dyn BtPanelClient>) -> Self {
        Self { repo, read, panel, resolver: Arc::new(SystemResolver) }
    }

    pub fn with_resolver(mut self, resolver: Arc<dyn OriginResolver>) -> Self {
        self.resolver = resolver;
        self
    }

    async fn check_origin(&self, origin: &str) -> AppResult<()> {
        if let Some((host, port)) = origin_lookup(origin)? {
            let ips = self.resolver.lookup(&host, port).await
                .map_err(|_| AppError::BadRequest("源站域名解析失败".into()))?;
            if ips.is_empty() || ips.into_iter().any(restricted_ip) {
                return Err(AppError::BadRequest("源站解析到内网或受限地址".into()));
            }
        }
        Ok(())
    }

    async fn panel_enabled(&self) -> AppResult<bool> {
        let status = self.panel.config_status().await;
        if status.config_error.is_some() {
            return Err(AppError::ServiceUnavailable("宝塔面板配置读取失败".into()));
        }
        Ok(status.enabled)
    }

    async fn node(&self, a: &AuthContext, id: i64) -> AppResult<ProxyNodeRecord> {
        self.repo.get_proxy_node(a, id).await?.filter(|n| n.id == id && a.can_access_tenant(n.tenant_id)).ok_or_else(missing)
    }

    async fn site(&self, a: &AuthContext, id: i64) -> AppResult<ProxySiteRecord> {
        self.repo.get_proxy_site(a, id).await?.filter(|s| s.id == id && a.can_access_tenant(s.tenant_id)).ok_or_else(missing)
    }

    pub async fn get_node(&self, a: &AuthContext, id: i64) -> AppResult<ProxyNodeRecord> {
        platform(a)?;
        require(a, "dnsr1:proxy:node:query")?;
        self.node(a, id).await
    }

    pub async fn get_site(&self, a: &AuthContext, id: i64) -> AppResult<ProxySiteRecord> {
        require(a, "dnsr1:proxy:site:query")?;
        self.site(a, id).await
    }

    pub async fn list_nodes(&self, a: &AuthContext, q: &ProxyNodeQuery, p: &PageQuery) -> AppResult<(Vec<ProxyNodeRecord>, u64)> {
        platform(a)?;
        require(a, "dnsr1:proxy:node:list")?;
        let rows = self.repo.list_proxy_nodes(a, q, p).await?;
        if rows.0.iter().any(|n| !a.can_access_tenant(n.tenant_id)) { return Err(denied()); }
        Ok(rows)
    }

    pub async fn list_sites(&self, a: &AuthContext, q: &ProxySiteQuery, p: &PageQuery) -> AppResult<(Vec<ProxySiteRecord>, u64)> {
        require(a, "dnsr1:proxy:site:list")?;
        let rows = self.repo.list_proxy_sites(a, q, p).await?;
        if rows.0.iter().any(|s| !a.can_access_tenant(s.tenant_id)) { return Err(denied()); }
        Ok(rows)
    }

    pub async fn list_logs(&self, a: &AuthContext, q: &ProxyLogQuery, p: &PageQuery) -> AppResult<(Vec<ProxyOperationLogRecord>, u64)> {
        require(a, "dnsr1:proxy:log:list")?;
        let rows = self.repo.list_proxy_operation_logs(a, q, p).await?;
        if rows.0.iter().any(|l| !a.can_access_tenant(l.tenant_id)) { return Err(denied()); }
        Ok(rows)
    }

    pub async fn save_node(&self, a: &AuthContext, x: NodeInput, update: bool) -> AppResult<i64> {
        platform(a)?;
        require(a, if update { "dnsr1:proxy:node:edit" } else { "dnsr1:proxy:node:add" })?;
        if let Some(raw) = &x.config_json { validate_config(raw)?; }
        let old = if update { Some(self.node(a, x.id.ok_or_else(bad)?).await?) } else { None };
        let tenant_id = tenant(a, x.tenant_id.or_else(|| old.as_ref().map(|n| n.tenant_id)))?;
        if old.as_ref().is_some_and(|n| n.tenant_id != tenant_id) { return Err(denied()); }
        let capacity_limit = x.capacity_limit.unwrap_or(0);
        let status = x.status.unwrap_or_else(|| "0".into());
        if capacity_limit < 0 || !matches!(status.as_str(), "0" | "1") { return Err(bad()); }
        let cmd = UpsertProxyNodeCmd {
            id: old.as_ref().map(|n| n.id), node_code: required(&x.node_code, 64)?,
            node_name: required(&x.node_name, 128)?, node_url: normalize_panel_node_url(&x.node_url)?,
            entry_host: x.entry_host, bt_config_ref: x.bt_config_ref, capacity_limit, status,
            config_json: x.config_json, tenant_id, operator: a.user_name.clone(),
        };
        if let Some(node) = old {
            self.repo.update_proxy_node(a, cmd).await?;
            Ok(node.id)
        } else { self.repo.create_proxy_node(a, cmd).await }
    }

    pub async fn delete_node(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        platform(a)?;
        require(a, "dnsr1:proxy:node:remove")?;
        self.node(a, id).await?;
        self.repo.delete_proxy_node(a, id).await
    }

    async fn log(&self, a: &AuthContext, node: &ProxyNodeRecord, site: Option<&ProxySiteRecord>,
        action: &str, success: bool, message: &str) -> AppResult<i64> {
        self.repo.insert_proxy_operation_log(InsertProxyLogCmd {
            node_id: Some(node.id), proxy_site_id: site.map(|s| s.id), record_id: site.map(|s| s.record_id),
            mapping_no: site.map(|s| s.mapping_no.clone()), operation: action.into(), request_payload: None,
            response_status: None, response_body: None, success, message: message.into(),
            tenant_id: node.tenant_id, operator: a.user_name.clone(),
        }).await
    }

    pub async fn check_node(&self, a: &AuthContext, id: i64) -> AppResult<ProxyNodeRecord> {
        platform(a)?;
        require(a, "dnsr1:proxy:node:check")?;
        let node = self.node(a, id).await?;
        let (health, status, ok) = if !self.panel_enabled().await? {
            ("UNKNOWN", "DISABLED", true)
        } else if self.panel.get_network_status().await.and_then(checked).is_ok() {
            ("HEALTHY", "SUCCESS", true)
        } else { ("UNHEALTHY", "FAILED", false) };
        self.repo.update_proxy_node_health(id, health, status, status, &a.user_name).await?;
        self.log(a, &node, None, "CHECK", ok, status).await?;
        self.node(a, id).await
    }

    pub async fn provision(&self, a: &AuthContext, x: ProvisionInput) -> AppResult<ProxySiteRecord> {
        platform(a)?;
        require(a, "dnsr1:proxy:site:provision")?;
        let r = self.read.get_admin_record(a, x.record_id).await?.filter(|r| r.id == x.record_id
            && r.del_flag == "0" && a.can_access_tenant(r.tenant_id)).ok_or_else(missing)?;
        self.panel_enabled().await?;
        if let Some(site) = self.repo.get_proxy_site_by_record(a, r.id).await? {
            if site.tenant_id != r.tenant_id || site.record_id != r.id || site.user_id != r.user_id {
                return Err(denied());
            }
            return Ok(site);
        }
        let node = self.node(a, x.node_id).await?;
        if node.tenant_id != r.tenant_id { return Err(denied()); }
        if node.status != "0" || (node.capacity_limit > 0 && node.used_capacity >= node.capacity_limit) {
            return Err(AppError::Conflict("节点不可用或容量不足".into()));
        }
        let name = site_name_from_domain(&r.fqdn)?;
        let origin = normalize_origin_url(&x.origin_url)?;
        let path = normalize_proxy_path(x.proxy_path.as_deref().unwrap_or("/"))?;
        let host = normalize_proxy_host_header(x.proxy_host_header.as_deref().unwrap_or("$host"))?;
        let timeout = x.proxy_timeout_seconds.unwrap_or(60);
        let config = build_nginx_proxy_config(&origin, &path, &host, timeout)?;
        self.check_origin(&origin).await?;
        let id = self.repo.create_proxy_site(a, CreateProxySiteCmd {
            mapping_no: format!("PXY{}", Uuid::new_v4().simple()), record_id: r.id, user_id: r.user_id,
            tenant_id: r.tenant_id, node_id: node.id, site_name: name.clone(), access_domain: name.clone(),
            origin_url: origin, proxy_path: path, proxy_host_header: host, proxy_timeout_seconds: timeout,
            cache_enabled: x.cache_enabled.unwrap_or(0), ssl_enabled: x.ssl_enabled.unwrap_or(0),
            force_https: x.force_https.unwrap_or(0), rewrite_config_path: rewrite_config_path(&name)?,
            proxy_config: config, remark: x.remark, operator: a.user_name.clone(),
        }).await?;
        self.repo.refresh_node_used_capacity(node.id).await?;
        self.apply(a, id, "PROVISION").await
    }

    async fn remote(&self, s: &ProxySiteRecord, action: &str, bt_id: &mut Option<i64>) -> AppResult<()> {
        let name = site_name_from_domain(&s.access_domain)?;
        if name != s.site_name { return Err(bad()); }
        let root = site_root_path(&name)?;
        let provisioning = matches!(action, "PROVISION" | "RETRY");
        if s.bt_site_id.is_none() && action == "DELETE" { return Ok(()); }
        let sites = self.panel.list_sites(1, 20, &name).await.map_err(|_| panel_error())?;
        let mut need_create = s.bt_site_id.is_none();
        if let Some(id) = s.bt_site_id {
            let matched = sites.iter().any(|v| v.id == id && v.name == name && v.path.trim_end_matches('/') == root);
            if matched {
                if !provisioning {
                    let response = if action == "RESUME" { self.panel.start_site(id, &name).await }
                        else { self.panel.stop_site(id, &name).await };
                    return checked(response.map_err(|_| panel_error())?);
                }
                checked(self.panel.start_site(id, &name).await.map_err(|_| panel_error())?)?;
            } else if sites.iter().any(|v| v.id == id) {
                return Err(panel_error());
            } else if action == "PROVISION" && !sites.iter().any(|v| v.name.eq_ignore_ascii_case(&name)) {
                // Verify the bound BT site ID does not exist under a renamed domain before recreating.
                let all = self.panel.list_sites(1, 100, "").await.map_err(|_| panel_error())?;
                if all.len() >= 100 || all.iter().any(|v| v.id == id || v.name.eq_ignore_ascii_case(&name)) {
                    return Err(panel_error());
                }
                *bt_id = None;
                need_create = true;
            } else {
                return Err(panel_error());
            }
        } else if sites.iter().any(|v| v.name.eq_ignore_ascii_case(&name)) {
            return Err(AppError::Conflict("宝塔面板已存在同名站点且未绑定归属，拒绝覆盖配置".into()));
        } else if !provisioning {
            return Err(panel_error());
        }

        let config = build_nginx_proxy_config(&s.origin_url, &s.proxy_path, &s.proxy_host_header, s.proxy_timeout_seconds)?;
        if need_create {
            let response = self.panel.add_site(&name, &root, "00", "RustDNS").await.map_err(|_| panel_error())?;
            let created = ["siteId", "id"].iter().filter_map(|key| response.body.get(*key))
                .find_map(|v| v.as_i64().or_else(|| v.as_str()?.parse().ok()).filter(|id| *id > 0));
            checked(response)?;
            *bt_id = Some(match created {
                Some(id) => id,
                None => self.panel.list_sites(1, 20, &name).await.map_err(|_| panel_error())?.into_iter()
                    .find(|v| v.id > 0 && v.name == name && v.path.trim_end_matches('/') == root)
                    .ok_or_else(panel_error)?.id,
            });
        }
        checked(self.panel.save_file_body(&rewrite_config_path(&name)?, &config).await.map_err(|_| panel_error())?)?;
        checked(self.panel.reload_nginx().await.map_err(|_| panel_error())?)
    }

    async fn apply(&self, a: &AuthContext, id: i64, action: &str) -> AppResult<ProxySiteRecord> {
        let site = self.site(a, id).await?;
        let node = self.node(a, site.node_id).await?;
        if site.tenant_id != node.tenant_id { return Err(denied()); }
        let enabled = self.panel_enabled().await?;
        if matches!(action, "PROVISION" | "RETRY" | "RESUME") {
            if node.status != "0" { return Err(AppError::Conflict("节点不可用".into())); }
            self.read.get_admin_record(a, site.record_id).await?.filter(|r| r.id == site.record_id
                && r.del_flag == "0" && r.tenant_id == site.tenant_id && r.user_id == site.user_id
                && r.fqdn.eq_ignore_ascii_case(&site.access_domain)).ok_or_else(missing)?;
            if action != "PROVISION" { self.check_origin(&site.origin_url).await?; }
        }
        let mut bt_id = site.bt_site_id;
        let result = if enabled { self.remote(&site, action, &mut bt_id).await } else { Ok(()) };
        let ok = result.is_ok();
        let state = if !ok { "FAILED" } else if action == "PAUSE" { "PAUSED" }
            else if action == "DELETE" { "DELETED" } else if enabled { "ACTIVE" } else { "PLANNED" };
        let message = if enabled { state } else { "LOCAL_ONLY" };
        let log_id = self.log(a, &node, Some(&site), action, ok, message).await?;
        self.repo.update_proxy_site_state(UpdateProxySiteStateCmd {
            site_id: id, bt_site_id: bt_id, status: state.into(),
            bind_status: if !enabled { "PLANNED" } else if bt_id.is_some() { "BOUND" } else { "FAILED" }.into(),
            proxy_status: message.into(), last_action: action.into(), last_success: i32::from(ok),
            last_message: message.into(), last_operation_id: Some(log_id), operator: a.user_name.clone(),
        }).await?;
        result?;
        if action == "DELETE" {
            self.repo.delete_proxy_site(a, id).await?;
            self.repo.refresh_node_used_capacity(node.id).await?;
            return Ok(site);
        }
        self.site(a, id).await
    }

    pub async fn retry(&self, a: &AuthContext, id: i64) -> AppResult<ProxySiteRecord> {
        platform(a)?;
        require(a, "dnsr1:proxy:site:retry")?;
        self.apply(a, id, "RETRY").await
    }

    pub async fn pause(&self, a: &AuthContext, id: i64) -> AppResult<ProxySiteRecord> {
        platform(a)?;
        require(a, "dnsr1:proxy:site:pause")?;
        self.apply(a, id, "PAUSE").await
    }

    pub async fn resume(&self, a: &AuthContext, id: i64) -> AppResult<ProxySiteRecord> {
        platform(a)?;
        require(a, "dnsr1:proxy:site:resume")?;
        self.apply(a, id, "RESUME").await
    }

    pub async fn delete(&self, a: &AuthContext, id: i64) -> AppResult<ProxySiteRecord> {
        platform(a)?;
        require(a, "dnsr1:proxy:site:remove")?;
        self.apply(a, id, "DELETE").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_is_a_bounded_allowlisted_object() {
        assert!(validate_config(r#"{"region":"cn","note":"n","timeout":5,"tags":["edge"]}"#).is_ok());
        for raw in [
            "[]", "null", "{", r#"{"tags":[{"secret":"x"}]}"#, r#"{"unknown":0}"#,
            r#"{"region":123}"#, r#"{"timeout":0}"#, r#"{"timeout":3601}"#,
            r#"{"timeout":"5"}"#, r#"{"tags":[""]}"#, r#"{"note":"line1\nline2"}"#,
        ] {
            assert!(validate_config(raw).is_err(), "{raw}");
        }
        for key in ["key","secret","token","password","auth","cookie","credential"] {
            assert!(validate_config(&serde_json::json!({key: "x"}).to_string()).is_err());
        }
        assert!(validate_config(&serde_json::json!({"note":"文".repeat(700)}).to_string()).is_err());
    }
}
