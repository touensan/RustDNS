use super::*;
use chrono::{DateTime, Utc};
use rustdns_domain::ApiKeyService;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/api-key", get(status).post(generate).delete(disable))
        .route("/dnsr1/api-key/reset", post(reset))
        .route("/dnsr1/api-keys", get(list).post(create))
        .route("/dnsr1/api-keys/{id}", put(update).delete(revoke))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Key {
    name: String, scopes: Vec<String>,
    domain_ids: Option<Vec<i64>>, record_ids: Option<Vec<i64>>,
    #[serde(default, with = "rustdns_core::serde_dt::option")]
    expires_at: Option<DateTime<Utc>>,
}

async fn list(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(ApiKeyService::new(s.api_keys).list_keys(&a).await?)
}

async fn create(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<Key>) -> Api {
    data(ApiKeyService::new(s.api_keys).create_key(&a, &x.name, x.scopes, x.domain_ids, x.record_ids, x.expires_at).await?)
}

async fn update(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, JsonBody(x): JsonBody<Key>) -> Api {
    data(ApiKeyService::new(s.api_keys).update_key(&a, id, &x.name, x.scopes, x.domain_ids, x.record_ids, x.expires_at).await?)
}

async fn revoke(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(ApiKeyService::new(s.api_keys).revoke_key(&a, id).await?)
}

async fn status(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let key = ApiKeyService::new(s.api_keys).legacy_status(&a).await?;
    data(json!({"enabled":key.is_some(),"keyPrefix":key.as_ref().map(|k| &k.key_prefix),"key":key}))
}

async fn generate(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(ApiKeyService::new(s.api_keys).legacy_generate(&a, false).await?)
}

async fn reset(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(ApiKeyService::new(s.api_keys).legacy_generate(&a, true).await?)
}

async fn disable(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(ApiKeyService::new(s.api_keys).legacy_disable(&a).await?)
}
