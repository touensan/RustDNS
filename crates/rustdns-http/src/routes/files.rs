use super::*;
use axum::{http::header, response::{IntoResponse, Response}};
use std::path::Path;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use axum::extract::{DefaultBodyLimit, FromRequest, Multipart, Request};
use chrono::Utc;
use tokio::{fs, io::{AsyncReadExt, AsyncWriteExt}};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/common/upload", post(upload))
        .route("/common/uploads", post(uploads))
        .route("/common/download", get(download))
        .route("/common/download/resource", get(resource))
        .route("/system/user/profile/avatar", post(avatar))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
}

struct Form(Multipart);

impl FromRequest<AppState> for Form {
    type Rejection = ApiError;
    async fn from_request(req: Request, state: &AppState) -> Result<Self, ApiError> {
        Ok(Self(Multipart::from_request(req, state).await.map_err(|_| bad())?))
    }
}

fn io(e: std::io::Error) -> AppError { AppError::Internal(e.to_string()) }

type Upload = (String,String,String);

async fn collect(form: Form, field_name: &str) -> AppResult<Vec<(String,String,bytes::Bytes)>> {
    let mut files = Vec::new();
    let mut form = form.0;
    while let Some(field) = form.next_field().await.map_err(|_| bad())? {
        if field.name() != Some(field_name) { continue; }
        let name = field.file_name().ok_or_else(bad)?.rsplit(['/','\\']).next().ok_or_else(bad)?.to_owned();
        if files.len() >= 20 || name.len()>255 || name.chars().any(char::is_control) ||
            (field_name=="files" && name.contains(',')) { return Err(bad()); }
        let ext = name.rsplit_once('.').ok_or_else(bad)?.1.to_ascii_lowercase();
        let bytes = field.bytes().await.map_err(|_| bad())?;
        let valid = match ext.as_str() {
            "jpg" | "jpeg" => bytes.starts_with(b"\xff\xd8\xff"),
            "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            "gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
            "webp" => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(&b"WEBP"[..]),
            _ => false,
        };
        if !valid { return Err(AppError::BadRequest("仅支持 JPG、PNG、GIF 和 WebP 图片".into())); }
        files.push((name,ext,bytes));
        if field_name != "files" { break; }
    }
    if files.is_empty() { return Err(bad()); }
    Ok(files)
}

async fn write_upload(s: &AppState, (name,ext,bytes): (String,String,bytes::Bytes)) -> AppResult<Upload> {
        let root = s.config.public_uploads_dir();
        let day = Utc::now().format("%Y/%m/%d").to_string();
        let mut dir = root.clone();
        for part in std::iter::once("").chain(day.split('/')) {
            if !part.is_empty() { dir.push(part); }
            match fs::create_dir(&dir).await {
                Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(io(e)),
                _ => {}
            }
            if !fs::symlink_metadata(&dir).await.map_err(io)?.is_dir() { return Err(bad()); }
        }
        let dir = fs::canonicalize(dir).await.map_err(io)?;
        if !dir.starts_with(fs::canonicalize(root).await.map_err(io)?) { return Err(bad()); }
        let file = format!("{}.{ext}", Uuid::new_v4().simple());
        let target = dir.join(&file);
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        opts.custom_flags(libc::O_NOFOLLOW);
        let mut out = opts.open(&target).await.map_err(io)?;
        if let Err(e) = async { out.write_all(&bytes).await?; out.flush().await }.await {
            let _ = fs::remove_file(target).await;
            return Err(io(e));
        }
        Ok((format!("/profile/{day}/{file}"), file, name))
}

async fn store(s: &AppState, form: Form, field_name: &str) -> AppResult<Upload> {
    let file = collect(form,field_name).await?.pop().ok_or_else(bad)?;
    write_upload(s,file).await
}

async fn upload(State(s): Shared, _: RequireAuth, form: Form) -> Api {
    let (path,file,name) = store(&s, form, "file").await?;
    extra(json!({"url":path,"fileName":path,"newFileName":file,"originalFilename":name}))
}

async fn avatar(State(s): Shared, RequireAuth(a): RequireAuth, form: Form) -> Api {
    let (path,_,_) = store(&s, form, "avatarfile").await?;
    s.system.update_user_avatar(a.user_id, &path).await?;
    extra(json!({"imgUrl":path}))
}

async fn uploads(State(s): Shared, _: RequireAuth, form: Form) -> Api {
    // Validate the entire bounded batch before making any file visible.
    let mut paths: Vec<String> = Vec::new();
    let mut names = Vec::new();
    let mut files = Vec::new();
    for upload in collect(form,"files").await? {
        match write_upload(&s,upload).await {
            Ok((path,file,name)) => {
                paths.push(path);
                names.push(name);
                files.push(file);
            }
            Err(err) => {
                for path in paths {
                    if let Some(rel) = path.strip_prefix("/profile/") {
                        let _ = fs::remove_file(s.config.public_uploads_dir().join(rel)).await;
                    }
                }
                return Err(err.into());
            }
        }
    }
    let joined = paths.join(",");
    extra(json!({"urls":joined,"fileNames":joined,"newFileNames":files.join(","),"originalFilenames":names.join(",")}))
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Download { file_name: String, #[serde(default)] delete: bool }

#[derive(Deserialize)]
struct Resource { resource: String }

fn safe_segment(segment: &str) -> bool {
    !segment.is_empty() && segment.len()<=255 && !segment.starts_with('.')
        && !segment.contains(['/', '\\', ':', '\0']) && !segment.chars().any(char::is_control)
}

async fn attachment(root: &Path, path: &str, remove: bool) -> Result<Response,ApiError> {
    let mut target = root.to_path_buf();
    if path.len()>1024 || !path.split('/').all(safe_segment) { return Err(bad().into()); }
    for part in path.split('/') {
        if !fs::symlink_metadata(&target).await.map_err(|_| missing())?.is_dir() {
            return Err(missing().into());
        }
        target.push(part);
    }
    let canonical_root = fs::canonicalize(root).await.map_err(|_| missing())?;
    let canonical_target = fs::canonicalize(&target).await.map_err(|_| missing())?;
    if !canonical_target.starts_with(&canonical_root) {
        return Err(missing().into());
    }
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    opts.custom_flags(libc::O_NOFOLLOW);
    let handle = opts.open(&target).await.map_err(|_| missing())?;
    let meta = handle.metadata().await.map_err(|_| missing())?;
    if !meta.is_file() || meta.len() > 32 * 1024 * 1024 { return Err(missing().into()); }
    let mut buf = Vec::with_capacity((meta.len() as usize).min(1024 * 1024));
    let mut limited = handle.take(32 * 1024 * 1024 + 1);
    limited.read_to_end(&mut buf).await.map_err(|_| missing())?;
    if buf.len() > 32 * 1024 * 1024 { return Err(missing().into()); }
    drop(limited);
    let name = path.rsplit('/').next().ok_or_else(bad)?;
    let encoded = utf8_percent_encode(name,NON_ALPHANUMERIC).to_string();
    let disposition = format!("attachment; filename*=UTF-8''{encoded}");
    if remove { fs::remove_file(target).await.map_err(io)?; }
    Ok(([
        (header::CONTENT_TYPE, "application/octet-stream"),
        (header::CONTENT_DISPOSITION, disposition.as_str()),
        (header::CACHE_CONTROL, "private, no-store"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::HeaderName::from_static("download-filename"), encoded.as_str()),
    ],buf).into_response())
}

async fn download(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Download>) -> Result<Response,ApiError> {
    if !safe_segment(&q.file_name) { return Err(bad().into()); }
    // A one-time export is private to the account that prepared it.
    attachment(&s.config.data_dir, &format!("private/downloads/{}/{}",a.user_id,q.file_name),q.delete).await
}

async fn resource(State(s): Shared, _: RequireAuth, Q(q): Q<Resource>) -> Result<Response,ApiError> {
    let path = q.resource.strip_prefix("/profile/").ok_or_else(bad)?;
    attachment(&s.config.public_uploads_dir(),path,false).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn download_rejects_non_file_names() {
        for name in ["", ".", "..", ".env", "sub/file", "a\\b", "c:file", "a\nb"] {
            assert!(!safe_segment(name));
        }
        assert!(safe_segment("用户.xlsx"));
    }
}
