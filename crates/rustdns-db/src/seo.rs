//! Site and article publication. Pre-rendered bytes and the publication cursor
//! live in InnoDB so a crash cannot leave a mixed version on disk.
use crate::{MySqlRepo, billing::actor, db, rows::DecodeRow, select::Select};
use chrono::{Duration, NaiveDateTime, Utc};
use rustdns_core::{AppError, AppResult, AuthContext, PageQuery, TenantScope};
use rustdns_domain::seo::{self, Article, SiteDomains, fallback, string};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{MySqlConnection, Row, mysql::MySqlRow};

fn bad() -> AppError {
    AppError::BadRequest("站点或文章参数无效".into())
}
fn missing() -> AppError {
    AppError::NotFound("站点或文章不存在".into())
}
fn parse(raw: &str) -> AppResult<Value> {
    serde_json::from_str(raw).map_err(|_| bad())
}
fn stamp(value: Option<NaiveDateTime>) -> Option<String> {
    value.map(|d| {
        (d + Duration::hours(8))
            .format("%Y-%m-%d %H:%M:%S")
            .to_string()
    })
}
fn date(raw: &str) -> AppResult<Option<NaiveDateTime>> {
    if raw.is_empty() {
        return Ok(None);
    }
    if let Ok(t) = chrono::DateTime::parse_from_rfc3339(raw) {
        return Ok(Some(t.naive_utc()));
    }
    NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S")
        .ok()
        .and_then(|d| d.checked_sub_signed(Duration::hours(8)))
        .map(Some)
        .ok_or_else(bad)
}
fn check(a: &AuthContext) -> AppResult<()> {
    if a.admin_scope() != TenantScope::PlatformAdmin || a.impersonator_user_id.is_some() {
        return Err(AppError::Forbidden("仅平台管理员可操作站点".into()));
    }
    Ok(())
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Filter {
    pub site_id: Option<i64>,
    pub title: Option<String>,
    pub domain: Option<String>,
    pub site_name: Option<String>,
    pub template_code: Option<String>,
    pub publish_status: Option<String>,
    pub status: Option<String>,
}

#[derive(Serialize)]
#[serde(transparent)]
pub struct Item(pub Value);
const SITE:&str="s.*,(SELECT CAST(COUNT(*) AS UNSIGNED) FROM dnsr1_seo_article a WHERE a.site_id=s.id AND a.del_flag='0') AS article_count,
(SELECT CAST(COUNT(*) AS UNSIGNED) FROM dnsr1_domain d WHERE d.tenant_id=s.tenant_id AND d.status='0' AND d.del_flag='0' AND d.shared=1
AND d.hidden_status=0 AND COALESCE(d.group_id,0)=0 AND (s.domain_mode='INHERIT' OR EXISTS (SELECT 1 FROM dnsr1_seo_site_domain sd WHERE sd.site_id=s.id AND sd.domain_id=d.id))) AS domain_count";
const ARTICLE: &str = "a.*,s.site_name,s.domain";
impl DecodeRow for Item {
    fn decode(r: &MySqlRow) -> Result<Self, sqlx::Error> {
        let mut v: Value = serde_json::from_str(r.try_get::<&str, _>("settings")?)
            .map_err(|e| sqlx::Error::Decode(Box::new(e)))?;
        let id: i64 = r.try_get("id")?;
        v["id"] = json!(id);
        v["publishStatus"] = json!(r.try_get::<String, _>("publish_status")?);
        v["siteName"] = json!(r.try_get::<String, _>("site_name")?);
        if r.columns()
            .iter()
            .any(|c| sqlx::Column::name(c) == "site_id")
        {
            let site: i64 = r.try_get("site_id")?;
            v["siteId"] = json!(site);
            v["siteDomain"] = json!(r.try_get::<String, _>("domain")?);
            v["publishedAt"] = json!(stamp(r.try_get("published_at")?));
            v["staticPath"] = json!(format!("/{}", seo::article_path(site, id)));
        } else {
            v["tenantId"] = json!(r.try_get::<i64, _>("tenant_id")?);
            v["domainMode"] = json!(r.try_get::<String, _>("domain_mode")?);
            v["lastPublishTime"] = json!(stamp(r.try_get("last_publish_time")?));
            v["articleCount"] = json!(r.try_get::<u64, _>("article_count")?);
            v["domainCount"] = json!(r.try_get::<u64, _>("domain_count")?);
            v["revision"] = json!(r.try_get::<i64, _>("revision")?);
            v["staticPath"] = json!("/");
        }
        Ok(Self(v))
    }
}
fn selection(article: bool) -> Select {
    if article {
        Select::new(
            ARTICLE,
            "FROM dnsr1_seo_article a JOIN dnsr1_seo_site s ON s.id=a.site_id WHERE s.del_flag='0' AND a.del_flag='0'",
        )
    } else {
        Select::new(SITE, "FROM dnsr1_seo_site s WHERE s.del_flag='0'")
    }
}

async fn lock(conn: &mut MySqlConnection, site: i64) -> AppResult<(i64, String, String)> {
    sqlx::query_as("SELECT tenant_id,status,settings FROM dnsr1_seo_site WHERE id=? AND del_flag='0' FOR UPDATE")
        .bind(site).fetch_one(conn).await.map_err(db)
}

async fn eligible(conn: &mut MySqlConnection, tenant: i64, domain: &str) -> AppResult<()> {
    if tenant != 0 {
        sqlx::query("SELECT id FROM dnsr1_tenant WHERE id=? AND del_flag='0' AND status='0' AND (expire_time IS NULL OR expire_time>UTC_TIMESTAMP(6)) LOCK IN SHARE MODE")
            .bind(tenant).fetch_one(&mut *conn).await.map_err(db)?;
    }
    if sqlx::query("SELECT id FROM dnsr1_tenant WHERE bind_domain=? AND id<>? AND del_flag='0' LOCK IN SHARE MODE")
        .bind(domain).bind(tenant).fetch_optional(conn).await.map_err(db)?.is_some(){
        return Err(AppError::Conflict("站点域名已属于其他租户".into()));
    }
    Ok(())
}

async fn article_site(repo: &MySqlRepo, id: i64) -> AppResult<i64> {
    sqlx::query_scalar("SELECT site_id FROM dnsr1_seo_article WHERE id=? AND del_flag='0'")
        .bind(id)
        .fetch_one(&repo.pool)
        .await
        .map_err(db)
}

// Lock the site before changing article state. The scheduled job always
// rechecks the due predicate under this lock before producing a revision.
async fn publish(conn: &mut MySqlConnection, id: i64, due_only: bool) -> AppResult<bool> {
    let (tenant, status, raw) = lock(conn, id).await?;
    if status != "0" {
        return Err(bad());
    }
    let mut site = parse(&raw)?;
    site["id"] = json!(id);
    eligible(conn, tenant, string(&site, "domain")).await?;
    let count=sqlx::query("UPDATE dnsr1_seo_article SET publish_status='PUBLISHED' WHERE site_id=? AND del_flag='0' AND publish_status='SCHEDULED' AND published_at<=UTC_TIMESTAMP(6)")
        .bind(id).execute(&mut *conn).await.map_err(db)?.rows_affected();
    if due_only && count == 0 {
        return Ok(false);
    }
    let rows: Vec<(i64,String,NaiveDateTime,String)>=sqlx::query_as("SELECT id,title,published_at,settings FROM dnsr1_seo_article WHERE site_id=? AND del_flag='0' AND publish_status='PUBLISHED'
        AND published_at<=UTC_TIMESTAMP(6) ORDER BY sort_order,published_at DESC,id DESC")
        .bind(id).fetch_all(&mut *conn).await.map_err(db)?;
    let mut articles = Vec::with_capacity(rows.len());
    for (aid, title, time, raw) in rows {
        articles.push(Article {
            id: aid,
            title,
            published: stamp(Some(time)).unwrap_or_default(),
            fields: parse(&raw)?,
        });
    }
    let documents = seo::documents(&site, &articles);
    sqlx::query("DELETE FROM rustdns_seo_snapshot WHERE site_id=?")
        .bind(id)
        .execute(&mut *conn)
        .await
        .map_err(db)?;
    for (path, content) in documents {
        sqlx::query("INSERT INTO rustdns_seo_snapshot (site_id,path,content) VALUES (?,?,?)")
            .bind(id)
            .bind(path)
            .bind(content)
            .execute(&mut *conn)
            .await
            .map_err(db)?;
    }
    sqlx::query("UPDATE dnsr1_seo_site SET revision=revision+1,publish_status='PUBLISHED',last_publish_time=UTC_TIMESTAMP(6) WHERE id=?")
        .bind(id).execute(conn).await.map_err(db)?;
    Ok(true)
}

impl MySqlRepo {
    pub async fn seo_storage(&self) -> AppResult<Value> {
        let (files,bytes,sites,readonly):(u64,u64,u64,i64)=sqlx::query_as(
            "SELECT CAST(COUNT(*) AS UNSIGNED),CAST(COALESCE(SUM(OCTET_LENGTH(content)),0) AS UNSIGNED),
            CAST(COUNT(DISTINCT site_id) AS UNSIGNED),CAST(@@global.read_only AS SIGNED) FROM rustdns_seo_snapshot")
            .fetch_one(&self.pool).await.map_err(db)?;
        Ok(
            json!({"root":"mysql://rustdns_seo_snapshot","exists":true,"writable":readonly==0,
            "siteCount":sites,"fileCount":files,"usedBytes":bytes}),
        )
    }

    pub async fn seo_list(
        &self,
        article: bool,
        q: Filter,
        page: &PageQuery,
    ) -> AppResult<(Vec<Item>, u64)> {
        let mut s = selection(article);
        if let Some(id) = q.site_id {
            s.number("s.id=?", id);
        }
        s.text("s.domain LIKE CONCAT('%',?,'%')", q.domain.as_deref());
        s.text("s.site_name LIKE CONCAT('%',?,'%')", q.site_name.as_deref());
        s.text("s.template_code=?", q.template_code.as_deref());
        s.text("s.status=?", q.status.as_deref());
        if article {
            s.text("a.title LIKE CONCAT('%',?,'%')", q.title.as_deref());
        }
        s.text(
            if article {
                "a.publish_status=?"
            } else {
                "s.publish_status=?"
            },
            q.publish_status.as_deref(),
        );
        s.page(
            &self.pool,
            page,
            if article {
                "a.sort_order,a.id DESC"
            } else {
                "s.id DESC"
            },
            &[],
        )
        .await
    }
    pub async fn seo_get(&self, article: bool, id: i64) -> AppResult<Item> {
        let mut s = selection(article);
        s.number(if article { "a.id=?" } else { "s.id=?" }, id);
        s.one(&self.pool).await?.ok_or_else(missing)
    }

    pub async fn seo_site_save(&self, a: &AuthContext, mut v: Value, edit: bool) -> AppResult<i64> {
        check(a)?;
        let domain = seo::site_domain(string(&v, "domain"))?;
        let name = string(&v, "siteName").to_owned();
        if name.is_empty() || name.chars().count() > 128 {
            return Err(bad());
        }
        let status = fallback(&v, "status", "0").to_owned();
        let mode = fallback(&v, "domainMode", "INHERIT").to_owned();
        let template = fallback(&v, "templateCode", "DEFAULT_NATIVE").to_owned();
        if !matches!(status.as_str(), "0" | "1")
            || !matches!(mode.as_str(), "INHERIT" | "CUSTOM")
            || template.len() > 64
        {
            return Err(bad());
        }
        let tenant = v["tenantId"].as_i64().unwrap_or_default();
        v["domain"] = json!(domain);
        v["siteName"] = json!(name);
        v["status"] = json!(status);
        v["templateCode"] = json!(template);
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let id = if edit {
            let id = v["id"].as_i64().ok_or_else(bad)?;
            let (owner, _, old) = lock(&mut tx, id).await?;
            if owner != tenant {
                return Err(bad());
            }
            eligible(&mut tx, tenant, &domain).await?;
            let old = parse(&old)?;
            if string(&old, "domain") != domain || status != "0" {
                sqlx::query("DELETE FROM rustdns_seo_snapshot WHERE site_id=?")
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
            } else {
                for (key, path) in [("rssEnabled", "rss.xml"), ("sitemapEnabled", "sitemap.xml")] {
                    if !seo::flag(&v[key], true) {
                        sqlx::query("DELETE FROM rustdns_seo_snapshot WHERE site_id=? AND path=?")
                            .bind(id)
                            .bind(path)
                            .execute(&mut *tx)
                            .await
                            .map_err(db)?;
                    }
                }
            }
            sqlx::query("UPDATE dnsr1_seo_site SET domain=?,active_domain=?,site_name=?,template_code=?,domain_mode=?,settings=?,status=?,publish_status='DIRTY' WHERE id=?")
                .bind(&domain).bind(&domain).bind(&name).bind(template).bind(mode).bind(v.to_string()).bind(status).bind(id)
                .execute(&mut *tx).await.map_err(db)?;
            id
        } else {
            eligible(&mut tx, tenant, &domain).await?;
            sqlx::query("INSERT INTO dnsr1_seo_site(tenant_id,domain,active_domain,site_name,template_code,domain_mode,settings,status) VALUES(?,?,?,?,?,?,?,?)")
                .bind(tenant).bind(&domain).bind(&domain).bind(name).bind(template).bind(mode).bind(v.to_string()).bind(status)
                .execute(&mut *tx).await.map_err(db)?.last_insert_id() as i64
        };
        tx.commit().await.map_err(db)?;
        Ok(id)
    }
    pub async fn seo_site_remove(&self, a: &AuthContext, id: i64) -> AppResult<()> {
        check(a)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        lock(&mut tx, id).await?;
        for sql in [
            "UPDATE dnsr1_seo_site SET del_flag='2',active_domain=NULL WHERE id=?",
            "UPDATE dnsr1_seo_article SET del_flag='2' WHERE site_id=?",
            "DELETE FROM rustdns_seo_snapshot WHERE site_id=?",
            "DELETE FROM dnsr1_seo_site_domain WHERE site_id=?",
        ] {
            sqlx::query(sql)
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }

    pub async fn seo_article_save(
        &self,
        a: &AuthContext,
        mut v: Value,
        edit: bool,
    ) -> AppResult<i64> {
        check(a)?;
        let site = v["siteId"].as_i64().ok_or_else(bad)?;
        let title = string(&v, "title").to_owned();
        if title.is_empty() || title.chars().count() > 255 || string(&v, "contentHtml").is_empty() {
            return Err(bad());
        }
        let mut state = fallback(&v, "publishStatus", "DRAFT").to_owned();
        if !matches!(state.as_str(), "DRAFT" | "SCHEDULED" | "PUBLISHED") {
            return Err(bad());
        }
        let mut when = date(string(&v, "publishedAt"))?;
        let now = Utc::now().naive_utc();
        if state == "DRAFT" {
            when = None;
        } else if state == "SCHEDULED" && when.is_none() {
            return Err(bad());
        } else if when.is_some_and(|t| t > now) {
            state = "SCHEDULED".into();
        } else if state == "PUBLISHED" && when.is_none() {
            when = Some(now);
        }
        if state != "DRAFT" && !a.has_permission("dnsr1:seo:article:publish") {
            return Err(AppError::Forbidden("无发布权限".into()));
        }
        let sort = i32::try_from(v["sortOrder"].as_i64().unwrap_or_default()).map_err(|_| bad())?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let (_, enabled, _) = lock(&mut tx, site).await?;
        v["title"] = json!(title);
        let mut was_published = false;
        let id = if edit {
            let id = v["id"].as_i64().ok_or_else(bad)?;
            let old:String=sqlx::query_scalar("SELECT publish_status FROM dnsr1_seo_article WHERE id=? AND site_id=? AND del_flag='0' FOR UPDATE")
                .bind(id).bind(site).fetch_one(&mut *tx).await.map_err(db)?;
            if old != "DRAFT" && !a.has_permission("dnsr1:seo:article:publish") {
                return Err(AppError::Forbidden("无发布权限".into()));
            }
            was_published = old == "PUBLISHED";
            sqlx::query("UPDATE dnsr1_seo_article SET title=?,settings=?,publish_status=?,published_at=?,sort_order=? WHERE id=?")
                .bind(title).bind(v.to_string()).bind(&state).bind(when).bind(sort).bind(id).execute(&mut *tx).await.map_err(db)?;
            id
        } else {
            sqlx::query("INSERT INTO dnsr1_seo_article(site_id,title,settings,publish_status,published_at,sort_order) VALUES(?,?,?,?,?,?)")
                .bind(site).bind(title).bind(v.to_string()).bind(&state).bind(when).bind(sort).execute(&mut *tx).await.map_err(db)?.last_insert_id() as i64
        };
        if was_published && state != "PUBLISHED" && enabled == "0" {
            publish(&mut tx, site, false).await?;
        } else if was_published || state == "PUBLISHED" {
            sqlx::query("UPDATE dnsr1_seo_site SET publish_status='DIRTY' WHERE id=?")
                .bind(site)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        Ok(id)
    }
    pub async fn seo_article_action(
        &self,
        a: &AuthContext,
        id: i64,
        operation: &str,
    ) -> AppResult<()> {
        check(a)?;
        let site = article_site(self, id).await?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let (_, enabled, _) = lock(&mut tx, site).await?;
        let sql = match operation {
            "publish" => {
                "UPDATE dnsr1_seo_article SET publish_status='PUBLISHED',published_at=UTC_TIMESTAMP(6) WHERE id=? AND site_id=? AND del_flag='0'"
            }
            "unpublish" => {
                "UPDATE dnsr1_seo_article SET publish_status='DRAFT',published_at=NULL WHERE id=? AND site_id=? AND del_flag='0'"
            }
            "remove" => {
                "UPDATE dnsr1_seo_article SET del_flag='2' WHERE id=? AND site_id=? AND del_flag='0'"
            }
            _ => return Err(bad()),
        };
        sqlx::query(
            "SELECT id FROM dnsr1_seo_article WHERE id=? AND site_id=? AND del_flag='0' FOR UPDATE",
        )
        .bind(id)
        .bind(site)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        sqlx::query(sql)
            .bind(id)
            .bind(site)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        if enabled == "0" {
            publish(&mut tx, site, false).await?;
        } else if operation == "publish" {
            return Err(bad());
        }
        tx.commit().await.map_err(db)
    }

    pub async fn seo_publish(&self, a: Option<&AuthContext>, id: i64) -> AppResult<bool> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        if let Some(a) = a {
            check(a)?;
            actor(&mut tx, a).await?;
        }
        let result = publish(&mut tx, id, a.is_none()).await?;
        tx.commit().await.map_err(db)?;
        Ok(result)
    }
    pub async fn seo_sites(&self, due_only: bool) -> AppResult<Vec<i64>> {
        let sql = if due_only {
            "SELECT s.id FROM dnsr1_seo_site s JOIN dnsr1_seo_article a ON s.id=a.site_id
                WHERE s.del_flag='0' AND s.status='0' AND a.del_flag='0' AND a.publish_status='SCHEDULED'
                AND a.published_at<=UTC_TIMESTAMP(6) GROUP BY s.id ORDER BY MIN(a.published_at),s.id LIMIT 100"
        } else {
            "SELECT id FROM dnsr1_seo_site WHERE del_flag='0' AND status='0' ORDER BY id"
        };
        sqlx::query_scalar(sql)
            .fetch_all(&self.pool)
            .await
            .map_err(db)
    }

    pub async fn seo_set_domains(
        &self,
        a: &AuthContext,
        id: i64,
        input: SiteDomains,
    ) -> AppResult<()> {
        check(a)?;
        if !matches!(input.mode.as_str(), "INHERIT" | "CUSTOM") || input.domains.len() > 5000 {
            return Err(bad());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let (tenant, _, _) = lock(&mut tx, id).await?;
        sqlx::query("DELETE FROM dnsr1_seo_site_domain WHERE site_id=?")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        if input.mode == "CUSTOM" {
            for d in input.domains {
                let mode = if d.display_mode.is_empty() {
                    "DIRECT"
                } else {
                    d.display_mode.as_str()
                };
                if !matches!(mode, "DIRECT" | "POINTS" | "CONSULT")
                    || d.display_label.chars().count() > 128
                    || d.display_reason.chars().count() > 500
                    || !(0..=9999).contains(&d.sort_order)
                    || !matches!(d.featured, 0 | 1)
                {
                    return Err(bad());
                }
                let count=sqlx::query("INSERT INTO dnsr1_seo_site_domain(site_id,domain_id,featured,sort_order,display_label,display_reason,display_mode)
                        SELECT ?,id,?,?,?,?,? FROM dnsr1_domain WHERE id=? AND tenant_id=? AND del_flag='0' AND shared=1 AND hidden_status=0 AND COALESCE(group_id,0)=0")
                    .bind(id).bind(d.featured).bind(d.sort_order).bind(d.display_label).bind(d.display_reason).bind(mode).bind(d.domain_id).bind(tenant)
                    .execute(&mut *tx).await.map_err(db)?.rows_affected();
                if count != 1 {
                    return Err(bad());
                }
            }
        }
        sqlx::query("UPDATE dnsr1_seo_site SET domain_mode=?,publish_status='DIRTY' WHERE id=?")
            .bind(input.mode)
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn seo_domains(&self, id: i64, public: bool) -> AppResult<Value> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let (tenant, mode, status): (i64, String, String) = sqlx::query_as(
            "SELECT tenant_id,domain_mode,status FROM dnsr1_seo_site WHERE id=? AND del_flag='0'",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        if public && status != "0" {
            return Ok(json!([]));
        }
        let rows=sqlx::query("SELECT d.id,d.domain_name,d.status,d.base_points,d.tag,d.require_real_name,
            x.domain_id,x.featured,x.sort_order,x.display_label,x.display_reason,x.display_mode
            FROM dnsr1_domain d LEFT JOIN dnsr1_seo_site_domain x ON x.domain_id=d.id AND x.site_id=?
            WHERE d.tenant_id=? AND d.del_flag='0' AND d.shared=1 AND d.hidden_status=0 AND COALESCE(d.group_id,0)=0
            ORDER BY x.featured DESC,x.sort_order,d.sort_order,d.id")
            .bind(id).bind(tenant).fetch_all(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        let mut result = Vec::new();
        for row in rows {
            let item = &row;
            let assigned = mode == "INHERIT"
                || item
                    .try_get::<Option<i64>, _>("domain_id")
                    .map_err(db)?
                    .is_some();
            let active = item.try_get::<String, _>("status").map_err(db)? == "0";
            if public && (!assigned || !active) {
                continue;
            }
            let n = item.try_get::<i64, _>("id").map_err(db)?;
            result.push(json!({"id":n,"domainId":n,"domainName":item.try_get::<String,_>("domain_name").map_err(db)?,
                "domainStatus":if active{0}else{1},"assigned":if assigned{1}else{0},
                "basePoints":item.try_get::<rust_decimal::Decimal,_>("base_points").map_err(db)?,
                "tag":item.try_get::<Option<String>,_>("tag").map_err(db)?,
                "requireRealName":item.try_get::<bool,_>("require_real_name").map_err(db)?,
                "featured":item.try_get::<Option<i32>,_>("featured").map_err(db)?.unwrap_or(0),
                "sortOrder":item.try_get::<Option<i32>,_>("sort_order").map_err(db)?.unwrap_or(0),
                "displayLabel":item.try_get::<Option<String>,_>("display_label").map_err(db)?,
                "displayReason":item.try_get::<Option<String>,_>("display_reason").map_err(db)?,
                "displayMode":item.try_get::<Option<String>,_>("display_mode").map_err(db)?.unwrap_or_else(||"DIRECT".into())}));
        }
        if public {
            Ok(Value::Array(result))
        } else {
            Ok(json!({"mode":mode,"rows":result,"inheritedCount":result.len(),"primarySite":false}))
        }
    }

    // Main site has the empty internal host. A matching but disabled SEO
    // entry never falls through to another tenant or the default brand.
    pub async fn seo_scope(&self, host: &str) -> AppResult<Option<(i64, Option<i64>)>> {
        if host.is_empty() {
            return Ok(Some((0, None)));
        }
        // A retired publication must never fall back to the primary tenant.
        if sqlx::query("SELECT 1 FROM dnsr1_seo_site WHERE active_domain=? AND del_flag='0'")
            .bind(host).fetch_optional(&self.pool).await.map_err(db)?.is_some() {
            return Ok(None);
        }
        let tenant: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM dnsr1_tenant WHERE bind_domain=? AND status='0' AND del_flag='0'
            AND (expire_time IS NULL OR expire_time>UTC_TIMESTAMP(6))",
        )
        .bind(host)
        .fetch_optional(&self.pool)
        .await
        .map_err(db)?;
        Ok(tenant.map(|id| (id, None)))
    }
    pub async fn seo_snapshot(&self, id: i64, host: &str, path: &str) -> AppResult<Option<String>> {
        sqlx::query_scalar("SELECT p.content FROM rustdns_seo_snapshot p JOIN dnsr1_seo_site s ON p.site_id=s.id
            WHERE s.id=? AND s.active_domain=? AND s.status='0' AND s.del_flag='0' AND p.path=? AND BINARY p.path=BINARY ?")
            .bind(id).bind(host).bind(path).bind(path).fetch_optional(&self.pool).await.map_err(db)
    }
}
