use super::*;
use super::seo::SiteHost;
use axum::{body::Body, http::{HeaderMap, Method, StatusCode, Uri, header}, response::{IntoResponse, Response}};
use percent_encoding::percent_decode_str;
use std::path::Path;
use tokio::fs;
use uuid::Uuid;
use crate::error;

async fn writable(dir: &Path) -> bool {
    let path = dir.join(format!(".ready-{}", Uuid::new_v4()));
    match fs::OpenOptions::new().create_new(true).write(true).open(&path).await {
        Ok(file) => { drop(file); fs::remove_file(path).await.is_ok() }
        Err(_) => false,
    }
}

pub async fn ready(State(s): Shared) -> Response {
    let mut status = s.bootstrap.check_ready().await.unwrap_or(ReadyStatus {
        db_ok: false, migration_version: 0, installed: false, data_dir_ok: false,
    });
    status.data_dir_ok = writable(&s.config.data_dir).await;
    let code = if status.db_ok && status.installed && status.migration_version > 0 && status.data_dir_ok {
        StatusCode::OK
    } else { StatusCode::SERVICE_UNAVAILABLE };
    (code, Json(status)).into_response()
}

fn safe(path: &str) -> bool {
    !path.starts_with('/') && !path.contains(['\0','\\',':'])
        && !path.split('/').any(|p| matches!(p, "." | "..") || p.starts_with('.'))
}

async fn read(root: &Path, path: &str) -> Option<Vec<u8>> {
    if !safe(path) || fs::symlink_metadata(root).await.ok()?.is_symlink() { return None; }
    let root = fs::canonicalize(root).await.ok()?;
    let target = fs::canonicalize(root.join(path)).await.ok()?;
    if !target.starts_with(&root) || !fs::metadata(&target).await.ok()?.is_file() { return None; }
    fs::read(target).await.ok()
}

fn response(path: &str, buf: Vec<u8>) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    ([(header::CONTENT_TYPE, mime.essence_str()), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")],
        Body::from(buf)).into_response()
}

pub async fn profile(State(s): Shared, Param(path): Param<String>) -> Response {
    match read(&s.config.public_uploads_dir(), &path).await {
        Some(buf) => {
            let mut r = response(&path, buf);
            r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, "default-src 'none'; sandbox".parse().unwrap());
            r
        }
        None => error::missing().await,
    }
}

fn accepts(headers: &HeaderMap, name: header::HeaderName, target: &str) -> bool {
    headers.get_all(name).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(',')).any(|part| {
        let mut fields = part.split(';').map(str::trim);
        fields.next().is_some_and(|s| s.eq_ignore_ascii_case(target)) &&
            !fields.any(|f| f.strip_prefix("q=").is_some_and(|q| q.parse::<f32>().unwrap_or(0.0) <= 0.0))
    })
}

async fn asset(dir: &Path, path: &str, gzip: bool) -> Option<Response> {
    let compressed = if gzip { read(dir, &format!("{path}.gz")).await } else { None };
    let mut res = if let Some(buf) = compressed {
        let mut r = response(path, buf);
        r.headers_mut().insert(header::CONTENT_ENCODING, "gzip".parse().unwrap());
        r
    } else { response(path, read(dir, path).await?) };
    res.headers_mut().insert(header::VARY, "Accept-Encoding".parse().unwrap());
    Some(res)
}

fn is_known_spa_history_route(path: &str) -> bool {
    matches!(
        path,
        "system/user" | "system/role" | "system/menu" | "system/dept" | "system/post"
            | "system/dict" | "system/config" | "system/notice" | "system/user/profile"
            | "monitor/job" | "monitor/online" | "monitor/operlog" | "monitor/logininfor" | "monitor/server"
    ) || path.starts_with("system/dict-data/")
        || path.starts_with("system/role-auth/")
        || path.starts_with("system/user-auth/")
}

/// Public entry pages. Monitors and link previews often send `*/*` or no Accept header.
pub async fn entry_page(state: State<AppState>, host: SiteHost, mut headers: HeaderMap) -> Response {
    headers.insert(header::ACCEPT, header::HeaderValue::from_static("text/html"));
    spa_page(state, host, headers).await
}

pub async fn spa_page(State(s): Shared, SiteHost(host):SiteHost, headers: HeaderMap) -> Response {
    if let Some(db)=s.billing.as_ref() && !host.is_empty() && !matches!(db.seo_scope(&host).await,Ok(Some(_))) {
        return error::missing().await;
    }
    if !accepts(&headers, header::ACCEPT, "text/html") {
        return error::wrong_method().await;
    }
    let gzip = accepts(&headers, header::ACCEPT_ENCODING, "gzip");
    match asset(&s.config.public_dir, "index.html", gzip).await {
        Some(r) => r,
        None => error::missing().await,
    }
}

pub async fn serve(State(s): Shared, SiteHost(host):SiteHost, method: Method, uri: Uri, headers: HeaderMap) -> Response {
    let Ok(decoded) = percent_decode_str(uri.path()).decode_utf8() else { return error::missing().await };
    let path = decoded.strip_prefix('/').unwrap_or(decoded.as_ref());
    if !matches!(method, Method::GET | Method::HEAD) || !safe(path)
        || (path != "dnsr1/frontend/static/img/user.png"
            && matches!(path.split('/').next(), Some("prod-api" | "open-api" | "api" | "profile" | "dnsr1" | "common"))) {
        return error::missing().await;
    }
    if matches!(path.split('/').next(), Some("system" | "monitor")) && !is_known_spa_history_route(path) {
        return error::missing().await;
    }
    let gzip = accepts(&headers, header::ACCEPT_ENCODING, "gzip");
    let publication=path.is_empty() || path.ends_with(".html") || matches!(path,"robots.txt"|"sitemap.xml"|"rss.xml");
    if (publication || Path::new(path).extension().is_none()) && !host.is_empty()
        && let Some(db)=s.billing.as_ref() {
        match db.seo_scope(&host).await {
            Ok(Some((_,None))) => (),
            Ok(_) => return error::missing().await,
            Err(_) => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
        }
    }
    let dir = &s.config.public_dir;
    if !path.is_empty() && let Some(r) = asset(dir, path, gzip).await { return r; }
    if Path::new(path).extension().is_none() && !path.starts_with("static/")
        && (matches!(path, "" | "forgot" | "portal") || accepts(&headers, header::ACCEPT, "text/html"))
        && let Some(r) = asset(dir, "index.html", gzip).await { return r; }
    error::missing().await
}
