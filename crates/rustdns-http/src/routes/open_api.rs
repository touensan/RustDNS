use super::*;
use axum::http::HeaderMap;
use rustdns_domain::{OpenLegacyApiService, dns::RecordInput, open_api::Action};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/open-api/v1/balance", get(open_balance))
        .route("/open-api/v1/domains", get(open_domains))
        .route("/open-api/v1/domains/{domainId}/plans", get(open_plans))
        .route("/open-api/v1/record-types", get(open_types))
        .route("/open-api/v1/records", get(open_records).post(open_create))
        .route("/open-api/v1/records/{id}", get(open_record).put(open_update).delete(open_delete))
        .route("/open-api/v1/records/{id}/renew", post(open_renew))
        .route("/api/domain_name/api/user/getuserpoints", post(legacy_balance))
        .route("/api/domain_name/api/domain_name/getdomainnamelist", post(legacy_domains))
        .route("/api/domain_name/api/domain_name/getdomainnamesellingpoints", post(legacy_plans))
        .route("/api/domain_name/api/domain_name/typelist", get(legacy_anonymoustypes))
        .route("/api/domain_name/api/domain_name/getdnsrecordlist", post(legacy_records))
        .route("/api/domain_name/api/domain_name/getbyid", post(legacy_record))
        .route("/api/domain_name/api/domain_name/addanalysis", post(legacy_create))
        .route("/api/domain_name/api/domain_name/updateanalysis", post(legacy_update))
        .route("/api/domain_name/api/domain_name/renewal", post(legacy_renew))
        .route("/api/domain_name/api/domain_name/prohibitionreasons", post(legacy_reasons))
}

fn service(s: AppState) -> OpenLegacyApiService {
    OpenLegacyApiService::new(dns_write::service(&s), s.api_keys, s.system, s.dns_read, s.dns_write, s.rate_limits)
}

fn key(headers: &HeaderMap) -> &str {
    headers.get("x-api-key").and_then(|v| v.to_str().ok()).unwrap_or_default().trim()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Filter { #[serde(alias = "domainNameId")] domain_id: Option<i64> }

fn legacy(body: &[u8]) -> AppResult<(String, RecordInput)> {
    if body.is_empty() { return Ok((String::new(), RecordInput::default())); }
    let mut value: Value = serde_json::from_slice(body).map_err(|_| bad())?;
    let fields = value.as_object_mut().ok_or_else(bad)?;
    let token = fields.remove("token").and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default();
    if token.is_empty() { return Ok((token, RecordInput::default())); }
    for field in ["id", "recordId", "monthsId", "domainNameId", "domainId", "planId"] {
        if let Some(Value::String(v)) = fields.get(field) {
            let number = v.parse::<i64>().map_err(|_| bad())?;
            fields.insert(field.into(), json!(number));
        }
    }
    Ok((token, serde_json::from_value(value).map_err(|_| bad())?))
}

async fn open_balance(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap) -> Api {
    let token = key(&headers);
    let x = RecordInput::default();
    data(service(s).call(Action::Balance, "/open-api/v1/balance",
        &ip, token, x, None).await?)
}

async fn open_domains(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, Page(p): Page, Q(filter): Q<Filter>) -> Api {
    let token = key(&headers);
    let x = RecordInput { domain_id: filter.domain_id, ..Default::default() };
    data(service(s).call(Action::Domains, "/open-api/v1/domains",
        &ip, token, x, Some(p)).await?)
}

async fn open_plans(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, Param(id): Param<i64>) -> Api {
    let token = key(&headers);
    let x = RecordInput { domain_id: Some(id), ..Default::default() };
    data(service(s).call(Action::Plans, "/open-api/v1/domains/{domainId}/plans",
        &ip, token, x, None).await?)
}

async fn open_types(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap) -> Api {
    let token = key(&headers);
    let x = RecordInput::default();
    data(service(s).call(Action::Types, "/open-api/v1/record-types",
        &ip, token, x, None).await?)
}

async fn open_records(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, Page(p): Page, Q(filter): Q<Filter>) -> Api {
    let token = key(&headers);
    let x = RecordInput { domain_id: filter.domain_id, ..Default::default() };
    data(service(s).call(Action::Records, "/open-api/v1/records",
        &ip, token, x, Some(p)).await?)
}

async fn open_record(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, Param(id): Param<i64>) -> Api {
    let token = key(&headers);
    let x = RecordInput { id: Some(id), ..Default::default() };
    data(service(s).call(Action::Record, "/open-api/v1/records/{id}",
        &ip, token, x, None).await?)
}

async fn open_create(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, body: bytes::Bytes) -> Api {
    let token = key(&headers);
    let x = if token.is_empty() { RecordInput::default() } else {
        serde_json::from_slice::<RecordInput>(&body).map_err(|_| bad())?
    };
    data(service(s).call(Action::Create, "/open-api/v1/records",
        &ip, token, x, None).await?)
}

async fn open_update(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    let token = key(&headers);
    let mut x = if token.is_empty() { RecordInput::default() } else {
        serde_json::from_slice::<RecordInput>(&body).map_err(|_| bad())?
    };
    x.id = Some(id);
    data(service(s).call(Action::Update, "/open-api/v1/records/{id}",
        &ip, token, x, None).await?)
}

async fn open_delete(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, Param(id): Param<i64>) -> Api {
    let token = key(&headers);
    let x = RecordInput { id: Some(id), ..Default::default() };
    data(service(s).call(Action::Delete, "/open-api/v1/records/{id}",
        &ip, token, x, None).await?)
}

async fn open_renew(State(s): Shared, Peer(ip, _): Peer, headers: HeaderMap, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    let token = key(&headers);
    let mut x = if token.is_empty() { RecordInput::default() } else {
        serde_json::from_slice::<RecordInput>(&body).map_err(|_| bad())?
    };
    x.id = Some(id);
    data(service(s).call(Action::Renew, "/open-api/v1/records/{id}/renew",
        &ip, token, x, None).await?)
}

async fn legacy_balance(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Balance, "/api/domain_name/api/user/getuserpoints",
        &ip, &token, x, None).await?)
}

async fn legacy_domains(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Domains, "/api/domain_name/api/domain_name/getdomainnamelist",
        &ip, &token, x, None).await?)
}

async fn legacy_plans(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Plans, "/api/domain_name/api/domain_name/getdomainnamesellingpoints",
        &ip, &token, x, None).await?)
}

async fn legacy_anonymoustypes(State(s): Shared, Peer(ip, _): Peer) -> Api {
    let (token, x) = (String::new(), RecordInput::default());
    data(service(s).call(Action::AnonymousTypes, "/api/domain_name/api/domain_name/typelist",
        &ip, &token, x, None).await?)
}

async fn legacy_records(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Records, "/api/domain_name/api/domain_name/getdnsrecordlist",
        &ip, &token, x, None).await?)
}

async fn legacy_record(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Record, "/api/domain_name/api/domain_name/getbyid",
        &ip, &token, x, None).await?)
}

async fn legacy_create(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Create, "/api/domain_name/api/domain_name/addanalysis",
        &ip, &token, x, None).await?)
}

async fn legacy_update(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Update, "/api/domain_name/api/domain_name/updateanalysis",
        &ip, &token, x, None).await?)
}

async fn legacy_renew(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Renew, "/api/domain_name/api/domain_name/renewal",
        &ip, &token, x, None).await?)
}

async fn legacy_reasons(State(s): Shared, Peer(ip, _): Peer, body: bytes::Bytes) -> Api {
    let (token, x) = legacy(&body)?;
    data(service(s).call(Action::Reasons, "/api/domain_name/api/domain_name/prohibitionreasons",
        &ip, &token, x, None).await?)
}
