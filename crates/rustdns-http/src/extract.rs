use axum::{Json, extract::{ConnectInfo, FromRequest, FromRequestParts, Path, Query, Request},
    http::{header, request::Parts}};
use rustdns_core::{AppError, AppResult, AuthContext, TenantScope};
use serde::de::DeserializeOwned;
use std::net::{IpAddr, SocketAddr};
use crate::{AppState, error::ApiError};

pub struct JsonBody<T>(pub T);
pub struct Q<T>(pub T);
pub struct Param<T>(pub T);
pub struct RequireAuth(pub AuthContext);
pub struct Peer(pub String, pub String);

fn invalid() -> ApiError { ApiError(AppError::BadRequest("请求参数格式错误".into())) }

impl<T: DeserializeOwned + Send> FromRequest<AppState> for JsonBody<T> {
    type Rejection = ApiError;
    async fn from_request(req: Request, state: &AppState) -> Result<Self, ApiError> {
        Json::<T>::from_request(req, state).await.map(|Json(v)| Self(v)).map_err(|_| invalid())
    }
}

impl<T: DeserializeOwned + Send + 'static> FromRequestParts<AppState> for Q<T> {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        Query::<T>::from_request_parts(parts, state).await.map(|Query(v)| Self(v)).map_err(|_| invalid())
    }
}

pub(crate) struct Page(pub rustdns_core::PageQuery);

impl FromRequestParts<AppState> for Page {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let Q(page) = Q::<rustdns_core::PageQuery>::from_request_parts(parts, state).await?;
        page.clamped_page_num().checked_mul(page.clamped_page_size()).ok_or_else(invalid)?;
        Ok(Self(page))
    }
}

impl<T: DeserializeOwned + Send + 'static> FromRequestParts<AppState> for Param<T> {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        Path::<T>::from_request_parts(parts, state).await.map(|Path(v)| Self(v)).map_err(|_| invalid())
    }
}

impl FromRequestParts<AppState> for Peer {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|v| v.0.ip().to_canonical());
        let ip = peer.map(|peer_ip| {
            let is_trusted = |candidate: IpAddr| {
                let c = candidate.to_canonical();
                state.config.trusted_proxies.iter()
                    .filter_map(|s| s.parse::<IpAddr>().ok()).any(|p| p.to_canonical() == c)
            };
            if !is_trusted(peer_ip) { return peer_ip; }
            let forwarded: Vec<IpAddr> = parts.headers.get_all("x-forwarded-for").iter()
                .filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(','))
                .filter_map(|s| s.trim().parse::<IpAddr>().ok().map(|a| a.to_canonical()))
                .collect();
            // Walk right-to-left skipping trusted proxies to resist client-injected leftmost XFF headers.
            let from_xff = forwarded.into_iter().rev().find(|&addr| !is_trusted(addr));
            from_xff
                .or_else(|| parts.headers.get("x-real-ip")?.to_str().ok()?.trim().parse::<IpAddr>().ok().map(|a| a.to_canonical()).filter(|&a| !is_trusted(a)))
                .unwrap_or(peer_ip).to_canonical()
        }).map(|v| v.to_string()).unwrap_or_default();
        let ua = parts.headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or_default();
        Ok(Self(ip, ua.chars().take(160).collect()))
    }
}

impl FromRequestParts<AppState> for RequireAuth {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let header = parts.headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).unwrap_or_default();
        Ok(Self(state.auth.authenticate(header).await?))
    }
}

fn guard(ok: bool) -> AppResult<()> {
    ok.then_some(()).ok_or_else(|| AppError::Forbidden("没有访问权限".into()))
}

pub fn require_perm(a: &AuthContext, perm: &str) -> AppResult<()> { guard(a.has_permission(perm)) }
pub fn require_any_perm(a: &AuthContext, perms: &[&str]) -> AppResult<()> { guard(a.has_any_permission(perms)) }
pub fn require_admin(a: &AuthContext) -> AppResult<()> { guard(a.is_admin()) }
pub(crate) fn platform(a: &AuthContext) -> AppResult<()> { guard(a.admin_scope() == TenantScope::PlatformAdmin) }
