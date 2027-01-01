use super::*;
use axum::{
    Form,
    extract::{FromRequest, Request},
    http::header,
    response::{IntoResponse, Response},
};
use rustdns_db::{
    MySqlRepo,
    jobs::{JobFilter, JobInput},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/monitor/job/list", get(list::<false>))
        .route("/monitor/job/export", post(export::<false>))
        .route(
            "/monitor/job/{ids}",
            get(detail::<false>).delete(remove::<false>),
        )
        .route("/monitor/job", post(save::<false>).put(save::<true>))
        .route("/monitor/job/changeStatus", put(status))
        .route("/monitor/job/run", put(run))
        .route("/monitor/jobLog/list", get(list::<true>))
        .route("/monitor/jobLog/export", post(export::<true>))
        .route(
            "/monitor/jobLog/{ids}",
            get(detail::<true>).delete(remove::<true>),
        )
        .route("/monitor/jobLog/clean", delete(clean))
}
fn repo(s: &AppState) -> AppResult<&MySqlRepo> {
    s.billing.as_deref().ok_or_else(missing)
}
async fn list<const LOG: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<JobFilter>,
    Page(p): Page,
) -> Api {
    table(repo(&s)?.jobs_list(&a, LOG, &q, Some(&p)).await?)
}
async fn detail<const LOG: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Param(id): Param<i64>,
) -> Api {
    data(found(repo(&s)?.job_detail(&a, LOG, id).await?)?)
}
async fn save<const EDIT: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(mut x): JsonBody<JobInput>,
) -> Api {
    if !EDIT && x.status.is_empty() {
        x.status = "1".into();
    }
    repo(&s)?.save_job(&a, &x, EDIT).await?;
    ok()
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Command {
    job_id: i64,
    #[serde(default)]
    status: String,
}
async fn status(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(x): JsonBody<Command>,
) -> Api {
    repo(&s)?.set_job_status(&a, x.job_id, &x.status).await?;
    ok()
}
async fn run(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(x): JsonBody<Command>) -> Api {
    repo(&s)?.run_job(&a, x.job_id).await?;
    ok()
}
async fn remove<const LOG: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Param(raw): Param<String>,
) -> Api {
    let ids = raw
        .split(',')
        .map(|s| s.parse::<i64>().ok().filter(|n| *n > 0).ok_or_else(bad))
        .collect::<AppResult<Vec<_>>>()?;
    repo(&s)?.remove_jobs(&a, LOG, Some(&ids)).await?;
    ok()
}
async fn clean(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    repo(&s)?.remove_jobs(&a, true, None).await?;
    ok()
}

pub fn spawn_jobs_worker(state: AppState, mut stop: tokio::sync::watch::Receiver<bool>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        if !state.config.worker.enabled {
            return;
        }
        let Some(db) = state.billing else {
            return;
        };
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(1));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        while !*stop.borrow_and_update() {
            tokio::select! {
                biased;
                _ = stop.changed() => break,
                _ = interval.tick() => {}
            }
            if db.jobs_tick(|| *stop.borrow()).await.is_err() {
                tracing::warn!("housekeeping scheduler tick failed");
            }
        }
    })
}

async fn export<const LOG: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(mut q): Q<JobFilter>,
    request: Request,
) -> Result<Response, ApiError> {
    platform(&a)?;
    require_perm(&a, "monitor:job:export")?;
    if request.headers().contains_key(header::CONTENT_TYPE) {
        let Form(form) = Form::<JobFilter>::from_request(request, &s)
            .await
            .map_err(|_| bad())?;
        for (dst, src) in [
            (&mut q.job_name, form.job_name),
            (&mut q.job_group, form.job_group),
            (&mut q.invoke_target, form.invoke_target),
            (&mut q.status, form.status),
            (&mut q.begin, form.begin),
            (&mut q.end, form.end),
        ] {
            if !src.is_empty() {
                *dst = src;
            }
        }
    }
    let (rows, _) = repo(&s)?.jobs_list(&a, LOG, &q, None).await?;
    let body = tokio::task::spawn_blocking(move || workbook(LOG, &rows))
        .await
        .map_err(|_| AppError::Internal("任务导出失败".into()))?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ),
            (
                header::CONTENT_DISPOSITION,
                if LOG {
                    "attachment; filename=job-log.xlsx"
                } else {
                    "attachment; filename=jobs.xlsx"
                },
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response())
}

// A small fixed OOXML package. All cell values are inline text, including
// untrusted job names beginning with '=', '+' or other formula prefixes.
fn workbook(log: bool, rows: &[Value]) -> Vec<u8> {
    let columns: &[&str] = if log {
        &[
            "jobLogId",
            "jobId",
            "jobName",
            "jobGroup",
            "invokeTarget",
            "jobMessage",
            "status",
            "exceptionInfo",
            "startTime",
            "endTime",
        ]
    } else {
        &[
            "jobId",
            "jobName",
            "jobGroup",
            "invokeTarget",
            "cronExpression",
            "misfirePolicy",
            "concurrent",
            "status",
        ]
    };
    sheet_bytes(columns,rows)
}

pub(super) fn sheet_bytes(columns:&[&str],rows:&[Value])->Vec<u8>{
    let mut sheet = String::from(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#,
    );
    for row in std::iter::once(None).chain(rows.iter().map(Some)) {
        sheet.push_str("<row>");
        for &key in columns {
            let value = match row {
                None => key.to_owned(),
                Some(v) => match &v[key] {
                    Value::String(s) => s.clone(),
                    Value::Null => String::new(),
                    other => other.to_string(),
                },
            };
            sheet.push_str(r#"<c t="inlineStr"><is><t xml:space="preserve">"#);
            sheet.push_str(
                &value
                    .replace(|c:char| c < ' ' && !matches!(c,'\t'|'\n'|'\r'), "")
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;"),
            );
            sheet.push_str("</t></is></c>");
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");
    zip_stored(&[
        (
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
        ),
        (
            "xl/workbook.xml",
            r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Jobs" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
        ("xl/worksheets/sheet1.xml", &sheet),
    ])
}

// Five fixed paths, at most 10,000 rows of bounded fields. Classic ZIP,
// method 0, little-endian sizes known before writing (no data descriptors).
fn zip_stored(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut archive = Vec::new();
    let mut directory = Vec::new();
    for &(path, text) in parts {
        let offset = archive.len() as u32;
        let size = text.len() as u32;
        let mut crc = u32::MAX;
        for byte in text.bytes() {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ if crc & 1 == 1 { 0xedb88320 } else { 0 };
            }
        }
        let mut meta = Vec::new();
        for n in [20u16, 0, 0, 0, 33] {
            meta.extend(n.to_le_bytes());
        }
        for n in [!crc, size, size] {
            meta.extend(n.to_le_bytes());
        }
        meta.extend((path.len() as u16).to_le_bytes());
        meta.extend([0, 0]);
        archive.extend(b"PK\x03\x04");
        archive.extend(&meta);
        archive.extend(path.as_bytes());
        archive.extend(text.as_bytes());
        directory.extend(b"PK\x01\x02");
        directory.extend(20u16.to_le_bytes());
        directory.extend(&meta);
        directory.extend([0; 10]);
        directory.extend(offset.to_le_bytes());
        directory.extend(path.as_bytes());
    }
    let offset = archive.len() as u32;
    let size = directory.len() as u32;
    archive.extend(directory);
    archive.extend(b"PK\x05\x06");
    for n in [0u16, 0, parts.len() as u16, parts.len() as u16] {
        archive.extend(n.to_le_bytes());
    }
    archive.extend(size.to_le_bytes());
    archive.extend(offset.to_le_bytes());
    archive.extend([0, 0]);
    archive
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workbook_keeps_untrusted_content_in_text_cells() {
        let bytes = workbook(false, &[json!({"jobName":"=<f>&"})]);
        assert!(bytes.starts_with(b"PK\x03\x04"));
        assert_eq!(&bytes[bytes.len() - 22..][..4], b"PK\x05\x06");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("=&lt;f&gt;&amp;"));
        assert!(!text.contains("<f>"));
        assert!(text.contains("xl/worksheets/sheet1.xml"));
    }
}
