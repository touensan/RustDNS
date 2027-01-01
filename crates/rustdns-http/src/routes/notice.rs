use super::*;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/system/notice/{noticeId}", get(detail).delete(remove))
        .route("/system/notice/user/{noticeId}", get(published))
        .route("/system/notice", post(create).put(edit))
        .route("/system/notice/markReadAll", post(mark_all))
}

pub(super) fn repo(s: &AppState) -> AppResult<&rustdns_db::MySqlRepo> {
    s.billing
        .as_deref()
        .ok_or_else(|| AppError::ServiceUnavailable("系统数据库不可用".into()))
}

pub(super) fn batch_ids(ids: &str) -> AppResult<Vec<i64>> {
    let mut ids = ids
        .split(',')
        .take(501)
        .map(|id| {
            id.trim()
                .parse::<i64>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(bad)
        })
        .collect::<AppResult<Vec<_>>>()?;
    if ids.len() > 500 {
        return Err(bad());
    }
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

fn global(a: &AuthContext, permission: &str) -> AppResult<()> {
    require_perm(a, permission)?;
    if a.tenant_id != 0 {
        return Err(AppError::Forbidden("仅平台可管理全局公告".into()));
    }
    Ok(())
}

async fn detail(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    global(&a, "system:notice:query")?;
    let n = found(repo(&s)?.notice_detail(id, a.user_id, false).await?)?;
    let mut value = json!(n);
    // Element UI switches use numeric active-value and inactive-value.
    for field in [
        "popupFlag",
        "popupDailyFlag",
        "registerPopupFlag",
        "topFlag",
    ] {
        value[field] = json!(u8::from(value[field] == true));
    }
    data(value)
}

async fn published(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(found(repo(&s)?.notice_detail(id, a.user_id, true).await?)?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Draft {
    notice_id: Option<i64>,
    notice_title: String,
    notice_type: String,
    notice_content: Option<String>,
    status: Option<String>,
    publish_time: Option<String>,
    popup_flag: Option<Value>,
    register_popup_flag: Option<Value>,
    popup_daily_flag: Option<Value>,
    top_flag: Option<Value>,
}

fn flag(value: Option<Value>) -> AppResult<bool> {
    match value {
        None => Ok(false),
        Some(v) if v == 0 || v == false || v == "0" => Ok(false),
        Some(v) if v == 1 || v == true || v == "1" => Ok(true),
        _ => Err(bad()),
    }
}

// The client renders announcements with v-html. Reconstruct only formatting
// elements and explicit safe links, dropping arbitrary Quill attributes.
fn rich_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut parts = input.split('<');
    out.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let Some((tag, text)) = part.split_once('>') else {
            out.push_str("&lt;");
            out.push_str(part);
            continue;
        };
        let name = tag
            .split_ascii_whitespace()
            .next()
            .unwrap_or_default()
            .trim_end_matches('/');
        match name.trim_start_matches('/') {
            "p" | "b" | "strong" | "em" | "i" | "ul" | "ol" | "li" | "br" | "blockquote" | "u"
            | "s" | "pre" | "code" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "span"
                if !name.starts_with("//") =>
            {
                out.push('<');
                out.push_str(name);
                out.push('>');
            }
            "a" | "img" if name == "a" || name == "img" => {
                let key = if name == "a" { "href" } else { "src" };
                let attr = format!(" {key}=\"");
                if let Some((_, rest)) = tag.split_once(attr.as_str())
                    && let Some((url, _)) = rest.split_once('"')
                    && (url.starts_with("/profile/")
                        || url.starts_with("https://")
                        || url.starts_with("http://"))
                    && !url.contains(['\\', '<', '>'])
                    && !url.chars().any(char::is_control)
                {
                    out.push_str(&format!("<{name} {key}=\"{url}\">"));
                }
            }
            "a" if name == "/a" => out.push_str("</a>"),
            _ => {}
        }
        out.push_str(text);
    }
    out
}

async fn save(s: AppState, a: AuthContext, n: Draft, edit: bool) -> Api {
    global(
        &a,
        if edit {
            "system:notice:edit"
        } else {
            "system:notice:add"
        },
    )?;
    let title = n.notice_title.trim();
    let status = n.status.unwrap_or_else(|| "0".into());
    if title.is_empty()
        || title.chars().count() > 50
        || title.contains(['<', '>'])
        || !matches!(n.notice_type.as_str(), "1" | "2")
        || !matches!(status.as_str(), "0" | "1")
    {
        return Err(bad().into());
    }
    let publish_time = n
        .publish_time
        .as_deref()
        .filter(|v| !v.is_empty())
        .map(rustdns_core::serde_dt::parse_datetime)
        .transpose()
        .map_err(|_| bad())?;
    let notice = NoticeRecord {
        notice_id: if edit {
            n.notice_id.filter(|v| *v > 0).ok_or_else(bad)?
        } else {
            0
        },
        notice_title: title.to_owned(),
        notice_type: n.notice_type,
        notice_content: rich_text(n.notice_content.as_deref().unwrap_or_default()),
        status,
        publish_time,
        create_time: None,
        create_by: a.user_name,
        is_read: false,
        popup_flag: flag(n.popup_flag)?,
        register_popup_flag: flag(n.register_popup_flag)?,
        popup_daily_flag: flag(n.popup_daily_flag)?,
        top_flag: flag(n.top_flag)?,
    };
    repo(&s)?.save_notice(&notice).await?;
    ok()
}

async fn create(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(n): JsonBody<Draft>,
) -> Api {
    save(s, a, n, false).await
}

async fn edit(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(n): JsonBody<Draft>) -> Api {
    save(s, a, n, true).await
}

#[derive(Deserialize)]
struct Batch {
    ids: String,
}

async fn mark_all(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Batch>) -> Api {
    repo(&s)?
        .read_notice_batch(a.user_id, &batch_ids(&q.ids)?)
        .await?;
    ok()
}

async fn remove(State(s): Shared, RequireAuth(a): RequireAuth, Param(ids): Param<String>) -> Api {
    global(&a, "system:notice:remove")?;
    repo(&s)?.delete_notices(&batch_ids(&ids)?).await?;
    ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notice_safe_formatting_and_batch_bounds() {
        assert_eq!(
            rich_text(
                "<p class=\"x\"><strong>ok</strong><img src=\"/profile/a.png\" width=\"10\"></p>"
            ),
            "<p><strong>ok</strong><img src=\"/profile/a.png\"></p>"
        );
        assert_eq!(batch_ids("9,2,9").unwrap(), vec![2, 9]);
        assert!(batch_ids("1,0").is_err());
        assert!(batch_ids(&vec!["1"; 501].join(",")).is_err());
    }
}
