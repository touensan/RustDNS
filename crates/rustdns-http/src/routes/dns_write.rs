use super::*;
use axum::{extract::FromRequestParts, http::{StatusCode, request::Parts}, response::{IntoResponse, Response}};
use rustdns_core::{dns_models::*, spi::{CdnEnsureSiteReq, CdnCertBindReq, RiskInspectionSubmitReq}};
use rustdns_domain::dns::*;

use axum::Extension;
use rustdns_adapters::spi::{Channel, Circuits};
use sha2::{Digest, Sha256};

struct RequireCdn;

impl FromRequestParts<AppState> for RequireCdn {
    type Rejection = Response;

    async fn from_request_parts(_: &mut Parts, s: &AppState) -> Result<Self, Response> {
        if !s.features.pro_cdn_saas || !s.cdn_provider.is_enabled() {
            return Err((StatusCode::NOT_FOUND, ApiError(AppError::feature_disabled("CDN/SSL 扩展"))).into_response());
        }
        Ok(Self)
    }
}

struct RequireRisk;

impl FromRequestParts<AppState> for RequireRisk {
    type Rejection = Response;

    async fn from_request_parts(_: &mut Parts, s: &AppState) -> Result<Self, Response> {
        if !s.features.pro_risk_saas || !s.risk_provider.is_enabled() {
            return Err((StatusCode::NOT_FOUND, ApiError(AppError::feature_disabled("风险检测扩展"))).into_response());
        }
        Ok(Self)
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/domain/admin/record-types/list", get(list_record_types_admin))
        .route("/dnsr1/domain/admin/record-types", post(create_record_type).put(update_record_type))
        .route("/dnsr1/domain/admin/record-types/{id}", delete(delete_record_type))
        .route("/dnsr1/domain/admin/domains", post(create_domain).put(update_domain))
        .route("/dnsr1/domain/admin/domains/{id}", delete(delete_domain))
        .route("/dnsr1/domain/admin/plans/list", get(list_admin_plans))
        .route("/dnsr1/domain/admin/plans", post(create_plan).put(update_plan))
        .route("/dnsr1/domain/admin/plans/{id}", delete(delete_plan))
        .route("/dnsr1/domain/admin/domain-tags/list", get(list_domain_tags))
        .route("/dnsr1/domain/admin/domain-tags", post(create_domain_tag).put(update_domain_tag))
        .route("/dnsr1/domain/admin/domain-tags/{id}", delete(delete_domain_tag))
        .route("/dnsr1/domain/admin/discount-templates/list", get(list_discount_templates))
        .route("/dnsr1/domain/admin/discount-templates", post(create_discount_template).put(update_discount_template))
        .route("/dnsr1/domain/admin/discount-templates/{id}", delete(delete_discount_template))
        .route("/dnsr1/domain/records", post(user_create))
        .route("/dnsr1/domain/records/{id}", get(dns_read::record).put(user_update).delete(user_delete))
        .route("/dnsr1/domain/records/{id}/pause", post(user_pause))
        .route("/dnsr1/domain/records/{id}/resume", post(user_resume))
        .route("/dnsr1/domain/admin/records", post(admin_create).put(admin_update))
        .route("/dnsr1/domain/admin/records/{id}", get(dns_read::admin_record).delete(admin_delete))
        .route("/dnsr1/domain/admin/records/{id}/ssl", get(admin_ssl).put(admin_set_ssl))
        .route("/dnsr1/domain/admin/records/{id}/pause", post(admin_pause))
        .route("/dnsr1/domain/admin/records/{id}/resume", post(admin_resume))
        .route("/dnsr1/domain/admin/records/{id}/sync-state", post(sync_state))
        .route("/dnsr1/domain/admin/records/{id}/deleted-sync", post(deleted_sync))
        .route("/dnsr1/domain/admin/records/{id}/soft-delete", post(soft_delete_record))
        .route("/dnsr1/domain/records/{id}/renew", post(user_renew))
        .route("/dnsr1/domain/admin/domains/batch", put(batch))
        .route("/dnsr1/domain/admin/domains/aggregate/certificates",post(certificates))
        .route("/dnsr1/domain/admin/domains/aggregate/list", post(aggregate_list))
        .route("/dnsr1/domain/admin/domains/aggregate/sync", post(aggregate_sync))
        .route("/dnsr1/domain/admin/records/{id}/risk-detection", put(risk))
        .route("/dnsr1/domain/admin/records/{id}/review-enabled", put(crate::error::disabled))
        .route("/dnsr1/domain/admin/records/{id}/manual-policy", get(crate::error::disabled).post(crate::error::disabled))
        .route("/dnsr1/public/domains", get(public))
        .layer(Extension(Circuits::default()))
}

pub(super) fn service(s: &AppState) -> DnsService {
    DnsService::new(s.dns_read.clone(), s.dns_write.clone(), s.system.clone(), s.aggregate_dns.clone())
}

fn optional<T: Default + serde::de::DeserializeOwned>(body: &[u8]) -> AppResult<T> {
    if body.is_empty() { Ok(T::default()) } else { serde_json::from_slice(body).map_err(|_| bad()) }
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Note { reason: Option<String>, business_remark: Option<String> }

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Aggregate {
    provider: Option<String>,
    offset: Option<usize>, limit: Option<usize>,
    #[serde(alias = "domainIds")] ids: Option<Vec<String>>,
}

async fn public(State(s): Shared, super::seo::SiteHost(host):super::seo::SiteHost, Q(mut q): Q<PublicDomainsQuery>) -> Api {
    if let Some(repo) = s.billing.as_ref() {
        let Some((tenant,site)) = repo.seo_scope(&host).await? else {
            return data(json!({"rows":[],"total":0,"groupCounts":{"all":0,"paid":0,"free":0,"filed":0,"unfiled":0}}));
        };
        q.tenant_id = tenant;
        q.site_id = site;
    }
    data(service(&s).list_public_domains(&q).await?)
}

async fn batch(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<BatchInput>) -> Api {
    data(service(&s).batch_update_domains(&a, x).await?)
}

async fn aggregate_list(State(s): Shared, RequireAuth(a): RequireAuth, body: bytes::Bytes) -> Api {
    let x: Aggregate = optional(&body)?;
    data(service(&s).list_aggregate_domains(&a, x.provider.as_deref().unwrap_or("dnsmgr"), x.offset.unwrap_or(0), x.limit.unwrap_or(200)).await?)
}

async fn aggregate_sync(State(s): Shared, RequireAuth(a): RequireAuth, body: bytes::Bytes) -> Api {
    let x: Aggregate = optional(&body)?;
    data(service(&s).sync_aggregate_domains(&a, x.provider.as_deref().unwrap_or("dnsmgr"), x.offset.unwrap_or(0), x.limit.unwrap_or(200), x.ids).await?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Ssl { ssl_enabled: bool, #[serde(default)] force_https: bool }

fn provider_error() -> AppError { AppError::ServiceUnavailable("扩展服务不可用".into()) }

async fn ssl(s: &AppState, circuits: &Circuits, a: &AuthContext, id: i64, body: Option<&[u8]>) -> Api {
    let dns = service(s);
    let r = dns.admin_record(a, id, if body.is_some() { "dnsr1:domain:record:edit" } else { "dnsr1:domain:record:list" }).await?;
    let cdn = &s.cdn_provider;
    if !s.features.pro_cdn_saas || !cdn.is_enabled() || !cdn.tenant_enabled(r.tenant_id) {
        if body.is_some() { return Err(AppError::feature_disabled("CDN/SSL 扩展").into()); }
        return data(json!({"sslEnabled":false,"forceHttps":false,"sslStatus":"OFF","available":false}));
    }
    let Some(body) = body else {
        return data(json!({"sslEnabled":r.ssl_enabled,"forceHttps":r.force_https,"sslStatus":r.ssl_status,"available":true}));
    };
    let x: Ssl = serde_json::from_slice(body).map_err(|_| bad())?;
    if x.force_https && !x.ssl_enabled { return Err(bad().into()); }
    if a.impersonator_user_id.is_some() || r.pending_delete_task_id.is_some() || r.record_version == 0 {
        return Err(bad().into());
    }
    let db = s.billing.as_ref().ok_or_else(provider_error)?;
    let tenant = r.tenant_id;
    let code = cdn.provider_code();
    let revision = i64::try_from(r.record_version).map_err(|_| bad())?;
    let binding = circuits.call(Channel::Cdn, code, tenant, cdn.probe(tenant),
        cdn.ensure_site(CdnEnsureSiteReq {
            tenant_id: tenant, fqdn: r.fqdn.clone(), origin_value: r.record_value.clone(), revision,
        })).await.map_err(|_| provider_error())?;
    // Check ownership and persist the binding before using the external id.
    db.bind_extension(a, Channel::Cdn, code, &r, &binding.external_site_id).await?;
    data(circuits.call(Channel::Cdn, code, tenant, cdn.probe(tenant),
        cdn.bind_certificate(CdnCertBindReq {
            tenant_id: tenant, external_site_id: binding.external_site_id,
            ssl_enabled: x.ssl_enabled, force_https: x.force_https,
        })).await.map_err(|_| provider_error())?)
}

async fn risk(_: RequireRisk, State(s): Shared, Extension(circuits): Extension<Circuits>,
    RequireAuth(a): RequireAuth, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    require_perm(&a, "dnsr1:domain:record:risk")?;
    let r = service(&s).admin_record(&a, id, "dnsr1:domain:record:risk").await?;
    let tenant = r.tenant_id;
    let provider = &s.risk_provider;
    if !provider.tenant_enabled(tenant) || a.impersonator_user_id.is_some() ||
        r.pending_delete_task_id.is_some() || r.record_version == 0 {
        return Err(missing().into());
    }
    let note: Note = optional(&body)?;
    if note.reason.as_ref().is_some_and(|s| s.len()>512 || s.chars().any(char::is_control)) {
        return Err(bad().into());
    }
    let db = s.billing.as_ref().ok_or_else(provider_error)?;
    let revision = i64::try_from(r.record_version).map_err(|_| bad())?;
    let code = provider.provider_code();
    let event_id = hex::encode(Sha256::digest(format!("inspection/{code}/{tenant}/{}/{revision}", r.record_no)));
    let receipt = circuits.call(Channel::Inspection, code, tenant, provider.probe(tenant),
        provider.submit_inspection(RiskInspectionSubmitReq {
            tenant_id: tenant, resource_ref: r.record_no.clone(), revision, event_id, reason: note.reason,
        })).await.map_err(|_| provider_error())?;
    db.bind_extension(&a,Channel::Inspection,code,&r,&receipt.external_id).await?;
    data(receipt)
}

async fn list_record_types_admin(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<RecordTypeQuery>, Page(p): Page) -> Api {
    table(service(&s).list_record_types_admin(&a, &q, &p).await?)
}

async fn create_record_type(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<RecordTypeInput>) -> Api {
    data(service(&s).save_record_type(&a, x, false).await?)
}

async fn update_record_type(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<RecordTypeInput>) -> Api {
    data(service(&s).save_record_type(&a, x, true).await?)
}

async fn delete_record_type(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).delete_record_type(&a, id).await?)
}

async fn create_domain(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DomainInput>) -> Api {
    data(service(&s).save_domain(&a, x, false).await?)
}

async fn update_domain(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DomainInput>) -> Api {
    data(service(&s).save_domain(&a, x, true).await?)
}

async fn delete_domain(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).delete_domain(&a, id).await?)
}

async fn list_admin_plans(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<DomainPlanQuery>, Page(p): Page) -> Api {
    table(service(&s).list_admin_plans(&a, &q, &p).await?)
}

async fn create_plan(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DomainPlanInput>) -> Api {
    data(service(&s).save_plan(&a, x, false).await?)
}

async fn update_plan(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DomainPlanInput>) -> Api {
    data(service(&s).save_plan(&a, x, true).await?)
}

async fn delete_plan(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).delete_plan(&a, id).await?)
}

async fn list_domain_tags(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<DomainTagQuery>, Page(p): Page) -> Api {
    table(service(&s).list_domain_tags(&a, &q, &p).await?)
}

async fn create_domain_tag(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DomainTagInput>) -> Api {
    data(service(&s).save_domain_tag(&a, x, false).await?)
}

async fn update_domain_tag(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DomainTagInput>) -> Api {
    data(service(&s).save_domain_tag(&a, x, true).await?)
}

async fn delete_domain_tag(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).delete_domain_tag(&a, id).await?)
}

async fn list_discount_templates(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<DiscountTemplateQuery>, Page(p): Page) -> Api {
    table(service(&s).list_discount_templates(&a, &q, &p).await?)
}

async fn create_discount_template(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DiscountTemplateInput>) -> Api {
    data(service(&s).save_discount_template(&a, x, false).await?)
}

async fn update_discount_template(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<DiscountTemplateInput>) -> Api {
    data(service(&s).save_discount_template(&a, x, true).await?)
}

async fn delete_discount_template(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).delete_discount_template(&a, id).await?)
}

async fn user_create(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<RecordInput>) -> Api {
    data(service(&s).create_user_record(&a, x).await?)
}

async fn user_update(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, JsonBody(x): JsonBody<RecordInput>) -> Api {
    data(service(&s).update_user_record(&a, id, x).await?)
}

async fn user_pause(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    let x: Note = optional(&body)?;
    data(service(&s).pause_user_record(&a, id, x.reason).await?)
}

async fn user_resume(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    let x: Note = optional(&body)?;
    data(service(&s).resume_user_record(&a, id, x.business_remark).await?)
}

async fn user_delete(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).delete_user_record(&a, id).await?)
}

async fn user_renew(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, JsonBody(x): JsonBody<RecordInput>) -> Api {
    data(service(&s).renew_user_record(&a, id, x).await?)
}

async fn admin_create(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<RecordInput>) -> Api {
    data(service(&s).admin_create_record(&a, x).await?)
}

async fn admin_update(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<RecordInput>) -> Api {
    data(service(&s).admin_update_record(&a, x).await?)
}

async fn admin_pause(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    let x: Note = optional(&body)?;
    data(service(&s).admin_pause_record(&a, id, x.reason).await?)
}

async fn admin_resume(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    let x: Note = optional(&body)?;
    data(service(&s).admin_resume_record(&a, id, x.business_remark).await?)
}

async fn admin_delete(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).admin_delete_record(&a, id).await?)
}

async fn admin_ssl(State(s): Shared, Extension(circuits): Extension<Circuits>, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    ssl(&s, &circuits, &a, id, None).await
}

async fn admin_set_ssl(_: RequireCdn, State(s): Shared, Extension(circuits): Extension<Circuits>, RequireAuth(a): RequireAuth, Param(id): Param<i64>, body: bytes::Bytes) -> Api {
    ssl(&s, &circuits, &a, id, Some(&body)).await
}

async fn sync_state(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).admin_sync_state(&a, id).await?)
}

async fn deleted_sync(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).admin_deleted_sync(&a, id).await?)
}

async fn soft_delete_record(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(service(&s).admin_soft_delete_record(&a, id).await?)
}

#[derive(Deserialize)]
struct CertificateQuery { id:String, offset:Option<usize> }

async fn certificates(State(s):Shared, RequireAuth(a):RequireAuth, JsonBody(q):JsonBody<CertificateQuery>) -> Api {
    if a.admin_scope()!=rustdns_core::TenantScope::PlatformAdmin || a.impersonator_user_id.is_some() || !a.has_permission("dnsr1:domain:list") {
        return Err(AppError::Forbidden("仅平台管理员可查询证书".into()).into());
    }
    data(s.aggregate_dns.certificates_for_zone(&q.id,q.offset.unwrap_or_default()).await?)
}
