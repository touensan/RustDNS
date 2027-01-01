use super::*;

fn request() -> AggregateDnsRecordReq {
    AggregateDnsRecordReq {
        domain_id: "7".into(), record_id: None, host_record: "www".into(), record_type: "A".into(),
        record_line: "default".into(), record_value: "192.0.2.1".into(), status: None,
        ttl: Some(600), provider_code: Some("CloudFlare".into()),
    }
}

#[test]
fn legacy_signatures() {
    assert_eq!(aggregate::signature("42", "1700000000", "secret"), "1b8990a36d67e28e56f009a938c99e45");
    assert_eq!(panel::signature("1700000000", "secret"), "a9928977fac385df0305b03f9d039e65");
}

#[test]
fn provider_lines() {
    let mut r = request();
    for code in ["cloudflare", "CF", "DNSPod", "dnspod_intl"] {
        r.provider_code = Some(code.into());
        assert_eq!(aggregate::line(&r), "0");
    }
    r.provider_code = None;
    assert_eq!(aggregate::line(&r), "default");
    r.provider_code = Some("dnspod".into());
    r.record_line = "custom".into();
    assert_eq!(aggregate::line(&r), "custom");
}

#[test]
fn upstream_addresses() {
    for raw in ["ftp://host", "file:///test", "https://user:pass@host", "http://@host",
        "https://host?key=value", "http://host#frag", "http:///host", "https://host\n"] {
        assert!(base_url(raw).is_err());
    }
    for raw in ["https://example.org/api", "http://127.0.0.1:8080/", "https://[::1]:443"] {
        assert!(base_url(raw).is_ok());
    }
}

const FILE: &str = "/www/server/panel/vhost/rewrite/nginx/example.org.conf";

#[test]
fn rewrite_guard() {
    assert!(panel::check_path(FILE).is_ok());
    assert!(panel::check_path("/etc/example.org.conf").is_err());
    for tail in ["../example.org.conf","a..b.conf","a/b.conf","a.org.conf\0","a.org\n.conf",
        "-a.org.conf","a-.org.conf","a%2fb.org.conf","a.org.conf.bak","*.org.conf","127.0.0.1.conf"] {
        assert!(panel::check_path(&format!("/www/server/panel/vhost/rewrite/nginx/{tail}")).is_err());
    }
}

#[tokio::test]
async fn mock_dns_persists_ambiguous_success_and_faults_across_clones() {
    let dns = MockAggregateDnsClient::new();
    let other = dns.clone();
    dns.fail_next();
    dns.timeout_next();
    let mut req = request();
    assert!(other.create_record(&req).await.is_err());
    assert!(other.create_record(&req).await.unwrap_err().to_string().contains("timeout"));
    assert_eq!(dns.calls(), vec!["create_record","create_record"]);
    dns.duplicate_next_create();
    dns.omit_record_id_once();
    assert!(other.create_record(&req).await.unwrap().record_id.is_none());
    let p = dns.list_records("7", Some("www"), 1, 1).await.unwrap();
    assert_eq!((p.total, p.rows.len()), (2,1));
    let id = &p.rows[0].record_id;
    req.record_id = Some(id.clone());
    req.record_value = "192.0.2.2".into();
    dns.update_record(&req).await.unwrap();
    dns.update_record_status("7", id, "0").await.unwrap();
    let p = other.list_records("7", None, 1, 1).await.unwrap();
    assert_eq!(p.rows[0].value, req.record_value);
    assert_eq!(p.rows[0].status.as_deref(), Some("0"));
    other.delete_record("7", id).await.unwrap();
    assert_eq!(dns.list_records("7", None, 0, 10).await.unwrap().total, 1);
    assert_eq!(dns.list_records("8", None, 0, 10).await.unwrap().total, 0);
    assert!(dns.create_record(&request()).await.unwrap().record_id.is_some());
}

#[tokio::test]
async fn mock_panel_state_and_guard() {
    let bt = MockBtPanelClient::new();
    bt.timeout_next();
    assert!(bt.reload_nginx().await.is_err());
    bt.fail_next();
    assert!(bt.get_network_status().await.is_err());
    bt.add_site("example.org", "/www/example", "00", "").await.unwrap();
    bt.add_domain(1, "example.org", "www.example.org").await.unwrap();
    bt.stop_site(1, "example.org").await.unwrap();
    assert_eq!(bt.list_sites(1, 10, "example").await.unwrap()[0].status, "0");
    bt.start_site(1, "example.org").await.unwrap();
    bt.save_file_body(FILE, "test").await.unwrap();
    assert_eq!(bt.get_file_body(FILE).await.unwrap().body["data"], "test");
    bt.clear_calls();
    assert!(bt.save_file_body("/etc/passwd", "").await.is_err());
    assert!(bt.get_file_body("../file").await.is_err());
    assert!(bt.calls().is_empty());
}

struct Local(String);

#[async_trait]
impl IntegrationConfigSource for Local {
    async fn aggregate_dns_config(&self) -> AppResult<AggregateDnsConfig> {
        Ok(AggregateDnsConfig { base_url: self.0.clone(), enabled: true, uid: "42".into(),
            secret_key: "test-secret".into(), connect_timeout_secs: 1, read_timeout_secs: 1 })
    }
    async fn bt_panel_config(&self) -> AppResult<BtPanelConfig> { Ok(Default::default()) }
    async fn external_calls_paused(&self) -> AppResult<bool> { Ok(false) }
}

#[tokio::test]
async fn only_reads_replay_timeouts_and_business_errors_are_redacted() {
    use axum::{Json, Router, routing::post};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let router = Router::new().route("/api/domain", post(move || {
        let n = counter.fetch_add(1, Ordering::SeqCst);
        async move {
            if n == 0 { tokio::time::sleep(Duration::from_secs(3)).await; }
            Json(serde_json::json!({"code":0,"data":[{"id":7,"name":"example.org"}]}))
        }
    }));
    let counter = calls.clone();
    let router = router.route("/api/record/add/7", post(move || {
        counter.fetch_add(1, Ordering::SeqCst);
        async {
            tokio::time::sleep(Duration::from_secs(3)).await;
            Json(serde_json::json!({"code":0}))
        }
    })).route("/api/domain/7", post(|| async {
        Json(serde_json::json!({"code":1,"msg":"test-secret"}))
    }));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", socket.local_addr().unwrap());
    let task = tokio::spawn(async move { axum::serve(socket, router).await.unwrap() });
    let dns = HttpAggregateDnsClient::new(Arc::new(Local(base))).unwrap();
    assert_eq!(dns.list_domains(0, 5, &BTreeMap::new()).await.unwrap()[0].id, "7");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(dns.create_record(&request()).await.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    assert!(!dns.get_domain("7").await.unwrap_err().to_string().contains("test-secret"));
    task.abort();
}

#[test]
fn record_page_requires_valid_total() {
    use serde_json::json;
    let mut body = json!({"rows":[{"id":"1","name":"www","type":"A","value":"192.0.2.1"}]});
    assert!(!aggregate::record_page(&body).unwrap().total_known);
    for invalid in [json!(-1), json!(1.5), json!(true), json!("bad"), Value::Null] {
        body["total"] = invalid;
        let page = aggregate::record_page(&body).unwrap();
        assert!(!page.total_known);
        assert_eq!(page.total, 1);
    }
    body["total"] = json!(3);
    body["data"] = json!({"count": 7});
    assert!(!aggregate::record_page(&body).unwrap().total_known);
    body["total"] = json!(7);
    let page = aggregate::record_page(&body).unwrap();
    assert!(page.total_known);
    assert_eq!(page.total, 7);
}

#[tokio::test]
async fn mock_omits_total_once() {
    let dns = MockAggregateDnsClient::new();
    dns.omit_total_once();
    assert!(!dns.list_records("7", None, 0, 10).await.unwrap().total_known);
    assert!(dns.list_records("7", None, 0, 10).await.unwrap().total_known);
}

#[test]
fn panel_mutations_require_acknowledgement() {
    use serde_json::json;
    for body in [
        json!({}), json!({"success":true}), json!({"code":200}), json!({"status":false,"code":0}),
        json!({"status":true,"siteStatus":false}), json!({"status":true,"siteStatus":0}),
        json!({"status":true,"siteStatus":"0"}), json!({"status":true,"siteStatus":"false"}),
        json!({"status":true,"siteStatus":"FALSE"}), json!({"status":true,"success":"0"}),
    ] {
        assert!(!panel::response_success(&body, false), "{body}");
    }
    assert!(!panel::response_success(&json!({"data":[],"siteStatus":0}), true));
    for body in [json!({"status":true}), json!({"status":1}), json!({"code":0}), json!({"status":true,"siteStatus":true})] {
        assert!(panel::response_success(&body, false), "{body}");
    }
    assert!(panel::response_success(&json!({"data":[]}), true));
}

#[tokio::test]
async fn create_record_fenced_runs_hook_strictly_after_presend_and_before_http() {
    use axum::{Json, Router, routing::post};
    use std::sync::{Mutex, atomic::{AtomicBool, AtomicUsize, Ordering}};

    struct ToggleConfig {
        base_url: String,
        paused: AtomicBool,
        fail_cfg: AtomicBool,
        enabled: AtomicBool,
    }
    #[async_trait]
    impl IntegrationConfigSource for ToggleConfig {
        async fn aggregate_dns_config(&self) -> AppResult<AggregateDnsConfig> {
            if self.fail_cfg.load(Ordering::SeqCst) {
                return Err(AppError::Database("cfg read failed".into()));
            }
            Ok(AggregateDnsConfig {
                base_url: self.base_url.clone(), enabled: self.enabled.load(Ordering::SeqCst),
                uid: "42".into(), secret_key: "secret".into(), connect_timeout_secs: 1, read_timeout_secs: 2,
            })
        }
        async fn bt_panel_config(&self) -> AppResult<BtPanelConfig> { Ok(Default::default()) }
        async fn external_calls_paused(&self) -> AppResult<bool> {
            Ok(self.paused.load(Ordering::SeqCst))
        }
    }

    let events = Arc::new(Mutex::new(Vec::<&'static str>::new()));
    let ev_http = events.clone();
    let router = Router::new().route("/api/record/add/7", post(move || {
        let ev = ev_http.clone();
        async move {
            ev.lock().unwrap().push("http");
            Json(serde_json::json!({"code":0,"data":{"RecordId":"99"}}))
        }
    }));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", socket.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(socket, router).await.unwrap() });

    let cfg = Arc::new(ToggleConfig {
        base_url: base, paused: AtomicBool::new(true), fail_cfg: AtomicBool::new(false), enabled: AtomicBool::new(true),
    });
    let dns = HttpAggregateDnsClient::new(cfg.clone()).unwrap();
    let hook_hits = Arc::new(AtomicUsize::new(0));

    // 1. Paused -> hook never invoked, HTTP never sent.
    let h = hook_hits.clone();
    assert!(dns.create_record_fenced(&request(), Box::new(move || Box::pin(async move {
        h.fetch_add(1, Ordering::SeqCst); Ok(())
    }))).await.is_err());

    // 2. Config DB read fails -> hook never invoked, HTTP never sent.
    cfg.paused.store(false, Ordering::SeqCst);
    cfg.fail_cfg.store(true, Ordering::SeqCst);
    let h = hook_hits.clone();
    assert!(dns.create_record_fenced(&request(), Box::new(move || Box::pin(async move {
        h.fetch_add(1, Ordering::SeqCst); Ok(())
    }))).await.is_err());

    // 3. Invalid domain_id -> hook never invoked, HTTP never sent.
    cfg.fail_cfg.store(false, Ordering::SeqCst);
    let mut bad_req = request();
    bad_req.domain_id = "../evil".into();
    let h = hook_hits.clone();
    assert!(dns.create_record_fenced(&bad_req, Box::new(move || Box::pin(async move {
        h.fetch_add(1, Ordering::SeqCst); Ok(())
    }))).await.is_err());
    assert_eq!(hook_hits.load(Ordering::SeqCst), 0);
    assert!(events.lock().unwrap().is_empty());

    // 4. Hook fails -> HTTP never sent.
    assert!(dns.create_record_fenced(&request(), Box::new(|| Box::pin(async {
        Err(AppError::Conflict("fence lost".into()))
    }))).await.is_err());
    assert!(events.lock().unwrap().is_empty());

    // 5. All pre-send checks & hook succeed -> hook strictly precedes HTTP send.
    let ev_hook = events.clone();
    let res = dns.create_record_fenced(&request(), Box::new(move || Box::pin(async move {
        ev_hook.lock().unwrap().push("hook");
        Ok(())
    }))).await.unwrap();
    assert_eq!(res.record_id.as_deref(), Some("99"));
    assert_eq!(*events.lock().unwrap(), vec!["hook", "http"]);
    server.abort();
}
