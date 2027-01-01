use super::*;

pub(super) fn signature(time: &str, key: &str) -> String {
    digest(&format!("{time}{}", digest(key)))
}

pub(super) fn check_path(path: &str) -> AppResult<()> {
    let name = path.strip_prefix("/www/server/panel/vhost/rewrite/nginx/")
        .and_then(|s| s.strip_suffix(".conf")).unwrap_or("");
    if name.len() > 253 || !name.contains('.') || name.parse::<std::net::IpAddr>().is_ok()
        || name.split('.').any(|label| label.is_empty() || label.len() > 63
            || label.starts_with('-') || label.ends_with('-')
            || !label.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')) {
        return Err(AppError::BadRequest("无效的站点重写配置路径".into()));
    }
    Ok(())
}

pub(super) fn response_success(body: &Value, read: bool) -> bool {
    let falsy = |key| text(body, &[key]).is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("false"));
    if falsy("siteStatus") || falsy("success") {
        return false;
    }
    if read {
        return !matches!(text(body, &["status"]).as_deref(), Some("false" | "0"))
            && text(body, &["code"]).is_none_or(|code| code == "0" || code == "200");
    }
    let status_ok = body["status"] == true || body["status"].as_i64() == Some(1);
    let code_ok = body["code"].as_i64() == Some(0);
    (status_ok || code_ok)
        && (body.get("status").is_none() || status_ok)
        && (body.get("code").is_none() || code_ok)
}

#[derive(Clone)]
pub struct HttpBtPanelClient {
    config: Arc<dyn IntegrationConfigSource>,
}

impl HttpBtPanelClient {
    pub fn new(config: Arc<dyn IntegrationConfigSource>) -> AppResult<Self> {
        Ok(Self { config })
    }

    async fn post(&self, route: &str, fields: &[(&str, &str)]) -> AppResult<BtPanelResponse> {
        let c = self.config.bt_panel_config().await?;
        if !c.is_ready() || self.config.external_calls_paused().await? { return Err(unavailable()) }
        let base = base_url(&c.base_url)?;
        let url = format!("{}{}", base.as_str().trim_end_matches('/'), route);
        let time = chrono::Utc::now().timestamp().to_string();
        let token = signature(&time, &c.api_key);
        let mut form = fields.to_vec();
        form.push(("request_time", &time));
        form.push(("request_token", &token));
        let res = client(c.connect_timeout_secs, c.read_timeout_secs)?
            .post(url).form(&form).send().await.map_err(transport)?;
        let status_code = res.status().as_u16();
        if !res.status().is_success() { return Err(unavailable()) }
        let body: Value = res.json().await.map_err(transport)?;
        if !body.is_object() { return Err(invalid_response()) }
        let read = matches!(route, "/system?action=GetNetWork" | "/data?action=getData&table=sites" | "/files?action=GetFileBody");
        let success = response_success(&body, read);
        let message = if success { "OK" } else { "面板操作失败" }.into();
        Ok(BtPanelResponse { status_code, success, message, body })
    }
}

#[async_trait]
impl BtPanelClient for HttpBtPanelClient {
    async fn config_status(&self) -> AdapterConfigStatus {
        let Ok(c) = self.config.bt_panel_config().await else { return config_failure("btPanel") };
        status("btPanel", c.enabled, c.is_ready(), &c.base_url)
    }

    async fn get_network_status(&self) -> AppResult<BtPanelResponse> {
        self.post("/system?action=GetNetWork", &[]).await
    }

    async fn list_sites(&self, page: u32, limit: u32, search: &str) -> AppResult<Vec<BtSiteSummary>> {
        let res = self.post("/data?action=getData&table=sites", &[
            ("p", &page.to_string()), ("limit", &limit.to_string()), ("search", search),
        ]).await?;
        if !res.success { return Err(unavailable()) }
        rows(&res.body)?.iter().map(|v| Ok(BtSiteSummary {
            id: text(v, &["id"]).and_then(|n| n.parse().ok()).ok_or_else(invalid_response)?,
            name: text(v, &["name"]).ok_or_else(invalid_response)?,
            path: text(v, &["path"]).unwrap_or_default(),
            status: text(v, &["status"]).unwrap_or_default(),
        })).collect()
    }

    async fn add_site(&self, domain: &str, site_path: &str, php_version: &str, remark: &str) -> AppResult<BtPanelResponse> {
        let webname = serde_json::json!({"domain": domain, "domainlist": [], "count": 0}).to_string();
        self.post("/site?action=AddSite", &[
            ("webname", &webname), ("path", site_path), ("type", "PHP"), ("type_id", "0"),
            ("version", php_version), ("port", "80"), ("ps", remark), ("ftp", "false"), ("sql", "false"),
        ]).await
    }

    async fn add_domain(&self, site_id: i64, site_name: &str, domain: &str) -> AppResult<BtPanelResponse> {
        self.post("/site?action=AddDomain", &[("id", &site_id.to_string()), ("webname", site_name), ("domain", domain)]).await
    }

    async fn get_file_body(&self, path: &str) -> AppResult<BtPanelResponse> {
        check_path(path)?;
        self.post("/files?action=GetFileBody", &[("path", path)]).await
    }

    async fn save_file_body(&self, path: &str, data: &str) -> AppResult<BtPanelResponse> {
        check_path(path)?;
        self.post("/files?action=SaveFileBody", &[("path", path), ("data", data), ("encoding", "utf-8")]).await
    }

    async fn reload_nginx(&self) -> AppResult<BtPanelResponse> {
        self.post("/system?action=ServiceAdmin", &[("name", "nginx"), ("type", "reload")]).await
    }

    async fn start_site(&self, site_id: i64, site_name: &str) -> AppResult<BtPanelResponse> {
        self.post("/site?action=SiteStart", &[("id", &site_id.to_string()), ("name", site_name)]).await
    }

    async fn stop_site(&self, site_id: i64, site_name: &str) -> AppResult<BtPanelResponse> {
        self.post("/site?action=SiteStop", &[("id", &site_id.to_string()), ("name", site_name)]).await
    }
}
