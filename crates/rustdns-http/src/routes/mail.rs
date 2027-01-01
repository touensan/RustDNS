use super::*;
use rand::Rng;
use rustdns_adapters::mail::{Message, Smtp, deliver};
use rustdns_auth::AuthService;
use rustdns_db::{
    MySqlRepo,
    mail::{Job, Proof},
};
use rustdns_domain::mail::{Settings, smtp_destination};
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::time::timeout;

// Keep reset responses independent of account existence, but wait for accepted
// recovery requests once the HTTP listener and active handlers have drained.
static RECOVERY: tokio::sync::RwLock<()> = tokio::sync::RwLock::const_new(());

pub async fn drain_recovery_mail() {
    drop(RECOVERY.write().await);
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register/emailCode", post(reg_code))
        .route("/forgot-password/emailCode", post(reset_code))
        .route("/forgot-password/reset", post(reset))
        .route("/system/user/profile/emailCode", post(profile_code))
}

fn unavailable() -> AppError {
    AppError::ServiceUnavailable("邮件服务未启用或配置无效".into())
}
fn invalid() -> AppError {
    AppError::BadRequest("邮箱验证码无效或已过期".into())
}
fn repo(s: &AppState) -> AppResult<&MySqlRepo> {
    s.billing.as_deref().ok_or_else(unavailable)
}
pub(super) async fn settings(s: &AppState) -> AppResult<Settings> {
    if let Some(db) = &s.billing {
        db.mail_settings(0).await
    } else {
        Ok(Settings::default())
    }
}

async fn send(config: &Settings, tenant: i64, msg: Option<Message<'_>>) -> AppResult<()> {
    let host = config.get("mail.smtpHost");
    let ssl = config.enabled("mail.sslEnabled");
    let port = match config.get("mail.smtpPort") {
        "" if ssl => 465,
        "" => 587,
        v => v.parse::<u16>().map_err(|_| unavailable())?,
    };
    let fixture = tenant == 0
        && std::env::var("RUSTDNS_MAIL_ALLOW_LOOPBACK").as_deref() == Ok("1")
        && host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
        && !ssl
        && !config.enabled("mail.tlsEnabled");
    if host.is_empty()
        || host.len() > 253
        || (!fixture && !matches!(port, 25 | 465 | 587 | 2525))
        || port == 0
    {
        return Err(unavailable());
    }
    let mut addrs = timeout(
        Duration::from_secs(5),
        tokio::net::lookup_host((host, port)),
    )
    .await
    .map_err(|_| unavailable())?
    .map_err(|_| unavailable())?;
    let addr = addrs.next().ok_or_else(unavailable)?;
    if !fixture && (!smtp_destination(addr.ip()) || addrs.any(|x| !smtp_destination(x.ip()))) {
        return Err(unavailable());
    }
    let sender = config.get("mail.senderName");
    deliver(
        Smtp {
            host,
            addr,
            ssl,
            username: config.get("mail.username"),
            password: config.get("mail.password"),
            sender: if sender.is_empty() { "RustDNS" } else { sender },
            loopback_fixture: fixture,
        },
        msg,
    )
    .await
}

pub async fn test(s: &AppState, a: &AuthContext) -> AppResult<()> {
    require_perm(a, "dnsr1:system:config:test")?;
    if a.impersonator_user_id.is_some()
        || (a.tenant_id != 0
            && !s
                .system
                .get_tenant_by_id(a.tenant_id)
                .await?
                .is_some_and(|t| t.can_config_smtp))
    {
        return Err(AppError::Forbidden("无权测试邮件".into()));
    }
    send(
        &repo(s)?.mail_settings(a.tenant_id).await?,
        a.tenant_id,
        None,
    )
    .await
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CodeRequest {
    email: String,
    uuid: String,
    code: String,
    email_code: String,
    password: String,
}

async fn limit(s: &AppState, key: String, secs: u64, max: u32) -> AppResult<()> {
    let digest = Sha256::digest(format!("rustdns:mail:{key}")).into();
    if matches!(
        s.rate_limits.record_hit(&digest, secs, max, 0).await?,
        RateLimitDecision::Locked { .. }
    ) {
        return Err(AppError::TooManyRequests("操作过于频繁，请稍后重试".into()));
    }
    Ok(())
}

fn proof(s: &AppState, purpose: &str, uid: i64, email: &str, code: &str) -> Proof {
    Proof {
        scope: Sha256::digest(format!("{purpose}:{uid}:{email}")).into(),
        mac: s.auth.mail_code_mac(purpose, uid, email, code.trim()),
    }
}

pub(super) async fn checked(
    s: &AppState,
    purpose: &str,
    uid: i64,
    email: &str,
    code: &str,
) -> AppResult<Proof> {
    limit(s, format!("verify:{purpose}:{email}"), 600, 6).await?;
    if code.trim().len() != 6 || !code.trim().bytes().all(|c| c.is_ascii_digit()) {
        return Err(invalid());
    }
    Ok(proof(s, purpose, uid, email, code))
}

pub(super) async fn profile_proof(
    s: &AppState,
    a: &AuthContext,
    new_email: Option<&str>,
    code: &str,
) -> AppResult<(String, Proof)> {
    let old = found(s.system.find_user_by_id(a.user_id).await?)?
        .email
        .to_ascii_lowercase();
    let target = new_email.filter(|v| !v.is_empty()).unwrap_or(&old);
    let p = if settings(s).await?.verify() && new_email != Some(old.as_str()) {
        checked(s, "profile", a.user_id, target, code).await?
    } else {
        proof(s, "profile", a.user_id, target, "")
    };
    Ok((target.to_owned(), p))
}

async fn issue(
    s: &AppState,
    cfg: &Settings,
    purpose: &str,
    uid: i64,
    version: i64,
    email: &str,
) -> AppResult<()> {
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    let name = match purpose {
        "register" => "注册账号",
        "reset" => "找回密码",
        _ => "修改账号资料",
    };
    let body =
        format!("您正在{name}，验证码为 {code} ，10 分钟内有效。若非本人操作，请忽略此邮件。");
    let id = uuid::Uuid::new_v4().simple().to_string();
    send(
        cfg,
        0,
        Some(Message {
            recipient: email,
            subject: "邮箱验证码",
            text: &body,
            id: &id,
        }),
    )
    .await?;
    repo(s)?
        .issue_mail_proof(proof(s, purpose, uid, email, &code), version)
        .await
}

async fn throttle(s: &AppState, ip: &str, email: &str, purpose: &str) -> AppResult<()> {
    limit(s, format!("ip:{ip}"), 600, 15).await?;
    limit(s, format!("send:{purpose}:{email}"), 60, 1).await
}

pub(super) async fn registration(s: &AppState) -> AppResult<()> {
    if !s
        .system
        .get_config_value_by_key("sys.account.registerUser")
        .await?
        .is_some_and(|v| v.eq_ignore_ascii_case("true"))
    {
        return Err(AppError::Forbidden("当前系统未开放注册".into()));
    }
    Ok(())
}

async fn reg_code(State(s): Shared, Peer(ip, _): Peer, JsonBody(c): JsonBody<CodeRequest>) -> Api {
    registration(&s).await?;
    let cfg = settings(&s).await?;
    if !cfg.register() {
        return ok();
    }
    let email = cfg.normalize(&c.email, true)?;
    s.auth.mail_captcha(&c.uuid, &c.code).await?;
    throttle(&s, &ip, &email, "register").await?;
    issue(&s, &cfg, "register", 0, 0, &email).await?;
    ok()
}

async fn reset_code(
    State(s): Shared,
    Peer(ip, _): Peer,
    JsonBody(c): JsonBody<CodeRequest>,
) -> Api {
    let cfg = settings(&s).await?;
    if !cfg.send() {
        return Err(unavailable().into());
    }
    let email = cfg.normalize(&c.email, false)?;
    s.auth.mail_captcha(&c.uuid, &c.code).await?;
    throttle(&s, &ip, &email, "reset").await?;
    // Return the same result and avoid waiting for SMTP only for existing accounts.
    let pending = RECOVERY.read().await;
    tokio::spawn(async move {
        let _pending = pending;
        if let Ok(Some(user)) = s.system.find_user_by_login(&email).await
            && user.status == "0"
            && user.del_flag == "0"
            && user.email.eq_ignore_ascii_case(&email)
            && issue(&s, &cfg, "reset", user.user_id, user.auth_version, &email)
                .await
                .is_err()
        {
            tracing::warn!("recovery message not delivered");
        }
    });
    ok()
}

async fn reset(State(s): Shared, Peer(ip, _): Peer, JsonBody(c): JsonBody<CodeRequest>) -> Api {
    let email = settings(&s).await?.normalize(&c.email, false)?;
    limit(&s, format!("reset-ip:{ip}"), 600, 20).await?;
    let user = s
        .system
        .find_user_by_login(&email)
        .await?
        .filter(|u| u.status == "0" && u.del_flag == "0" && u.email.eq_ignore_ascii_case(&email))
        .ok_or_else(invalid)?;
    let proof = checked(&s, "reset", user.user_id, &email, &c.email_code).await?;
    let pass = c.password.trim();
    if !(5..=20).contains(&pass.chars().count()) {
        return Err(bad().into());
    }
    let hash = AuthService::hash_async(pass.to_owned()).await?;
    repo(&s)?
        .recover_with_mail(user.user_id, &email, &hash, proof)
        .await?;
    ok()
}

async fn profile_code(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Peer(ip, _): Peer,
    JsonBody(c): JsonBody<CodeRequest>,
) -> Api {
    if a.impersonator_user_id.is_some() {
        return Err(AppError::Forbidden("代登不能操作邮箱".into()).into());
    }
    let cfg = settings(&s).await?;
    if !cfg.verify() {
        return ok();
    }
    let old = found(s.system.find_user_by_id(a.user_id).await?)?.email;
    let email = cfg.normalize(
        if c.email.trim().is_empty() {
            &old
        } else {
            &c.email
        },
        !old.eq_ignore_ascii_case(c.email.trim()) && !c.email.trim().is_empty(),
    )?;
    throttle(&s, &ip, &email, "profile").await?;
    issue(&s, &cfg, "profile", a.user_id, a.auth_version, &email).await?;
    ok()
}

async fn notify(db: &MySqlRepo, j: &Job, stop: &tokio::sync::watch::Receiver<bool>) -> AppResult<Option<bool>> {
    let started = tokio::time::Instant::now();
    let cfg = db.mail_settings(j.tenant_id).await?;
    if !cfg.send() || !db.current_event(j).await? {
        return Ok(Some(false));
    }
    let admin = j.target == "ADMIN";
    let key = match (j.kind.as_str(), admin) {
        ("ERROR", true) => "mail.notifyAdminOnError",
        ("RECHARGE", true) => "mail.notifyAdminOnRecharge",
        ("RECHARGE", false) => "mail.enabled",
        (_, true) => "mail.notifyAdminOnRecord",
        (_, false) => "mail.notifyUserOnRecord",
    };
    if !cfg.enabled(key) {
        return Ok(Some(false));
    }
    let email = if admin {
        cfg.get("mail.adminNotifyEmails").to_owned()
    } else {
        db.recipient(j).await?.unwrap_or_default()
    };
    let title = match j.kind.as_str() {
        "PAUSE" => "解析已暂停",
        "EXPIRY" => "解析即将到期",
        "CREATE" => "已创建解析",
        "RECHARGE" => "积分充值到账",
        _ => "解析同步失败",
    };
    let text = format!(
        "{title}，关联编号或域名：{}。请登录控制台查看详情。",
        j.subject_ref
    );
    let mut sent = false;
    for address in email
        .split([',', ';', '，', '；', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .take(10)
    {
        let recipient = cfg.normalize(address, false)?;
        let hash = hex::encode(Sha256::digest(
            format!("{}:{}:{}", j.tenant_id, j.id, recipient).as_bytes(),
        ));
        let id = format!("rustdns-{hash}");
        if db.mail_receipt(&id).await? {
            sent = true;
            continue;
        }
        if *stop.borrow() || started.elapsed() >= Duration::from_secs(45) {
            return Ok(None);
        }
        timeout(Duration::from_secs(20), send(
            &cfg,
            j.tenant_id,
            Some(Message {
                recipient: &recipient,
                subject: title,
                text: &text,
                id: &id,
            }),
        ))
        .await.map_err(|_| unavailable())??;
        db.save_mail_receipt(&id, j).await?;
        sent = true;
    }
    Ok(Some(sent))
}

async fn tick(db: &MySqlRepo, stop: &tokio::sync::watch::Receiver<bool>) -> AppResult<()> {
    db.collect_mail().await?;
    for _ in 0..50 {
        if *stop.borrow() { break; }
        let owner = *uuid::Uuid::new_v4().as_bytes();
        let Some(job) = db.claim_mail(&owner).await? else {
            break;
        };
        let status = if job.attempts >= 5 {
            "DEAD"
        } else {
            match timeout(Duration::from_secs(70), notify(db, &job, stop)).await {
                Ok(Ok(Some(true))) => "SENT",
                Ok(Ok(Some(false))) => "SKIPPED",
                Ok(Ok(None)) => return db.release_mail(job.id, &owner).await,
                _ if job.attempts >= 4 => "DEAD",
                _ => "PENDING",
            }
        };
        db.finish_mail(&job, &owner, status).await?;
    }
    Ok(())
}

pub fn spawn_mail_worker(state: AppState, mut stop: tokio::sync::watch::Receiver<bool>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        if !state.config.worker.enabled {
            return;
        }
        let Some(db) = state.billing else {
            return;
        };
        while !*stop.borrow_and_update() {
            if tick(&db, &stop).await.is_err() {
                tracing::warn!("mail delivery worker tick failed");
            }
            tokio::select! {
                _ = stop.changed() => break,
                _ = tokio::time::sleep(Duration::from_secs(15)) => {}
            }
        }
    })
}
