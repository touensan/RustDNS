//! Optional callback endpoints. Neither route is mounted for the default build.
use super::*;
use axum::{
    Extension,
    extract::{DefaultBodyLimit, OriginalUri},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use rustdns_adapters::spi::{Channel, MAX_BODY, verify_event};

pub fn router(s: &AppState) -> Router<AppState> {
    let mut routes = Router::new();
    if s.features.pro_risk_saas && s.risk_provider.is_enabled() {
        routes = routes.route(
            Channel::Inspection.path(),
            post(callback).layer(Extension(Channel::Inspection)),
        );
    }
    if s.features.pro_cdn_saas && s.cdn_provider.is_enabled() {
        routes = routes.route(
            Channel::Cdn.path(),
            post(callback).layer(Extension(Channel::Cdn)),
        );
    }
    routes.layer(DefaultBodyLimit::max(MAX_BODY))
}

async fn callback(
    State(s): Shared,
    Extension(channel): Extension<Channel>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    raw: bytes::Bytes,
) -> Response {
    if uri.query().is_some() || headers.contains_key("content-encoding") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let provider = match channel {
        Channel::Inspection if s.features.pro_risk_saas && s.risk_provider.is_enabled() => {
            s.risk_provider.provider_code()
        }
        Channel::Cdn if s.features.pro_cdn_saas && s.cdn_provider.is_enabled() => {
            s.cdn_provider.provider_code()
        }
        _ => return crate::error::disabled().await,
    };
    let event = verify_event(
        channel,
        provider,
        uri.path(),
        &headers,
        &raw,
        chrono::Utc::now().timestamp(),
        |tenant, kid| match channel {
            Channel::Inspection if s.risk_provider.tenant_enabled(tenant) => {
                s.risk_provider.callback_key(tenant, kid)
            }
            Channel::Cdn if s.cdn_provider.tenant_enabled(tenant) => {
                s.cdn_provider.callback_key(tenant, kid)
            }
            _ => None,
        },
    );
    let Ok(event) = event else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(db) = s.billing else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    match db.queue_extension_event(&event).await {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(AppError::Conflict(_)) => StatusCode::CONFLICT,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
    .into_response()
}
