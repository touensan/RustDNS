//! DNS business services shared by the console and external APIs.
#![forbid(unsafe_code)]

pub mod validator;
pub mod dns;
pub mod api_key;
pub mod open_api;
pub mod proxy;

pub use api_key::ApiKeyService;
pub use dns::DnsService;
pub use open_api::OpenLegacyApiService;
pub use proxy::ProxyService;

use rustdns_core::{AppError, AppResult, AuthContext};

fn require(a: &AuthContext, permission: &str) -> AppResult<()> {
    a.has_permission(permission).then_some(()).ok_or_else(denied)
}
fn denied() -> AppError { AppError::Forbidden("没有访问权限".into()) }
fn missing() -> AppError { AppError::NotFound("数据不存在".into()) }
fn bad() -> AppError { AppError::BadRequest("参数无效".into()) }

fn tenant(a: &AuthContext, requested: Option<i64>) -> AppResult<i64> {
    let id = requested.unwrap_or(a.tenant_id);
    (id >= 0 && a.can_access_tenant(id)).then_some(id).ok_or_else(denied)
}

fn required(value: &str, max: usize) -> AppResult<String> {
    let s = value.trim();
    (!s.is_empty() && s.chars().count() <= max && !value.chars().any(char::is_control))
        .then(|| s.to_owned()).ok_or_else(bad)
}

pub mod billing;
pub mod seo;
pub mod mail;
