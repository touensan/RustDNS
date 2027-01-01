//! Host validation and deterministic, self-contained publication documents.
use crate::{AppResult, bad, validator::normalize_domain_name};
use serde::Deserialize;
use serde_json::Value;
use std::fmt::Write;
use std::net::{IpAddr, SocketAddr};

pub fn canonical_host(raw: &str) -> AppResult<String> {
    if raw.trim() != raw || raw.is_empty() || raw.contains(['@', '/', '\\', '#', '?', ',', '%']) {
        return Err(bad());
    }
    if raw.starts_with('[') {
        let ip = if let Some(value) = raw.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            value
                .parse::<std::net::Ipv6Addr>()
                .map_err(|_| bad())?
                .into()
        } else {
            raw.parse::<SocketAddr>().map_err(|_| bad())?.ip()
        };
        return Ok(ip.to_string());
    }
    let base = if let Some((name, port)) = raw.split_once(':') {
        if !port.bytes().all(|c| c.is_ascii_digit()) || port.parse::<u16>().unwrap_or_default() == 0
        {
            return Err(bad());
        }
        name
    } else {
        raw
    };
    normalize_domain_name(base.strip_suffix('.').unwrap_or(base))
}

pub fn site_domain(value: &str) -> AppResult<String> {
    let d = normalize_domain_name(value.trim().trim_end_matches('.'))?;
    if !d.contains('.')
        || d.parse::<IpAddr>().is_ok()
        || d.rsplit('.')
            .next()
            .is_none_or(|part| part.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(bad());
    }
    Ok(d)
}

pub fn flag(v: &Value, default: bool) -> bool {
    match v {
        Value::Null => default,
        Value::Bool(b) => *b,
        Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => v.as_i64() == Some(1),
    }
}

pub fn string<'a>(obj: &'a Value, k: &str) -> &'a str {
    obj.get(k).and_then(Value::as_str).unwrap_or("").trim()
}
pub fn fallback<'a>(obj: &'a Value, k: &str, other: &'a str) -> &'a str {
    let v = string(obj, k);
    if v.is_empty() { other } else { v }
}
pub fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// Preserve basic editor formatting. Never copy attributes, active markup or
// raw template code into the origin that serves authenticated console users.
pub fn rich_text(mut s: &str) -> String {
    let mut out = String::new();
    while let Some((plain, after)) = s.split_once('<') {
        out.push_str(&esc(plain));
        let Some((tag, rest)) = after.split_once('>') else {
            out.push_str("&lt;");
            s = after;
            break;
        };
        let lower = tag.trim().to_ascii_lowercase();
        let name = lower
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        if matches!(
            name.trim_start_matches('/'),
            "p" | "br"
                | "hr"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
                | "b"
                | "i"
                | "u"
                | "em"
                | "strong"
                | "code"
                | "pre"
                | "blockquote"
                | "ol"
                | "ul"
                | "li"
                | "table"
                | "thead"
                | "tbody"
                | "th"
                | "tr"
                | "td"
                | "s"
                | "sub"
                | "sup"
        ) {
            let _ = write!(out, "<{name}>");
        }
        s = rest;
    }
    out.push_str(&esc(s));
    out
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct DomainChoice {
    pub domain_id: i64,
    pub featured: i32,
    pub sort_order: i32,
    pub display_label: String,
    pub display_reason: String,
    pub display_mode: String,
}
#[derive(Deserialize)]
pub struct SiteDomains {
    pub mode: String,
    #[serde(default)]
    pub domains: Vec<DomainChoice>,
}

pub struct Article {
    pub id: i64,
    pub title: String,
    pub published: String,
    pub fields: Value,
}

fn frame(site: &Value, path: &str, title: &str, description: &str, body: &str) -> String {
    let domain = esc(string(site, "domain"));
    let name = esc(string(site, "siteName"));
    let title = esc(title);
    let description = esc(description);
    let keywords = esc(string(site, "keywords"));
    let icp = esc(string(site, "icp"));
    let color = match string(site, "templateCode") {
        "INK" | "JOURNAL" => "#3d3744",
        "FOREST" => "#096752",
        "AURORA" => "#5847c7",
        _ => "#1956ac",
    };
    let rss = if flag(&site["rssEnabled"], true) {
        r#"<link rel="alternate" type="application/rss+xml" href="/rss.xml">"#
    } else {
        ""
    };
    format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title><meta name="description" content="{description}"><meta name="keywords" content="{keywords}"><link rel="canonical" href="https://{domain}/{path}">{rss}
<style>
:root{{color-scheme:light;--accent:{color}}}*{{box-sizing:border-box}}body{{margin:0;color:#17233a;background:#fcfcfc;font:17px/1.82 system-ui,sans-serif;overflow-wrap:anywhere}}header,main,footer{{width:min(90%,900px);margin:auto}}header,footer{{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:24px 0;flex-wrap:wrap}}header{{border-bottom:1px solid #d5dce7;font-weight:650}}footer{{border-top:1px solid #d5dce7;margin-top:64px;color:#516179;font-size:.86em}}main{{min-height:53vh}}a{{color:var(--accent);text-decoration:none}}a:hover{{text-decoration:underline}}header a:first-child{{font-size:1.2em}}header a:last-child{{font-size:.87em}}h1{{line-height:1.28;letter-spacing:-.02em;font-size:clamp(2rem,5vw,3.2rem);margin:56px 0 16px}}.intro,small,time{{color:#52657e}}h2{{margin:42px 0 12px;font-size:1.3em}}section{{padding:22px 0;border-top:1px solid #d5dce7}}section a{{font-size:1.22em;font-weight:650}}time{{display:block;font-size:.86em}}section p{{margin:5px 0 0}}article{{margin-top:32px}}pre,table{{display:block;max-width:100%;overflow:auto}}pre,blockquote{{padding:1em;background:#eef3f8;margin:16px 0}}blockquote{{border-left:3px solid var(--accent)}}
</style></head><body><header><a href="/">{name}</a><a href="/login">登录控制台 →</a></header><main>{body}</main><footer><span>{domain}</span><span>{icp}</span></footer></body></html>"#
    )
}

pub fn article_path(site: i64, id: i64) -> String {
    format!("{site}/{id}.html")
}

pub fn documents(site: &Value, articles: &[Article]) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let id = site["id"].as_i64().unwrap_or_default();
    let domain = esc(string(site, "domain"));
    let name = string(site, "siteName");
    let title = fallback(site, "siteTitle", name);
    let description = string(site, "description");
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>"#;
    let mut map = format!(
        r#"{xml}<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>https://{domain}/</loc></url>"#
    );
    let mut feed = format!(
        r#"{xml}<rss version="2.0"><channel><title>{}</title><link>https://{domain}/</link><description>{}</description>"#,
        esc(title),
        esc(description)
    );
    let mut home = format!(
        r#"<h1>{}</h1><p class="intro">{}</p>"#,
        esc(title),
        esc(description)
    );
    if !articles.is_empty() {
        home.push_str("<h2>最新文章</h2>");
    }
    for a in articles {
        let path = article_path(id, a.id);
        let url = format!("https://{domain}/{path}");
        let headline = esc(&a.title);
        let summary = string(&a.fields, "summary");
        let text = esc(summary);
        let date = esc(&a.published);
        let author = esc(string(&a.fields, "author"));
        let _ = write!(map, "<url><loc>{url}</loc></url>");
        let _ = write!(
            feed,
            "<item><title>{headline}</title><link>{url}</link><guid>{url}</guid><description>{text}</description></item>"
        );
        let _ = write!(
            home,
            r#"<section><time>{date}</time><a href="/{path}">{headline}</a><p>{text}</p></section>"#
        );
        let body = format!(
            "<h1>{headline}</h1><small>{date}　{author}</small><article>{}</article>",
            rich_text(string(&a.fields, "contentHtml"))
        );
        let page = frame(
            site,
            &path,
            &format!("{} · {name}", a.title),
            summary,
            &body,
        );
        pages.push((path, page));
    }
    let mut robots =
        String::from("User-agent: *\nAllow: /\nDisallow: /prod-api/\nDisallow: /dnsr1/\n");
    if flag(&site["sitemapEnabled"], true) {
        let _ = writeln!(robots, "Sitemap: https://{domain}/sitemap.xml");
        map.push_str("</urlset>");
        pages.push(("sitemap.xml".into(), map));
    }
    if flag(&site["rssEnabled"], true) {
        feed.push_str("</channel></rss>");
        pages.push(("rss.xml".into(), feed));
    }
    pages.push(("robots.txt".into(), robots));
    pages.push((
        "index.html".into(),
        frame(site, "", title, description, &home),
    ));
    pages
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_normalization() {
        assert_eq!(
            canonical_host("Example.TEST.:8443").unwrap(),
            "example.test"
        );
        assert_eq!(canonical_host("[::1]:8080").unwrap(), "::1");
        for bad in [
            "u@x.test",
            "foo.test,bar.test",
            "foo.test:bad",
            "x.test/..",
            "%2f",
            "*.test",
            "x:80:80",
            "test..",
        ] {
            assert!(canonical_host(bad).is_err());
        }
    }
    #[test]
    fn safe_snapshot() {
        let site =
            serde_json::json!({"id":4,"domain":"a.example","siteName":"A & B","rssEnabled":"0"});
        let pages = documents(
            &site,
            &[Article {
                id: 7,
                title: "a <b>".into(),
                published: String::new(),
                fields: serde_json::json!({"contentHtml":"<p onclick=x>Safe</p><script>1</script>"}),
            }],
        );
        assert!(!pages.iter().any(|(path, _)| path == "rss.xml"));
        let doc = &pages.iter().find(|(path, _)| path == "4/7.html").unwrap().1;
        assert!(
            doc.contains("a &lt;b&gt;")
                && doc.contains("<p>Safe</p>")
                && !doc.contains("onclick")
                && !doc.contains("<script>")
        );
        assert!(
            pages
                .iter()
                .any(|(p, d)| p == "sitemap.xml" && d.contains("https://a.example/4/7.html"))
        );
    }
}
