use super::*;
use axum::http::HeaderMap;
use rustdns_db::{
    MySqlRepo,
    billing::{LedgerFilter},
};
use rustdns_domain::billing::{Adjust, Generate};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/points/balance", get(balance))
        .route("/dnsr1/points/ledger/list", get(own))
        .route("/dnsr1/points/admin/ledger/list", get(ledger))
        .route("/dnsr1/points/admin/adjust", post(adjust))
        .route("/dnsr1/exchange/redeem", post(redeem))
        .route("/dnsr1/exchange/admin/codes/generate", post(generate))

}

fn repo(s: &AppState) -> AppResult<&MySqlRepo> {
    s.billing
        .as_deref()
        .ok_or_else(|| AppError::ServiceUnavailable("积分服务不可用".into()))
}

async fn balance(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(repo(&s)?.point_balance(&a).await?)
}

async fn own(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<LedgerFilter>,
    Page(p): Page,
) -> Api {
    table(repo(&s)?.point_ledger(&a, false, q, &p).await?)
}

async fn ledger(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<LedgerFilter>,
    Page(p): Page,
) -> Api {
    require_perm(&a, "dnsr1:points:ledger:list")?;
    table(repo(&s)?.point_ledger(&a, true, q, &p).await?)
}

async fn adjust(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    headers: HeaderMap,
    JsonBody(mut x): JsonBody<Adjust>,
) -> Api {
    require_perm(&a, "dnsr1:points:ledger:adjust")?;
    if let Some(value) = headers.get("idempotency-key") {
        let key = value.to_str().map_err(|_| bad())?;
        if headers.get_all("idempotency-key").iter().count() != 1
            || x.idempotency_key.as_deref().is_some_and(|v| v != key)
        {
            return Err(bad().into());
        }
        x.idempotency_key = Some(key.to_owned());
    }
    data(repo(&s)?.adjust_points(&a, x).await?)
}

async fn generate(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(x): JsonBody<Generate>,
) -> Api {
    require_perm(&a, "dnsr1:exchange:code:add")?;
    data(repo(&s)?.generate_codes(&a, x).await?)
}
#[derive(Deserialize)]
struct Redeem {
    code: String,
}
async fn redeem(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(x): JsonBody<Redeem>,
) -> Api {
    data(repo(&s)?.redeem_code(&a, &x.code).await?)
}
