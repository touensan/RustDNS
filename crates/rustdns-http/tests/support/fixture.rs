struct Fixture {
    repo: Arc<Memory>,
    app: Router,
    #[allow(dead_code)]
    auth: Arc<AuthService>,
    dir: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.dir); }
}

impl Fixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("rustdns-http-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let config = AppConfig {
            host: "127.0.0.1".into(), port: 0, data_dir: dir.join("data"), public_dir: dir.join("public"),
            trusted_proxies: vec!["127.0.0.1".into()],
            origin: None, business_timezone: "Asia/Shanghai".into(), first_boot: None,
            db: DatabaseConfig { url: None, host: String::new(), port: 0, database: String::new(),
                user: String::new(), password: String::new(), max_connections: 1 },
            jwt: JwtConfig { secret_override: None, expire_minutes: 30, refresh_threshold_minutes: 5,
                max_login_retries: 3, lock_minutes: 1 },
            aggregate_dns: Default::default(),
            bt_panel: Default::default(),
            worker: Default::default(),
        };
        config.ensure_data_dirs().unwrap();
        fs::create_dir(&config.public_dir).unwrap();
        fs::write(config.public_dir.join("index.html"), "SPA").unwrap();
        fs::write(config.data_dir.join("secrets/jwt.key"), "private").unwrap();
        let repo = Arc::new(Memory::default());
        repo.ready.store(true, Relaxed);
        repo.permissions.lock().unwrap().push("read".into());
        let auth = Arc::new(AuthService::new("mock".repeat(16), config.jwt.clone(), repo.clone(),
            repo.clone(), repo.clone(), repo.clone()));
        let app = build_router(AppState {
        billing: None,
            config, features: FeatureCapabilities::default(), bootstrap: repo.clone(), auth: auth.clone(),
            sessions: repo.clone(), system: repo.clone(), dns_read: repo.clone(), dns_write: repo.clone(),
            api_keys: repo.clone(),  rate_limits: repo.clone(),
            portal_read: repo.clone(), aggregate_dns: repo.clone(), 
            risk_provider: Arc::new(NoopRiskInspectionProvider), cdn_provider: Arc::new(NoopCdnSaasProvider),
        });
        Self { repo, app, auth, dir }
    }

    async fn request(&self, method: &str, path: &str, token: &str, body: &str) -> (u16,String,Vec<u8>) {
        let request = Request::builder().method(method).uri(path)
            .header(header::ACCEPT,"text/html").header(header::ACCEPT_ENCODING,"gzip")
            .header(header::CONTENT_TYPE,"application/json").header(header::AUTHORIZATION,token)
            .body(Body::from(body.to_owned())).unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let mime = response.headers()[header::CONTENT_TYPE].to_str().unwrap().to_string();
        let bytes = to_bytes(response.into_body(), 1024*1024).await.unwrap();
        (status,mime,bytes.to_vec())
    }

    async fn json(&self, method: &str, path: &str, token: &str, body: &str, expected: u16) -> Value {
        let (status,mime,bytes) = self.request(method,path,token,body).await;
        assert_eq!(status,expected,"{path}");
        assert_eq!(mime,"application/json","{path}");
        serde_json::from_slice(&bytes).unwrap()
    }

    async fn get(&self, path: &str, token: &str) -> Value {
        self.json("GET",path,token,"",200).await
    }

    async fn login(&self) -> String {
        let body = json!({"username":"alice","password":"test-password"});
        self.json("POST","/login","",&body.to_string(),200).await["token"].as_str().unwrap().to_owned()
    }
}
