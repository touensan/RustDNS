use axum::{Router, body::{Body,to_bytes}, http::{Request,header}};
use base64::{Engine, engine::general_purpose::{STANDARD,URL_SAFE_NO_PAD}};
use rustdns_auth::AuthService;
use rustdns_core::*;
use rustdns_http::{AppState,build_router};
use serde_json::{Value,json};
use std::{fs,path::PathBuf,sync::{Arc,atomic::Ordering::Relaxed}};
use tower::ServiceExt;

#[path="../../rustdns-auth/src/font.rs"]
mod font;
mod support;
use support::Memory;

include!("support/fixture.rs");

// Read the actual JPEG using this project's fixed bitmap cells. No test-only
// answer field or signature bypass exists in either production crate.
fn answer(img: &str) -> String {
    let buf = STANDARD.decode(img).unwrap();
    assert!(buf.starts_with(&[255,216]));
    let pixels = image::load_from_memory(&buf).unwrap().to_luma8();
    (0..4).map(|i| {
        let mut best = (u32::MAX, '?');
        for &(ch, rows) in font::FONT {
            for y0 in 3..=9 {
                let mut errors = 0;
                for y in 0..28 {
                    for x in 0..20 {
                        let ink = pixels.get_pixel(i*30+5+x,y0+y)[0] < 100;
                        let expected = rows[(y/4) as usize] & (16 >> (x/4)) != 0;
                        if ink != expected { errors += 1; }
                    }
                }
                best = best.min((errors,ch));
            }
        }
        best.1.to_ascii_lowercase()
    }).collect()
}

#[tokio::test]
async fn readiness_checks_database_and_data_directory() {
    let f = Fixture::new();
    assert_eq!(f.get("/ready","").await["dataDirOk"],true);
    f.repo.ready.store(false,Relaxed);
    assert_eq!(f.json("GET","/ready","","",503).await["dbOk"],false);
    f.repo.ready.store(true,Relaxed);
    fs::rename(f.dir.join("data"), f.dir.join("removed")).unwrap();
    assert_eq!(f.json("GET","/ready","","",503).await["dataDirOk"],false);
}

#[tokio::test]
async fn captcha_login_info_routes_logout() {
    let f = Fixture::new();
    f.repo.captcha.store(true,Relaxed);
    let captcha = f.get("/prod-api/captchaImage","").await;
    assert_eq!(captcha["captchaEnabled"],true);
    assert_eq!(captcha["uuid"].as_str().unwrap().len(),32);
    let body = json!({"username":"alice","password":"test-password","uuid":captcha["uuid"],
        "code":answer(captcha["img"].as_str().unwrap())}).to_string();
    let login = f.json("POST","/prod-api/login","",&body,200).await;
    assert_eq!(login["code"],200);
    let raw = login["token"].as_str().unwrap();
    let parts: Vec<_> = raw.split('.').collect();
    let decode = |s: &str| serde_json::from_slice::<Value>(&URL_SAFE_NO_PAD.decode(s).unwrap()).unwrap();
    assert_eq!(decode(parts[0])["alg"],"HS512");
    let payload = decode(parts[1]);
    assert_eq!(payload["sub"],"alice");
    assert!(payload.get("exp").is_none());
    assert_ne!(payload["login_user_key"], f.repo.sessions.lock().unwrap().values().next().unwrap().session_public_id);
    assert_eq!(f.json("POST","/prod-api/login","",&body,200).await["code"],400);
    let token = format!("Bearer {raw}");
    let info = f.get("/prod-api/getInfo",&token).await;
    assert_eq!(info["code"],200);
    assert_eq!(info["user"]["userName"],"alice");
    assert!(info["user"].get("password").is_none() && info["user"].get("passwordHash").is_none());
    assert_eq!(info["roles"],json!(["member"]));
    assert_eq!(info["permissions"],json!(["read"]));
    assert_eq!(info["features"].as_object().unwrap().len(),12);
    assert_eq!(info["features"],json!(FeatureCapabilities::open_source_default()));
    let routes = f.get("/prod-api/getRouters",raw).await;
    let root = &routes["data"][0];
    assert_eq!(root["component"],"Layout");
    assert_eq!(root["path"],"/dnsr1");
    assert_eq!(root["alwaysShow"],true);
    assert_eq!(root["redirect"],"noRedirect");
    assert_eq!(root["children"].as_array().unwrap().len(),1);
    assert_eq!(root["children"][0]["component"],"dnsr1/records/index");
    assert_eq!(f.json("POST","/prod-api/logout",&token,"",200).await["msg"],"退出成功");
    assert_eq!(f.get("/prod-api/getInfo",&token).await["code"],401);
}

#[tokio::test]
async fn session_state_is_authoritative() {
    let f = Fixture::new();
    let token = f.login().await;
    assert_eq!(f.get("/getInfo",&format!("{token}a")).await["code"],401);
    f.repo.disabled.store(true,Relaxed);
    assert_eq!(f.get("/getInfo",&token).await["code"],401);
    f.repo.disabled.store(false,Relaxed);
    f.repo.sessions.lock().unwrap().values_mut().next().unwrap().expires_at = chrono::Utc::now()+chrono::Duration::minutes(1);
    assert_eq!(f.get("/getInfo",&token).await["code"],200);
    assert!(f.repo.sessions.lock().unwrap().values().next().unwrap().expires_at > chrono::Utc::now()+chrono::Duration::minutes(20));
    f.repo.version.store(1,Relaxed);
    assert_eq!(f.get("/getInfo",&token).await["code"],401);
    f.repo.version.store(0,Relaxed);
    f.repo.sessions.lock().unwrap().values_mut().next().unwrap().expires_at = chrono::Utc::now();
    assert_eq!(f.get("/getInfo",&token).await["code"],401);
}

#[tokio::test]
async fn dns_scope_and_live_permissions() {
    let f = Fixture::new();
    let token = f.login().await;
    let base = "/prod-api/dnsr1/domain";
    assert_eq!(f.get(&format!("{base}/records/list?userId=3&deletedOnly=true"),&token).await["total"],1);
    assert_eq!(f.get(&format!("{base}/records/1"),&token).await["data"]["id"],1);
    for id in [2,3,4] {
        let r = f.get(&format!("{base}/records/{id}"),&token).await;
        assert_eq!(r["code"],404);
        assert!(r.get("data").is_none());
    }
    assert_eq!(f.get(&format!("{base}/admin/records/2"),&token).await["code"],403);
    f.repo.permissions.lock().unwrap().push("dnsr1:domain:record:list".into());
    assert_eq!(f.get(&format!("{base}/admin/records/2"),&token).await["code"],200);
    assert_eq!(f.get(&format!("{base}/admin/records/3"),&token).await["code"],404);
    assert_eq!(f.get(&format!("{base}/admin/records/deleted/list"),&token).await["code"],403);
}

#[tokio::test]
async fn exclusions_rejections_and_navigation() {
    let f = Fixture::new();
    for path in ["/dnsr1/pages/me","/dnsr1/risk/admin/tasks/list","/monitor/cache",
        "/dnsr1/commercial-license/status","/tool/gen","/open-api/pages/v1/test"] {
        for prefix in ["","/prod-api"] {
            let r = f.json("GET",&format!("{prefix}{path}"),"","",404).await;
            assert_eq!(r["code"],404);
            assert!(r["msg"].as_str().unwrap().contains("当前开源版本未开放该功能"));
        }
    }
    for path in ["/system/nonexistent","/monitor/nonexistent","/common/nonexistent",
        "/prod-api/unknown","/prod-api/prod-api/captchaImage","/api/missing","/static/js/missing.js",
        "/profile/../secrets/jwt.key","/profile/%2e%2e/secrets/jwt.key","/profile/%2Fetc/passwd","/profile/a%00"] {
        assert_eq!(f.json("GET",path,"","",404).await["code"],404);
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../secrets/jwt.key", f.dir.join("data/public_uploads/escape")).unwrap();
        f.json("GET","/profile/escape","","",404).await;
    }
    assert_eq!(f.json("GET","/prod-api/login","","",405).await["code"],405);
    assert_eq!(f.json("POST","/login","","{",200).await["code"],400);
    for page in ["/login","/register","/system/user","/monitor/online","/account/console"] {
        assert_eq!(f.request("GET",page,"","").await.2,b"SPA","page {page}");
    }
    for accept in [None,Some("*/*"),Some("application/json, text/plain, */*")] {
        for (page,expected) in [("/",200),("/login",200),("/register",200),("/forgot",200),("/forgot-password",200),
            ("/portal",200),("/account/console",404),("/no-such-page",404),("/missing.js",404),("/prod-api/nothing",404)] {
            for method in ["GET","HEAD"] {
                let mut request = Request::builder().method(method).uri(page);
                if let Some(value) = accept { request = request.header(header::ACCEPT,value); }
                let response = f.app.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
                assert_eq!(response.status().as_u16(),expected,"{method} {page} {accept:?}");
                if expected == 200 { assert_eq!(response.headers()[header::CONTENT_TYPE],"text/html"); }
            }
        }
    }
    assert!(f.request("HEAD","/account/console","","").await.2.is_empty());
    assert_eq!(f.request("POST","/account/console","","").await.0,404);
    fs::remove_file(f.dir.join("public/index.html")).unwrap();
    assert_eq!(f.request("GET","/account/console","","").await.0,404);
}

#[tokio::test]
async fn failure_lock_and_impersonation() {
    let f = Fixture::new();
    let body = json!({"username":"alice","password":"wrong"}).to_string();
    for _ in 0..3 {
        assert_eq!(f.json("POST","/login","",&body,200).await["code"],400);
    }
    assert_eq!(f.json("POST","/login","",&body,200).await["code"],429);
    assert_eq!(f.repo.logs.lock().unwrap().len(),3);
    f.repo.failures.lock().unwrap().clear();
    let token = f.login().await;
    let path = "/system/user/impersonate";
    assert_eq!(f.json("POST",&format!("{path}/3"),&token,"",200).await["code"],403);
    f.repo.permissions.lock().unwrap().push("dnsr1:user:profile:edit".into());
    for id in [1,2,4] {
        let code = f.json("POST",&format!("{path}/{id}"),&token,"",200).await;
        assert!(matches!(code["code"].as_u64(),Some(403 | 404)));
    }
    let result = f.json("POST",&format!("{path}/3"),&token,"",200).await;
    assert_eq!(result["userId"],3);
    assert!(f.repo.sessions.lock().unwrap().values().any(|s| s.user_id == 3 && s.impersonator_user_id == Some(2)));
    assert!(f.repo.logs.lock().unwrap().last().unwrap().msg.contains("管理员 2"));
    let operations = f.repo.operations.lock().unwrap();
    let audit: Value = serde_json::from_str(&operations[0].oper_param).unwrap();
    assert_eq!(audit,json!({"impersonatorUserId":2,"userId":3,"tenantId":7}));
}

#[tokio::test]
async fn static_negotiation_and_uploaded_files() {
    let f = Fixture::new();
    fs::write(f.dir.join("public/main.css"), "plain").unwrap();
    fs::write(f.dir.join("public/main.css.gz"), "compressed").unwrap();
    for (encoding, expected) in [("br, gzip","compressed"),("gzip;q=0","plain")] {
        let request = Request::builder().uri("/main.css").header(header::ACCEPT_ENCODING,encoding)
            .body(Body::empty()).unwrap();
        let response = f.app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.headers()[header::VARY],"Accept-Encoding");
        assert_eq!(response.headers()[header::CONTENT_TYPE],"text/css");
        assert_eq!(response.headers().contains_key(header::CONTENT_ENCODING), expected == "compressed");
        assert_eq!(to_bytes(response.into_body(),1024).await.unwrap().as_ref(),expected.as_bytes());
    }
    fs::write(f.dir.join("data/public_uploads/sample.png"), "uploaded").unwrap();
    assert_eq!(f.request("GET","/profile/sample.png","","").await.2,b"uploaded");
}

#[tokio::test]
async fn blacklist_uses_transport_peer_before_captcha() {
    let f = Fixture::new();
    f.repo.captcha.store(true,Relaxed);
    let request = Request::builder().method("POST").uri("/login")
        .extension(axum::extract::ConnectInfo("10.2.3.4:8000".parse::<std::net::SocketAddr>().unwrap()))
        .header("X-Forwarded-For","192.0.2.1").header(header::CONTENT_TYPE,"application/json")
        .body(Body::from(r#"{"username":"alice","password":"test-password"}"#)).unwrap();
    let response = f.app.clone().oneshot(request).await.unwrap();
    let result: Value = serde_json::from_slice(&to_bytes(response.into_body(),1024).await.unwrap()).unwrap();
    assert_eq!(result["code"],403);
    assert_eq!(f.repo.logs.lock().unwrap()[0].ipaddr,"10.2.3.4");
}

#[tokio::test]
async fn tenant_disable_and_expiry_block_login_and_invalidate_sessions() {
    let f = Fixture::new();
    let body = r#"{"username":"alice","password":"test-password"}"#;
    for flag in [&f.repo.tenant_disabled, &f.repo.tenant_expired] {
        let token = f.login().await;
        flag.store(true, Relaxed);
        assert_eq!(f.json("POST","/login","",body,200).await["code"],403);
        assert_eq!(f.get("/getInfo",&token).await["code"],401);
        flag.store(false, Relaxed);
        assert_eq!(f.get("/getInfo",&token).await["code"],401);
    }
}

#[tokio::test]
async fn config_read_requires_permission_and_never_exposes_secrets() {
    let f = Fixture::new();
    let token = f.login().await;
    let base = "/system/config/configKey";
    assert_eq!(f.get(&format!("{base}/sys.account.captchaEnabled"),&token).await["data"],"false");
    for key in ["sys.login.blackIPList", "sys.other"] {
        assert_eq!(f.get(&format!("{base}/{key}"),&token).await["code"],403);
    }
    f.repo.permissions.lock().unwrap().push("system:config:query".into());
    assert_eq!(f.get(&format!("{base}/sys.other"),&token).await["code"],200);
    for key in ["sys.login.blackIPList", "sys.initPassword", "mail.api_KEY", "sys.SeCrEt", "sys.token"] {
        assert_eq!(f.get(&format!("{base}/{key}"),&token).await["code"],403);
    }
}

#[tokio::test]
async fn usernames_and_emails_are_disjoint_at_all_write_endpoints() {
    let f = Fixture::new();
    let token = f.login().await;
    f.repo.permissions.lock().unwrap().extend(["system:user:add".into(), "system:user:edit".into()]);
    for (name, email) in [("a@b.org",""), ("bob","alice"), ("bob","a@b"), ("bob","a@@b.org")] {
        let body = json!({"userId":3,"userName":name,"password":"test-password","nickName":"Bob",
            "email":email,"phonenumber":"","sex":"0"}).to_string();
        for (method,path) in [("POST","/register"),("POST","/system/user"),("PUT","/system/user"),
            ("PUT","/system/user/profile")] {
            assert_eq!(f.json(method,path,&token,&body,200).await["code"],400,"{method} {path}");
        }
    }
}

#[tokio::test]
async fn wrong_captcha_consumes_challenge_and_counts_toward_lockout() {
    let f = Fixture::new();
    f.repo.captcha.store(true,Relaxed);
    let captcha = f.get("/captchaImage","").await;
    let mut body = json!({"username":"alice","password":"test-password","uuid":captcha["uuid"],"code":"!!!!"});
    assert_eq!(f.json("POST","/login","",&body.to_string(),200).await["code"],400);
    body["code"] = json!(answer(captcha["img"].as_str().unwrap()));
    for expected in [400,400,429] {
        assert_eq!(f.json("POST","/login","",&body.to_string(),200).await["code"],expected);
    }
}

#[tokio::test]
async fn ip_limit_applies_across_different_accounts() {
    let f = Fixture::new();
    for i in 0..=20 {
        let body = json!({"username":format!("missing{i}"),"password":"wrong"}).to_string();
        let expected = if i == 20 { 429 } else { 400 };
        assert_eq!(f.json("POST","/login","",&body,200).await["code"],expected);
    }
}

#[tokio::test]
async fn editing_disabled_user_preserves_status_unless_explicit() {
    let f = Fixture::new();
    let token = f.login().await;
    f.repo.permissions.lock().unwrap().push("system:user:edit".into());
    f.repo.target_disabled.store(true,Relaxed);
    let mut body = json!({"userId":3,"nickName":"Edited"});
    assert_eq!(f.json("PUT","/system/user",&token,&body.to_string(),200).await["code"],200);
    assert!(f.repo.target_disabled.load(Relaxed));
    body["status"] = Value::Null;
    assert_eq!(f.json("PUT","/system/user",&token,&body.to_string(),200).await["code"],400);
    body["status"] = json!("2");
    assert_eq!(f.json("PUT","/system/user",&token,&body.to_string(),200).await["code"],400);
    body["status"] = json!("0");
    assert_eq!(f.json("PUT","/system/user",&token,&body.to_string(),200).await["code"],200);
    assert!(!f.repo.target_disabled.load(Relaxed));
}

#[tokio::test]
async fn trusted_proxy_uses_rightmost_untrusted_forwarded_ip_then_real_ip() {
    let f = Fixture::new();
    for forwarded in ["198.51.100.9, 10.2.3.4, 127.0.0.1","invalid"] {
        let request = Request::builder().method("POST").uri("/login")
            .extension(axum::extract::ConnectInfo("127.0.0.1:8000".parse::<std::net::SocketAddr>().unwrap()))
            .header("X-Forwarded-For",forwarded).header("X-Real-IP","10.2.3.5")
            .header(header::CONTENT_TYPE,"application/json")
            .body(Body::from(r#"{"username":"alice","password":"test-password"}"#)).unwrap();
        let response = f.app.clone().oneshot(request).await.unwrap();
        let result: Value = serde_json::from_slice(&to_bytes(response.into_body(),1024).await.unwrap()).unwrap();
        assert_eq!(result["code"],403);
    }
    let logs = f.repo.logs.lock().unwrap();
    assert_eq!(logs[0].ipaddr,"10.2.3.4");
    assert_eq!(logs[1].ipaddr,"10.2.3.5");
}

#[tokio::test]
async fn admin_reset_revokes_target_only() {
    let f = Fixture::new();
    let token = f.login().await;
    f.repo.permissions.lock().unwrap().extend(["system:user:resetPwd".into(),"dnsr1:user:profile:edit".into()]);
    let result = f.json("POST","/system/user/impersonate/3",&token,"",200).await;
    let target = result["token"].as_str().unwrap();
    assert_eq!(f.get("/getInfo",target).await["code"],200);
    let body = r#"{"userId":3,"password":"changed-password"}"#;
    assert_eq!(f.json("PUT","/system/user/resetPwd",&token,body,200).await["code"],200);
    assert_eq!(f.get("/getInfo",target).await["code"],401);
    assert_eq!(f.get("/getInfo",&token).await["code"],200);
}

#[tokio::test]
async fn stale_operator_cannot_issue_session_and_ua_is_character_bounded() {
    let f = Fixture::new();
    f.repo.permissions.lock().unwrap().push("dnsr1:user:profile:edit".into());
    let token = f.auth.login("alice","test-password","","","192.0.2.1",&"测".repeat(161)).await.unwrap();
    let admin = f.auth.authenticate(&token).await.unwrap();
    assert_eq!(f.repo.sessions.lock().unwrap()[&admin.sid_hash].ua_summary,"测".repeat(160));
    f.auth.logout(&admin).await.unwrap();
    assert!(matches!(f.auth.impersonate(&admin,3,"","").await,Err(AppError::Forbidden(_))));
    assert_eq!(f.repo.sessions.lock().unwrap().len(),1);
}
