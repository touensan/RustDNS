#![forbid(unsafe_code)]

use axum::{Router, body::{Body, to_bytes}, http::{Request, header}};
use rustdns_auth::AuthService;
use rustdns_core::*;
use rustdns_http::{AppState, build_router};
use serde_json::{Value, json};
use std::{fs, path::PathBuf, sync::{Arc, atomic::Ordering::Relaxed}};
use tower::ServiceExt;

mod support;
use support::Memory;
include!("support/fixture.rs");

impl Fixture {
    async fn platform_login(&self) -> String {
        self.repo.platform.store(true, Relaxed);
        self.login().await
    }

    async fn open(&self, method: &str, path: &str, key: &str, body: Value) -> Value {
        let req = Request::builder().method(method).uri(format!("/open-api/v1/{path}"))
            .header("X-API-Key", key).header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())).unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status().as_u16(), 200);
        serde_json::from_slice(&to_bytes(res.into_body(), 1024*1024).await.unwrap()).unwrap()
    }

    async fn send(&self, method: &str, path: &str, auth: &str, body: Value) -> Value {
        self.json(method, path, auth, &body.to_string(), 200).await
    }
}

#[tokio::test]
async fn all_open_methods_require_header_even_with_empty_body() {
    let f = Fixture::new();
    for (method, path) in [
        ("GET","balance"), ("GET","domains"), ("GET","domains/1/plans"), ("GET","record-types"),
        ("GET","records"), ("GET","records/1"), ("POST","records"), ("PUT","records/1"),
        ("DELETE","records/1"), ("POST","records/1/renew"),
    ] {
        let r = f.json(method, &format!("/open-api/v1/{path}"), "", "", 200).await;
        assert_eq!(r["code"], 401, "{method} {path}");
    }
    assert_eq!(f.get("/prod-api/open-api/v1/balance","").await["code"], 401);
    assert_eq!(f.get("/api/domain_name/api/domain_name/typelist","").await["data"], json!(["A"]));
    assert_eq!(f.get("/dnsr1/public/domains","").await["data"]["total"], 0);
}

#[tokio::test]
async fn forbidden_extensions_are_json_404_on_both_mounts() {
    let f = Fixture::new();
    for prefix in ["", "/prod-api"] {
        for tail in ["records/1/ssl","admin/records/1/ssl","admin/records/1/risk-detection"] {
            let path = format!("{prefix}/dnsr1/domain/{tail}");
            assert_eq!(f.json("PUT",&path,"","{}",404).await["code"],404);
        }
        for (method, tail) in [("PUT","review-enabled"),("GET","manual-policy"),("POST","manual-policy")] {
            let path = format!("{prefix}/dnsr1/domain/admin/records/1/{tail}");
            assert_eq!(f.json(method, &path, "", "", 404).await["code"], 404);
        }
    }
}

#[tokio::test]
async fn users_have_no_certificate_routes() {
    let f = Fixture::new();
    let token = f.login().await;
    for prefix in ["", "/prod-api"] {
        for suffix in ["ssl", "certificate"] {
            let path = format!("{prefix}/dnsr1/domain/records/1/{suffix}");
            for method in ["GET", "PUT", "POST"] {
                assert_eq!(f.json(method, &path, &token, "{}", 404).await["code"], 404);
            }
        }
    }
}

#[tokio::test]
async fn owner_and_tenant_checks_precede_mutations() {
    let f = Fixture::new();
    let token = f.login().await;
    for id in [2,3,4] {
        for (method, suffix) in [("PUT",""),("DELETE",""),("POST","/pause"),("POST","/resume"),
            ("POST","/renew")] {
            let path = format!("/dnsr1/domain/records/{id}{suffix}");
            assert_eq!(f.json(method,&path,&token,"{}",200).await["code"],404,"{path}");
        }
    }
    for path in ["/dnsr1/domain/admin/plans/list","/dnsr1/domain/admin/record-types/list",
        "/dnsr1/domain/admin/domain-tags/list","/dnsr1/domain/admin/discount-templates/list"] {
        assert_eq!(f.get(path,&token).await["code"],403);
    }
}

#[tokio::test]
async fn dns_enforces_identity_limits_and_decimal_floor() {
    let f = Fixture::new();
    let token = f.login().await;
    let path = "/dnsr1/domain/records";
    let x = json!({"domainId":1,"planId":5,"hostRecord":"Demo","recordType":"a","recordValue":"192.0.2.1"});
    for (field, value, code) in [
        ("tenantId",json!(8),403), ("userId",json!(3),403), ("domainId",json!(8),404),
        ("domainId",json!(9),403), ("hostRecord",json!("ADMIN"),403), ("hostRecord",json!("@"),400),
        ("recordType",json!("TXT"),400), ("recordValue",json!("::1"),400), ("ttl",json!(59),400),
        ("planId",json!(999),400),
    ] {
        let mut bad = x.clone();
        bad[field] = value;
        assert_eq!(f.send("POST",path,&token,bad).await["code"],code,"{field}");
    }
    assert_eq!(f.send("POST",path,&token,x.clone()).await["code"],200);
    assert_eq!(f.send("POST",path,&token,x).await["code"],403);
    let writes = f.repo.creates.lock().unwrap();
    assert_eq!(writes.len(),1);
    let cmd = &writes[0];
    assert_eq!(cmd.charge_points, rust_decimal::Decimal::from(6));
    assert_eq!(cmd.fqdn,"demo.example.org");
    assert_eq!(cmd.ttl,600);
    assert!(cmd.record_no.starts_with("DNS"));
    assert!(cmd.ledger_no.as_ref().unwrap().starts_with("LDG"));
    assert!(cmd.enqueue_sync && cmd.check_member_limits);
}

#[tokio::test]
async fn independent_key_once_only_scope_update_and_revoke() {
    let f = Fixture::new();
    let jwt = f.login().await;
    let path = "/dnsr1/api-keys";
    for body in [json!({"name":"x","scopes":[]}),json!({"name":"x","scopes":["admin"]}),
        json!({"name":"","scopes":["create"]}), json!({"name":"x","scopes":["create"],"domainIds":[0]})] {
        assert_eq!(f.send("POST",path,&jwt,body).await["code"],400);
    }
    let created = f.send("POST",path,&jwt,json!({"name":"read","scopes":["dnsRead","dnsRead"],
        "domainIds":[1,1],"recordIds":[1]})).await;
    let token = created["data"]["token"].as_str().unwrap();
    assert!(token.starts_with("dnsr1_") && token.len() == 70);
    let listed = f.get(path,&jwt).await;
    assert!(!listed.to_string().contains(token));
    assert!(!listed.to_string().contains("keyHash"));
    assert_eq!(listed["data"][0]["scopes"],json!(["dnsRead"]));
    assert_eq!(listed["data"][0]["domainIds"],json!([1]));
    assert_eq!(f.open("GET","records/1",token,json!({})).await["data"]["status"],"enabled");
    assert_eq!(f.open("GET","records/2",token,json!({})).await["code"],403);
    assert_eq!(f.open("GET","domains/2/plans",token,json!({})).await["code"],403);
    assert_eq!(f.open("DELETE","records/1",token,json!({})).await["code"],403);
    assert_eq!(f.send("PUT","/dnsr1/api-keys/1",&jwt,
        json!({"name":"limited","scopes":["create","dnsRead"],"domainIds":[]})).await["code"],200);
    assert_eq!(f.open("POST","records",token,json!({"domainId":1})).await["code"],403);
    assert_eq!(f.open("GET","records",token,json!({})).await["data"],json!([]));
    assert_eq!(f.json("DELETE","/dnsr1/api-keys/1",&jwt,"",200).await["code"],200);
    assert_eq!(f.open("GET","balance",token,json!({})).await["code"],401);
    assert!(f.repo.access.lock().unwrap().iter().all(|l|
        !format!("{l:?}").contains(token) && l.request_summary.chars().count() <= 1000));
}

#[tokio::test]
async fn legacy_payloads_rotation_and_owner_isolation() {
    let f = Fixture::new();
    let jwt = f.login().await;
    let created = f.json("POST","/dnsr1/api-key",&jwt,"",200).await;
    let token = created["data"]["token"].as_str().unwrap();
    for (suffix,field) in [
        ("user/getuserpoints","points"), ("domain_name/getdomainnamelist","domainName"),
        ("domain_name/getdomainnamesellingpoints","monthsId"), ("domain_name/getdnsrecordlist","recordId"),
        ("domain_name/getbyid","statusCode"), ("domain_name/addanalysis","recordId"),
        ("domain_name/updateanalysis","recordId"), ("domain_name/renewal","orderId"),
        ("domain_name/prohibitionreasons","reason"),
    ] {
        let path = format!("/api/domain_name/api/{suffix}");
        assert_eq!(f.send("POST",&path,"",json!({})).await["code"],401);
        let r = f.send("POST",&path,"",json!({"token":token,"id":"1","domainNameId":1,
            "monthsId":5,"name":"www","type":"A","value":"192.0.2.1"})).await;
        assert_eq!(r["code"],200,"{path}");
        let data = &r["data"];
        let item = if data.is_array() { &data[0] } else { data };
        assert!(item.get(field).is_some(), "{path}");
    }
    for id in [2,3,4] {
        assert_eq!(f.open("GET",&format!("records/{id}"),token,json!({})).await["code"],404);
    }
    let reset = f.json("POST","/dnsr1/api-key/reset",&jwt,"",200).await;
    let new_token = reset["data"]["token"].as_str().unwrap();
    assert_eq!(f.open("GET","balance",token,json!({})).await["code"],401);
    assert_eq!(f.open("GET","balance",new_token,json!({})).await["code"],200);
    assert_eq!(f.json("DELETE","/dnsr1/api-key",&jwt,"",200).await["code"],200);
    assert_eq!(f.open("GET","balance",new_token,json!({})).await["code"],401);
    assert!(f.repo.access.lock().unwrap().iter().all(|l| !l.request_summary.contains(token)));
}

#[tokio::test]
async fn retired_proxy_routes_are_missing() {
    let f = Fixture::new();
    let admin = f.platform_login().await;
    for (method,path) in [("GET","nodes/list"),("POST","nodes/1/check"),("POST","sites/provision"),("GET","logs/list"),("DELETE","sites/1")] {
        f.json(method,&format!("/dnsr1/proxy/admin/{path}"),&admin,"{}",404).await;
    }
}

#[tokio::test]
async fn rate_limit_applies_to_anonymous_requests() {
    let f = Fixture::new();
    for _ in 0..119 {
        assert_eq!(f.get("/open-api/v1/balance","").await["code"],401);
    }
    assert_eq!(f.get("/open-api/v1/balance","").await["code"],429);
}

#[tokio::test]
async fn active_key_limit_and_foreign_key_isolation() {
    let f = Fixture::new();
    let jwt = f.login().await;
    let path = "/dnsr1/api-keys";
    let x = json!({"name":"reader","scopes":["dnsRead"]});
    for _ in 0..20 {
        assert_eq!(f.send("POST",path,&jwt,x.clone()).await["code"],200);
    }
    assert_eq!(f.send("POST",path,&jwt,x.clone()).await["code"],409);
    f.repo.keys.lock().unwrap()[0].tenant_id = 8;
    f.repo.keys.lock().unwrap()[1].user_id = 3;
    assert_eq!(f.get(path,&jwt).await["data"].as_array().unwrap().len(),18);
    for id in [1,2] {
        let p = format!("{path}/{id}");
        assert_eq!(f.send("PUT",&p,&jwt,x.clone()).await["code"],404);
        assert_eq!(f.json("DELETE",&p,&jwt,"",200).await["code"],404);
    }
}

#[tokio::test]
async fn tenant_admin_cannot_control_shared_providers() {
    let f = Fixture::new();
    f.repo.permissions.lock().unwrap().push("*:*:*".into());
    let token = f.login().await;
    let domains = "/dnsr1/domain/admin/domains";
    for action in ["list","sync"] {
        let path = format!("{domains}/aggregate/{action}");
        assert_eq!(f.send("POST",&path,&token,json!({})).await["code"],403);
    }
    for method in ["POST","PUT"] {
        let body = json!({"id":1,"aggregateDomainId":"upstream","domainName":"example.org",
            "priceMode":"FIXED","providerCode":"test"});
        assert_eq!(f.send(method,domains,&token,body).await["code"],403);
    }
}

#[tokio::test]
async fn expired_and_deleting_records_are_guarded_before_writes() {
    let f = Fixture::new();
    f.repo.permissions.lock().unwrap().push("dnsr1:domain:record:pause".into());
    let token = f.login().await;
    for (id, expected) in [(5,400),(6,400),(7,409)] {
        for (method, prefix, suffix) in [("PUT","",""),("POST","","/resume"),("POST","","/pause"),
            ("POST","admin/","/resume")] {
            let path = format!("/dnsr1/domain/{prefix}records/{id}{suffix}");
            assert_eq!(f.send(method,&path,&token,json!({})).await["code"],expected,"{path}");
        }
    }
    assert_eq!(f.send("POST","/dnsr1/domain/records/7/renew",&token,json!({})).await["code"],409);
}

#[tokio::test]
async fn one_private_dns_answer_blocks_provisioning() {
    use rustdns_domain::proxy::{OriginResolver, ProxyService};
    struct MixedAnswers;
    struct EmptyAnswers;
    struct FailingResolver;

    #[async_trait::async_trait]
    impl OriginResolver for MixedAnswers {
        async fn lookup(&self, host: &str, port: u16) -> std::io::Result<Vec<std::net::IpAddr>> {
            assert_eq!((host, port), ("origin.example.org", 8443));
            Ok(vec!["8.8.8.8".parse().unwrap(), "192.168.1.1".parse().unwrap()])
        }
    }

    #[async_trait::async_trait]
    impl OriginResolver for EmptyAnswers {
        async fn lookup(&self, _: &str, _: u16) -> std::io::Result<Vec<std::net::IpAddr>> {
            Ok(vec![])
        }
    }

    #[async_trait::async_trait]
    impl OriginResolver for FailingResolver {
        async fn lookup(&self, _: &str, _: u16) -> std::io::Result<Vec<std::net::IpAddr>> {
            Err(std::io::Error::new(std::io::ErrorKind::NotFound, "nxdomain"))
        }
    }

    let f = Fixture::new();
    let token = f.platform_login().await;
    let auth = f.auth.authenticate(&token).await.unwrap();
    let input = || serde_json::from_value(json!({
        "nodeId":1,"recordId":1,"originUrl":"https://origin.example.org:8443"
    })).unwrap();

    let service = ProxyService::new(f.repo.clone(), f.repo.clone(), f.repo.clone())
        .with_resolver(Arc::new(MixedAnswers));
    assert!(matches!(service.provision(&auth, input()).await,
        Err(AppError::BadRequest(msg)) if msg == "源站解析到内网或受限地址"));

    let service = ProxyService::new(f.repo.clone(), f.repo.clone(), f.repo.clone())
        .with_resolver(Arc::new(EmptyAnswers));
    assert!(matches!(service.provision(&auth, input()).await,
        Err(AppError::BadRequest(msg)) if msg == "源站解析到内网或受限地址"));

    let service = ProxyService::new(f.repo.clone(), f.repo.clone(), f.repo.clone())
        .with_resolver(Arc::new(FailingResolver));
    assert!(matches!(service.provision(&auth, input()).await,
        Err(AppError::BadRequest(msg)) if msg == "源站域名解析失败"));

    assert!(f.repo.site.lock().unwrap().is_none());
}

#[tokio::test]
async fn bound_bt_site_id_renamed_on_panel_fails_closed_without_creating() {
    use rustdns_core::{adapters::*, dns_models::*, repos::ProxyRepo};
    use rustdns_domain::proxy::ProxyService;
    use std::sync::atomic::AtomicBool;

    struct RenamedPanel { add_called: AtomicBool }
    #[async_trait::async_trait]
    impl BtPanelClient for RenamedPanel {
        async fn config_status(&self) -> AdapterConfigStatus {
            AdapterConfigStatus { adapter: "btPanel".into(), enabled: true, ready: true,
                base_url_configured: true, config_error: None, notes: vec![] }
        }
        async fn get_network_status(&self) -> AppResult<BtPanelResponse> { unreachable!() }
        async fn list_sites(&self, _: u32, _: u32, search: &str) -> AppResult<Vec<BtSiteSummary>> {
            let site = BtSiteSummary {
                id: 42, name: "renamed.example.org".into(),
                path: "/www/wwwroot/renamed.example.org".into(), status: "1".into(),
            };
            Ok(if search.is_empty() || site.name.contains(search) { vec![site] } else { vec![] })
        }
        async fn add_site(&self, _: &str, _: &str, _: &str, _: &str) -> AppResult<BtPanelResponse> {
            self.add_called.store(true, Relaxed);
            unreachable!("add_site must never be called when bound id exists under another name")
        }
        async fn add_domain(&self, _: i64, _: &str, _: &str) -> AppResult<BtPanelResponse> { unreachable!() }
        async fn get_file_body(&self, _: &str) -> AppResult<BtPanelResponse> { unreachable!() }
        async fn save_file_body(&self, _: &str, _: &str) -> AppResult<BtPanelResponse> { unreachable!() }
        async fn reload_nginx(&self) -> AppResult<BtPanelResponse> { unreachable!() }
        async fn start_site(&self, _: i64, _: &str) -> AppResult<BtPanelResponse> { unreachable!() }
        async fn stop_site(&self, _: i64, _: &str) -> AppResult<BtPanelResponse> { unreachable!() }
    }

    let f = Fixture::new();
    let token = f.platform_login().await;
    let auth = f.auth.authenticate(&token).await.unwrap();
    let panel = Arc::new(RenamedPanel { add_called: AtomicBool::new(false) });
    let service = ProxyService::new(f.repo.clone(), f.repo.clone(), panel.clone());
    let _ = f.repo.create_proxy_site(&auth, CreateProxySiteCmd {
        mapping_no: "PXY1".into(), record_id: 1, user_id: 2, tenant_id: 7, node_id: 1,
        site_name: "www.example.org".into(), access_domain: "www.example.org".into(),
        origin_url: "https://8.8.8.8".into(), proxy_path: "/".into(),
        proxy_host_header: "$host".into(), proxy_timeout_seconds: 60,
        cache_enabled: 0, ssl_enabled: 0, force_https: 0,
        rewrite_config_path: "/www/server/panel/vhost/rewrite/nginx/www.example.org.conf".into(),
        proxy_config: "location ^~ / { proxy_pass https://8.8.8.8; }".into(),
        remark: None, operator: "alice".into(),
    }).await.unwrap();
    f.repo.site.lock().unwrap().as_mut().unwrap().bt_site_id = Some(42);
    assert!(matches!(service.retry(&auth, 11).await, Err(AppError::ServiceUnavailable(_))));
    assert!(!panel.add_called.load(Relaxed));

    struct CarriedRepo(Arc<Memory>);
    #[async_trait::async_trait]
    impl ProxyRepo for CarriedRepo {
        async fn list_proxy_nodes(&self, a: &AuthContext, q: &ProxyNodeQuery, p: &PageQuery) -> AppResult<(Vec<ProxyNodeRecord>, u64)> { self.0.list_proxy_nodes(a, q, p).await }
        async fn get_proxy_node(&self, a: &AuthContext, id: i64) -> AppResult<Option<ProxyNodeRecord>> { self.0.get_proxy_node(a, id).await }
        async fn create_proxy_node(&self, a: &AuthContext, c: UpsertProxyNodeCmd) -> AppResult<i64> { self.0.create_proxy_node(a, c).await }
        async fn update_proxy_node(&self, a: &AuthContext, c: UpsertProxyNodeCmd) -> AppResult<()> { self.0.update_proxy_node(a, c).await }
        async fn delete_proxy_node(&self, a: &AuthContext, id: i64) -> AppResult<u64> { self.0.delete_proxy_node(a, id).await }
        async fn update_proxy_node_health(&self, id: i64, h: &str, b: &str, m: &str, o: &str) -> AppResult<()> { self.0.update_proxy_node_health(id, h, b, m, o).await }
        async fn list_proxy_sites(&self, a: &AuthContext, q: &ProxySiteQuery, p: &PageQuery) -> AppResult<(Vec<ProxySiteRecord>, u64)> { self.0.list_proxy_sites(a, q, p).await }
        async fn get_proxy_site(&self, a: &AuthContext, id: i64) -> AppResult<Option<ProxySiteRecord>> { self.0.get_proxy_site(a, id).await }
        async fn get_proxy_site_by_record(&self, a: &AuthContext, rid: i64) -> AppResult<Option<ProxySiteRecord>> { self.0.get_proxy_site_by_record(a, rid).await }
        async fn create_proxy_site(&self, a: &AuthContext, c: CreateProxySiteCmd) -> AppResult<i64> {
            let id = self.0.create_proxy_site(a, c).await?;
            self.0.site.lock().unwrap().as_mut().unwrap().bt_site_id = Some(42);
            Ok(id)
        }
        async fn update_proxy_site_state(&self, c: UpdateProxySiteStateCmd) -> AppResult<()> { self.0.update_proxy_site_state(c).await }
        async fn delete_proxy_site(&self, a: &AuthContext, id: i64) -> AppResult<u64> { self.0.delete_proxy_site(a, id).await }
        async fn refresh_node_used_capacity(&self, id: i64) -> AppResult<()> { self.0.refresh_node_used_capacity(id).await }
        async fn insert_proxy_operation_log(&self, c: InsertProxyLogCmd) -> AppResult<i64> { self.0.insert_proxy_operation_log(c).await }
        async fn list_proxy_operation_logs(&self, a: &AuthContext, q: &ProxyLogQuery, p: &PageQuery) -> AppResult<(Vec<ProxyOperationLogRecord>, u64)> { self.0.list_proxy_operation_logs(a, q, p).await }
    }
    *f.repo.site.lock().unwrap() = None;
    let carried = Arc::new(CarriedRepo(f.repo.clone()));
    let service = ProxyService::new(carried, f.repo.clone(), panel.clone());
    let input = serde_json::from_value(json!({
        "nodeId":1,"recordId":1,"originUrl":"https://8.8.8.8"
    })).unwrap();
    assert!(matches!(service.provision(&auth, input).await, Err(AppError::ServiceUnavailable(_))));
    assert!(!panel.add_called.load(Relaxed));
}

#[tokio::test]
async fn risk_endpoint_returns_http_404_when_risk_provider_disabled_even_if_cdn_enabled() {
    use rustdns_core::spi::*;
    struct EnabledCdn;

    #[async_trait::async_trait]
    impl CdnSaasProvider for EnabledCdn {
        fn provider_code(&self) -> &'static str { "test" }
        fn is_enabled(&self) -> bool { true }
        async fn ensure_site(&self, _: CdnEnsureSiteReq) -> Result<CdnSiteBinding, ProviderError> { unreachable!() }
        async fn update_site_status(&self, _: &str, _: bool) -> Result<(), ProviderError> { unreachable!() }
        async fn delete_site(&self, _: &str) -> Result<(), ProviderError> { unreachable!() }
        async fn bind_certificate(&self, _: CdnCertBindReq) -> Result<CdnCertStatus, ProviderError> { unreachable!() }
    }

    let dir = std::env::temp_dir().join(format!("rustdns-risk404-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let config = AppConfig {
        host: "127.0.0.1".into(), port: 0, data_dir: dir.join("data"), public_dir: dir.join("public"),
        trusted_proxies: vec!["127.0.0.1".into()], origin: None, business_timezone: "Asia/Shanghai".into(),
        first_boot: None,
        db: DatabaseConfig { url: None, host: String::new(), port: 0, database: String::new(),
            user: String::new(), password: String::new(), max_connections: 1 },
        jwt: JwtConfig { secret_override: None, expire_minutes: 30, refresh_threshold_minutes: 5,
            max_login_retries: 3, lock_minutes: 1 },
        aggregate_dns: Default::default(), bt_panel: Default::default(), worker: Default::default(),
    };
    config.ensure_data_dirs().unwrap();
    fs::create_dir(&config.public_dir).unwrap();
    let repo = Arc::new(Memory::default());
    let auth = Arc::new(AuthService::new(
        "mock".repeat(16), config.jwt.clone(), repo.clone(), repo.clone(), repo.clone(), repo.clone(),
    ));
    let app = build_router(AppState {
        billing: None,
        config, features: FeatureCapabilities::default(), bootstrap: repo.clone(), auth,
        sessions: repo.clone(), system: repo.clone(), dns_read: repo.clone(), dns_write: repo.clone(),
        api_keys: repo.clone(),  rate_limits: repo.clone(),
        portal_read: repo.clone(), aggregate_dns: repo.clone(), 
        risk_provider: Arc::new(NoopRiskInspectionProvider),
        cdn_provider: Arc::new(EnabledCdn),
    });
    let req = Request::builder().method("PUT")
        .uri("/dnsr1/domain/admin/records/1/risk-detection")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}")).unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status().as_u16(), 404);
    let body: Value = serde_json::from_slice(&to_bytes(res.into_body(), 1024 * 1024).await.unwrap()).unwrap();
    assert_eq!(body["code"], 404);
    let _ = fs::remove_dir_all(dir);
}
