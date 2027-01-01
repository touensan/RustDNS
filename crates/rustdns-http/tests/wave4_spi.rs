#![forbid(unsafe_code)]

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode},
};
use hmac::{Hmac, Mac};
use rustdns_adapters::spi::{CDN_PATH, Channel, Circuits, INSPECTION_PATH, MAX_BODY, verify_event};
use rustdns_auth::AuthService;
use rustdns_core::{spi::*, *};
use rustdns_http::{AppState, build_router};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;
use tower::ServiceExt;

#[allow(dead_code)]
mod support;
use support::Memory;

const BODY:&[u8]=br#"{"tenantId":7,"eventId":"e1","externalId":"up-1","resourceRef":"row-1","revision":2,"sequence":1,"status":"completed"}"#;
const TEST_KEY: [u8; 32] = [0x5b; 32];

fn signed(path: &str, body: &[u8], now: i64) -> HeaderMap {
    let nonce = "0123456789abcdef";
    let canonical = format!(
        "v1\nmock\nk2\n7\n{now}\n{nonce}\nPOST\n{path}\n{}",
        hex::encode(Sha256::digest(body))
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(&TEST_KEY).unwrap();
    mac.update(canonical.as_bytes());
    let mut h = HeaderMap::new();
    h.insert("x-extension-key", "k2".parse().unwrap());
    h.insert("x-extension-tenant", "7".parse().unwrap());
    h.insert("x-extension-timestamp", now.to_string().parse().unwrap());
    h.insert("x-extension-nonce", nonce.parse().unwrap());
    h.insert(
        "x-extension-signature",
        hex::encode(mac.finalize().into_bytes()).parse().unwrap(),
    );
    h
}

#[derive(Default)]
struct Offline(AtomicUsize);

#[async_trait::async_trait]
impl RiskInspectionProvider for Offline {
    fn provider_code(&self) -> &'static str {
        "mock"
    }
    fn is_enabled(&self) -> bool {
        true
    }
    fn tenant_enabled(&self, tenant: i64) -> bool {
        tenant == 7
    }
    fn callback_key(&self, tenant: i64, id: &str) -> Option<[u8; 32]> {
        (tenant == 7 && id == "k2").then_some(TEST_KEY)
    }
    async fn submit_inspection(
        &self,
        _: RiskInspectionSubmitReq,
    ) -> Result<RiskInspectionReceipt, ProviderError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err(ProviderError::Unavailable("offline".into()))
    }
    async fn query_status(&self, _: &str) -> Result<RiskInspectionStatus, ProviderError> {
        Err(ProviderError::Unavailable("offline".into()))
    }
    fn verify_callback(&self, _: &HeaderMap, _: &[u8]) -> Result<RiskCallbackEvent, ProviderError> {
        panic!("no unverified callback hook may run")
    }
}

fn app(provider: Arc<dyn RiskInspectionProvider>, enabled: bool) -> (Router, Arc<Memory>) {
    let config = AppConfig {
        host: "127.0.0.1".into(),
        port: 0,
        data_dir: Default::default(),
        public_dir: Default::default(),
        trusted_proxies: Vec::new(),
        origin: None,
        business_timezone: "Asia/Shanghai".into(),
        first_boot: None,
        db: DatabaseConfig {
            url: None,
            host: String::new(),
            port: 0,
            database: String::new(),
            user: String::new(),
            password: String::new(),
            max_connections: 1,
        },
        jwt: JwtConfig {
            secret_override: None,
            expire_minutes: 30,
            refresh_threshold_minutes: 5,
            max_login_retries: 3,
            lock_minutes: 1,
        },
        aggregate_dns: Default::default(),
        bt_panel: Default::default(),
        worker: Default::default(),
    };
    let repo = Arc::new(Memory::default());
    let auth = Arc::new(AuthService::new(
        "mock".repeat(16),
        config.jwt.clone(),
        repo.clone(),
        repo.clone(),
        repo.clone(),
        repo.clone(),
    ));
    let router = build_router(AppState {
        billing: None,
        config,
        features: FeatureCapabilities::for_providers(enabled, false),
        bootstrap: repo.clone(),
        auth,
        sessions: repo.clone(),
        system: repo.clone(),
        dns_read: repo.clone(),
        dns_write: repo.clone(),
        api_keys: repo.clone(),
        
        rate_limits: repo.clone(),
        portal_read: repo.clone(),
        aggregate_dns: repo.clone(),
        
        risk_provider: provider,
        cdn_provider: Arc::new(NoopCdnSaasProvider),
    });
    (router, repo)
}

async fn send(router: &Router, path: &str, headers: HeaderMap, raw: &[u8]) -> StatusCode {
    let mut req = Request::post(path).body(Body::from(raw.to_vec())).unwrap();
    *req.headers_mut() = headers;
    router.clone().oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn noop_or_platform_disabled_never_mounts_callback() {
    for (router, _) in [
        app(Arc::new(NoopRiskInspectionProvider), true),
        app(Arc::new(Offline::default()), false),
    ] {
        for path in [INSPECTION_PATH, CDN_PATH] {
            for prefix in ["", "/prod-api"] {
                assert_eq!(
                    send(&router, &format!("{prefix}{path}"), HeaderMap::new(), BODY).await,
                    StatusCode::NOT_FOUND
                );
            }
        }
    }
}

#[tokio::test]
async fn verified_callback_requires_durable_ack_and_never_mutates_local_resources() {
    let mock = Arc::new(Offline::default());
    let (router, repo) = app(mock.clone(), true);
    let now = chrono::Utc::now().timestamp();
    for path in [
        INSPECTION_PATH.to_owned(),
        format!("/prod-api{INSPECTION_PATH}"),
    ] {
        let h = signed(&path, BODY, now);
        assert_eq!(
            send(&router, &path, h.clone(), BODY).await,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            send(&router, &path, h.clone(), br#"{}"#).await,
            StatusCode::UNAUTHORIZED
        );
        let mut dup = h;
        dup.append("x-extension-tenant", "7".parse().unwrap());
        assert_eq!(
            send(&router, &path, dup, BODY).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(&router, &path, signed(&path, BODY, now - 310), BODY).await,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        send(&router, INSPECTION_PATH, signed(CDN_PATH, BODY, now), BODY).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(
            &router,
            INSPECTION_PATH,
            HeaderMap::new(),
            &vec![0; MAX_BODY + 1]
        )
        .await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert!(!repo.disabled.load(Ordering::SeqCst));
    assert!(repo.creates.lock().unwrap().is_empty());
    assert_eq!(mock.0.load(Ordering::SeqCst), 0);
}

#[test]
fn signed_envelope_binds_tenant_key_path_timestamp_and_raw_bytes() {
    let now = 1_900_000_000;
    let h = signed(INSPECTION_PATH, BODY, now);
    let provider = Offline::default();
    let check = |headers: &HeaderMap, raw: &[u8], time: i64| {
        verify_event(
            Channel::Inspection,
            "mock",
            INSPECTION_PATH,
            headers,
            raw,
            time,
            |tenant, id| provider.callback_key(tenant, id),
        )
    };
    let event = check(&h, BODY, now + 300).unwrap();
    assert_eq!(event.event().external_id, "up-1");
    assert_eq!(*event.digest(), <[u8; 32]>::from(Sha256::digest(BODY)));
    assert!(check(&h, BODY, now + 301).is_err());
    assert!(check(&h, BODY, now - 301).is_err());
    assert!(check(&h, &[BODY, b" "].concat(), now).is_err());
    let other = String::from_utf8_lossy(BODY).replace("Id\":7", "Id\":8");
    assert!(
        check(
            &signed(INSPECTION_PATH, other.as_bytes(), now),
            other.as_bytes(),
            now
        )
        .is_err()
    );
    let mut unknown = h.clone();
    unknown.insert("x-extension-key", "k9".parse().unwrap());
    assert!(check(&unknown, BODY, now).is_err());
    let extra = String::from_utf8_lossy(BODY).replace("completed", "delete");
    assert!(
        check(
            &signed(INSPECTION_PATH, extra.as_bytes(), now),
            extra.as_bytes(),
            now
        )
        .is_err()
    );
}

#[tokio::test]
async fn outage_is_scoped_and_half_open_allows_only_a_healthy_probe() {
    let provider = Offline::default();
    let gate = Circuits::new(Duration::from_millis(100), Duration::from_secs(30));
    let request = || RiskInspectionSubmitReq {
        tenant_id: 7,
        resource_ref: "r".into(),
        revision: 1,
        event_id: "e".into(),
        reason: None,
    };
    for _ in 0..6 {
        assert!(
            gate.call(
                Channel::Inspection,
                "mock",
                7,
                provider.probe(7),
                provider.submit_inspection(request())
            )
            .await
            .is_err()
        );
    }
    assert_eq!(provider.0.load(Ordering::SeqCst), 3);
    for (ch, tenant) in [(Channel::Inspection, 8), (Channel::Cdn, 7)] {
        assert!(
            gate.call(ch, "mock", tenant, provider.probe(tenant), async { Ok(()) })
                .await
                .is_ok()
        );
    }
    let gate = Circuits::new(Duration::from_millis(2), Duration::ZERO);
    for _ in 0..3 {
        assert!(
            gate.call(
                Channel::Inspection,
                "mock",
                7,
                provider.probe(7),
                std::future::pending::<Result<(), ProviderError>>()
            )
            .await
            .is_err()
        );
    }
    assert!(
        gate.call(
            Channel::Inspection,
            "mock",
            7,
            provider.probe(7),
            provider.submit_inspection(request())
        )
        .await
        .is_err()
    );
    assert_eq!(provider.0.load(Ordering::SeqCst), 3);
    assert!(
        gate.call(Channel::Inspection, "mock", 7, async { Ok(()) }, async {
            Ok(())
        })
        .await
        .is_ok()
    );
}
