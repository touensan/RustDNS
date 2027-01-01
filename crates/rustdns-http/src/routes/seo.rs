use super::*;
use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{header, request::Parts},
    response::Response,
};

use rustdns_domain::seo::{canonical_host, string};
use std::net::{IpAddr, SocketAddr};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/public/portal", get(portal))
        .route("/dnsr1/public/visit", post(visit))
        .layer(axum::middleware::map_response(
            |mut r: Response| async move {
                r.headers_mut()
                    .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
                r.headers_mut()
                    .append(header::VARY, "Host, X-Forwarded-Host".parse().unwrap());
                r
            },
        ))
}

fn primary(origin: Option<&str>, host: &str) -> bool {
    match origin {
        Some(raw) => url::Url::parse(raw)
            .ok()
            .and_then(|u| canonical_host(u.host_str()?).ok())
            .is_some_and(|h| h == host),
        None => {
            host == "localhost"
                || host
                    .parse::<IpAddr>()
                    .is_ok_and(|ip| ip.to_canonical().is_loopback())
        }
    }
}

// Empty is an internal sentinel reserved for a verified primary authority.
pub struct SiteHost(pub String);
impl FromRequestParts<AppState> for SiteHost {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, s: &AppState) -> Result<Self, ApiError> {
        let trusted = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .is_some_and(|peer| {
                s.config
                    .trusted_proxies
                    .iter()
                    .filter_map(|p| p.parse::<IpAddr>().ok())
                    .any(|p| p.to_canonical() == peer.0.ip().to_canonical())
            });
        let name = if trusted && parts.headers.contains_key("x-forwarded-host") {
            "x-forwarded-host"
        } else {
            "host"
        };
        let mut values = parts.headers.get_all(name).iter();
        let raw = match values.next() {
            Some(value) => value.to_str().map_err(|_| bad())?,
            None => match parts.uri.authority() {
                Some(value) => value.as_str(),
                None if s.billing.is_none() => return Ok(SiteHost(String::new())),
                None => return Err(bad().into()),
            },
        };
        if values.next().is_some() {
            return Err(bad().into());
        }
        let host = canonical_host(raw)?;
        Ok(Self(if primary(s.config.origin.as_deref(), &host) {
            String::new()
        } else {
            host
        }))
    }
}

async fn portal(State(s): Shared, SiteHost(host): SiteHost) -> Api {
    let mut payload = s.portal_read.get_public_portal(Some(&host)).await?;
    payload.features = s.features;
    let template = match payload.template.as_str() {
        "default" | "dark" | "clean" => payload.template.as_str(),
        _ => "clean",
    };
    let mut result = json!(payload);
    result["template"] = json!({"code":template});
    data(result)
}
async fn visit(
    State(s): Shared,
    SiteHost(host): SiteHost,
    headers: axum::http::HeaderMap,
    body: bytes::Bytes,
) -> Api {
    if body.len() > 16384 {
        return Err(bad().into());
    }
    let v: Value = if body.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(&body).map_err(|_| bad())?
    };
    if !v.is_object() {
        return Err(bad().into());
    }
    let source = url::Url::parse(string(&v, "referrer"))
        .ok()
        .and_then(|u| canonical_host(u.host_str()?).ok())
        .unwrap_or_default();
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let recorded = if ["bot", "spider", "crawler"].iter().any(|k| ua.contains(k)) {
        false
    } else if let Some(db) = s.billing {
        db.portal_visit(&host, &v, &source).await?
    } else {
        false
    };
    data(json!({"recorded":recorded}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restrict_primary_host() {
        assert!(primary(None, "127.0.0.1"));
        assert!(primary(None, "::1"));
        assert!(!primary(None, "unknown.invalid"));
        let origin = Some("https://Primary.example:4443");
        assert!(primary(origin, "primary.example"));
        assert!(!primary(origin, "localhost"));
        assert!(!primary(origin, "primary.example.attacker.invalid"));
    }
}
