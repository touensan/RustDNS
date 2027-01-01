use super::*;
use rustdns_adapters::identity as service;
use rustdns_db::{
    MySqlRepo,
    identity::{Attempt, IdentityConfig, IdentitySource},
};
use sha2::{Digest, Sha256};
use std::time::Duration;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/dnsr1/user-tenant/admin/realname-config/list",
            get(config_list),
        )
        .route(
            "/dnsr1/user-tenant/admin/realname-config",
            post(config_save),
        )
        .route("/dnsr1/user-tenant/realname/latest", get(latest))
        .route("/dnsr1/user-tenant/realname/start", post(start))
        .route("/dnsr1/user-tenant/realname/query", post(query))
        .layer(axum::middleware::map_response(
            |mut response: axum::response::Response| async move {
                response.headers_mut().insert(
                    axum::http::header::CACHE_CONTROL,
                    axum::http::HeaderValue::from_static("private, no-store"),
                );
                response
            },
        ))
}

fn direct(a: &AuthContext) -> AppResult<()> {
    if a.impersonator_user_id.is_some() {
        return Err(AppError::Forbidden("代登会话不能访问实名认证".into()));
    }
    Ok(())
}

fn repo(state: &AppState) -> AppResult<&MySqlRepo> {
    state
        .billing
        .as_deref()
        .ok_or_else(|| AppError::ServiceUnavailable("实名服务暂不可用".into()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Filter {
    tenant_id: Option<i64>,
    provider_code: Option<String>,
}

async fn config_list(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<Filter>,
    Page(p): Page,
) -> Api {
    direct(&a)?;
    platform(&a)?;
    require_perm(&a, "dnsr1:realname:config:list")?;
    let code = q
        .provider_code
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(service::provider)
        .transpose()?;
    table(repo(&s)?.identity_configs(q.tenant_id, code, &p).await?)
}

async fn config_save(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(mut c): JsonBody<IdentityConfig>,
) -> Api {
    direct(&a)?;
    platform(&a)?;
    require_perm(&a, "dnsr1:realname:config:edit")?;
    c.provider_code = service::provider(&c.provider_code)?.into();
    if c.provider_code == "MANUAL" {
        c.config_ref = None;
    }
    if let Some(raw) = c.config_ref.as_deref().map(str::trim)
        && !raw.chars().all(|ch| ch == '*')
    {
        service::validate(&c.provider_code, raw)?;
    }
    repo(&s)?.identity_save(&a, c).await?;
    ok()
}

fn result(attempt: &Attempt) -> Value {
    let (label, msg) = match attempt.status {
        1 => ("已实名", "认证成功"),
        2 => ("已驳回", "认证未通过"),
        _ if attempt.provider == "MANUAL" => ("待认证", "请等待管理员审核"),
        _ => ("待认证", "认证处理中"),
    };
    let mut v = json!({"status":attempt.status,"statusText":label,"message":msg,
        "providerCode":attempt.provider,"realNameMasked":attempt.name,"idcardMasked":attempt.card,
        "autoQuery":attempt.status==0 && attempt.auto});
    if attempt.status == 0
        && let Some(token) = &attempt.evidence
    {
        v["verifyId"] = json!(token);
    }
    v
}

async fn current(s: &AppState, a: &AuthContext) -> AppResult<(i32, Option<Attempt>)> {
    direct(a)?;
    let profile = s.system.get_or_init_user_profile(a.user_id).await?;
    if profile.tenant_id != a.tenant_id {
        return Err(AppError::Unauthorized("租户已变更，请重新登录".into()));
    }
    if profile.status != "0" {
        return Err(AppError::Forbidden("账号已停用".into()));
    }
    Ok((
        profile.realname_status,
        repo(s)?.identity_latest(a.user_id, a.tenant_id).await?,
    ))
}

async fn latest(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let (status, attempt) = current(&s, &a).await?;
    if let Some(attempt) = attempt {
        return data(result(&attempt));
    }
    if status == 1 {
        return data(
            json!({"status":1,"statusText":"已实名","message":"当前账号已完成实名认证","autoQuery":false}),
        );
    }
    data(json!({"status":0,"statusText":"待认证","message":"暂无实名认证记录","autoQuery":false}))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Start {
    provider_code: Option<String>,
    real_name: String,
    id_card: String,
    meta: Option<String>,
}

async fn rate(s: &AppState, a: &AuthContext, action: &str, limit: u32) -> AppResult<()> {
    let key: [u8; 32] =
        Sha256::digest(format!("realname:{action}:{}:{}", a.tenant_id, a.user_id).as_bytes())
            .into();
    if matches!(
        s.rate_limits.record_hit(&key, 60, limit, 60).await?,
        RateLimitDecision::Locked { .. }
    ) {
        return Err(AppError::TooManyRequests("实名请求过于频繁".into()));
    }
    Ok(())
}

async fn start(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<Start>) -> Api {
    let (status, previous) = current(&s, &a).await?;
    if status == 1 {
        return data(
            json!({"status":1,"statusText":"已实名","message":"当前账号已完成实名认证","autoQuery":false}),
        );
    }
    let name = c.real_name.trim();
    let card = c.id_card.trim().to_ascii_uppercase();
    if !(1..=64).contains(&name.chars().count())
        || name.chars().any(char::is_control)
        || !(15..=18).contains(&card.len())
        || !card.bytes().all(|b| b.is_ascii_alphanumeric())
        || c.meta.as_ref().is_some_and(|s| s.len() > 16384)
    {
        return Err(AppError::BadRequest("姓名、证件号或认证参数格式不正确".into()).into());
    }
    rate(&s, &a, "start", 5).await?;
    let code = c
        .provider_code
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(service::provider)
        .transpose()?;
    let db = repo(&s)?;
    let channel = db.identity_channel(a.tenant_id, code).await?;
    if channel.provider != "MANUAL" {
        // Vendors charge per call. Keep one account from running up the site's bill.
        let key: [u8; 32] =
            Sha256::digest(format!("realname:daily:{}:{}", a.tenant_id, a.user_id).as_bytes()).into();
        if matches!(
            s.rate_limits.record_hit(&key, 86400, 10, 0).await?,
            RateLimitDecision::Locked { .. }
        ) {
            return Err(AppError::TooManyRequests("今天提交的次数太多了，请明天再试".into()).into());
        }
    }
    let back = s
        .config
        .origin
        .as_deref()
        .map(|origin| format!("{}/realname/return", origin.trim_end_matches('/')));
    let remote = service::start(
        &channel.provider,
        &channel.credentials,
        a.user_id,
        name,
        &card,
        c.meta.as_deref(),
        back.as_deref(),
    )
    .await?;
    let mut attempt = db
        .identity_begin(
            &a,
            &channel,
            previous.map(|r| r.id),
            name,
            &card,
            remote.token.as_deref(),
        )
        .await?;
    if remote.status != 0 {
        db.identity_finish(IdentitySource::Owner(&a), &attempt, &channel, remote.status)
            .await?;
        attempt.status = remote.status;
    }
    let mut out = result(&attempt);
    if let Some(url) = remote.url {
        out["authUrl"] = json!(url);
    }
    if let Some(id) = remote.request_id {
        out["requestId"] = json!(id);
    }
    data(out)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueryIdentity {
    verify_id: Option<String>,
}

async fn query(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(c): JsonBody<QueryIdentity>,
) -> Api {
    let (_, attempt) = current(&s, &a).await?;
    let attempt = found(attempt)?;
    let verify = c.verify_id.as_deref().filter(|s| !s.is_empty());
    if verify.is_some() && verify != attempt.evidence.as_deref() {
        return Err(missing().into());
    }
    if attempt.status != 0 || attempt.evidence.is_none() {
        return data(result(&attempt));
    }
    rate(&s, &a, "query", 20).await?;
    data(refresh(repo(&s)?, IdentitySource::Owner(&a), attempt).await?)
}

async fn refresh(
    db: &MySqlRepo,
    source: IdentitySource<'_>,
    mut attempt: Attempt,
) -> AppResult<Value> {
    let token = attempt.evidence.as_deref().ok_or_else(missing)?;
    let channel = db
        .identity_channel(attempt.tenant, Some(&attempt.provider))
        .await?;
    if channel.revision != attempt.revision {
        return Err(AppError::Conflict("实名渠道已变更，请重新申请".into()));
    }
    let (status, request_id) =
        service::query(&channel.provider, &channel.credentials, token).await?;
    // The hosted face page lets visitors retry. Only their own query records a failure.
    let retry = matches!(attempt.provider.as_str(), "TENCENT_FACEID" | "ALIYUN_FACE");
    let status = if status == 2 && retry && matches!(source, IdentitySource::Worker) { 0 } else { status };
    if status != 0 || matches!(source, IdentitySource::Owner(_)) {
        db.identity_finish(source, &attempt, &channel, status)
            .await?;
        attempt.status = status;
    }
    let mut out = result(&attempt);
    if let Some(id) = request_id {
        out["requestId"] = json!(id);
    }
    Ok(out)
}

async fn poll(db: &MySqlRepo, id: i64, user: i64, tenant: i64) -> AppResult<()> {
    if db.identity_claim(id).await?
        && let Some(attempt) = db.identity_latest(user, tenant).await?
        && attempt.id == id
        && attempt.auto
        && attempt.status == 0
    {
        refresh(db, IdentitySource::Worker, attempt).await?;
    }
    Ok(())
}

/// Conditional updates on next_query_at coordinate instances. No transaction
/// remains open during calls to a verification provider.
pub fn spawn_identity_worker(state: AppState, mut stop: tokio::sync::watch::Receiver<bool>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let Some(db) = state.billing else {
            return;
        };
        let mut delay = 15;
        while !*stop.borrow_and_update() {
            tokio::select! {
                biased;
                _ = stop.changed() => break,
                _ = tokio::time::sleep(Duration::from_secs(delay)) => {}
            }
            delay = 5;
            match db.identity_due().await {
                Ok(items) => {
                    let mut batch = tokio::task::JoinSet::new();
                    for (id, user, tenant) in items {
                        if *stop.borrow() { break; }
                        let db = db.clone();
                        let stopping = stop.clone();
                        batch.spawn(async move {
                            if *stopping.borrow() { return Ok(()); }
                            poll(&db, id, user, tenant).await
                        });
                    }
                    while let Some(done) = batch.join_next().await {
                        if !matches!(done, Ok(Ok(()))) {
                            tracing::warn!("identity polling attempt failed");
                        }
                    }
                }
                Err(_) => tracing::warn!("identity polling unavailable"),
            }
        }
    })
}
