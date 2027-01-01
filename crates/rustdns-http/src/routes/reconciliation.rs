use super::*;
use rustdns_db::MySqlRepo;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/points/admin/reconciliation/list", get(list))
        .route(
            "/dnsr1/points/admin/reconciliation/{ledgerId}/resolve",
            post(resolve),
        )
}

fn repo(s: &AppState) -> AppResult<&MySqlRepo> {
    s.billing
        .as_deref()
        .ok_or_else(|| AppError::ServiceUnavailable("积分服务不可用".into()))
}

#[derive(Deserialize)]
struct Filter {
    status: Option<String>,
}

async fn list(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(f): Q<Filter>,
    Page(page): Page,
) -> Api {
    require_perm(&a, "dnsr1:points:ledger:list")?;
    table(
        repo(&s)?
            .dns_charge_list(&a, f.status.as_deref(), &page)
            .await?,
    )
}

#[derive(Deserialize)]
struct Decision {
    decision: String,
    reason: String,
}

async fn resolve(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Param(id): Param<i64>,
    JsonBody(d): JsonBody<Decision>,
) -> Api {
    require_perm(&a, "dnsr1:points:ledger:adjust")?;
    let reversal = repo(&s)?
        .resolve_dns_charge(&a, id, &d.decision, &d.reason)
        .await?;
    data(json!({"ledgerId":id,"reversalId":reversal,"decision":d.decision}))
}
