//! Tenant-scoped admin operations. Never accept a caller-supplied tenant as proof of ownership.
use crate::{MySqlRepo, db, rows::DecodeRow, select::Select, system};
use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use rustdns_core::{AppError, AppResult, AuthContext, PageQuery, TenantScope, models::*};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{MySqlConnection, Row, mysql::MySqlRow};

fn denied() -> AppError {
    AppError::Forbidden("没有该用户或租户的管理权限".into())
}
fn invalid() -> AppError {
    AppError::BadRequest("请检查用户、状态或会员组参数".into())
}
fn check(yes: bool) -> AppResult<()> {
    yes.then_some(()).ok_or_else(invalid)
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Filters {
    user_id: Option<i64>,
    tenant_id: Option<i64>,
    user_name: Option<String>,
    group_id: Option<i64>,
    group_name: Option<String>,
    msg_type: Option<String>,
    read_status: Option<i64>,
    status: Option<String>,
    account_status: Option<String>,
    email: Option<String>,
    realname_status: Option<i64>,
    member_group_id: Option<i64>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Profile {
    pub user_id: Option<i64>,
    pub password: String,
    user_name: Option<String>,
    nick_name: Option<String>,
    email: Option<String>,
    status: Option<String>,
    account_status: Option<String>,
    remark: Option<String>,
    role_id: Option<i64>,
    pub group_id: Option<i64>,
    tenant_id: Option<i64>,
    realname_status: Option<i32>,
    phone_auth_status: Option<i32>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Group {
    pub id: Option<i64>,
    tenant_id: Option<i64>,
    group_code: Option<String>,
    group_name: String,
    lowest_points: Decimal,
    sold_points: Decimal,
    discount_rate: Option<Decimal>,
    max_records: i32,
    require_real_name: Value,
    allow_hidden_domain: Value,
    default_flag: Value,
    status: Option<String>,
    sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assignment {
    pub user_id: i64,
    group_id: i64,
    expire_time: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    user_id: i64,
    msg_title: String,
    msg_type: Option<String>,
    msg_content: String,
}

fn flag(value: Value) -> AppResult<bool> {
    match value {
        Value::Bool(v) => Ok(v),
        Value::Null => Ok(false),
        v if v == 1 || v == "1" => Ok(true),
        v if v == 0 || v == "0" => Ok(false),
        _ => Err(invalid()),
    }
}

struct Named<T>(T, String);
impl<T: DecodeRow> DecodeRow for Named<T> {
    fn decode(r: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self(T::decode(r)?, r.try_get("user_name")?))
    }
}
fn named<T: serde::Serialize>((rows, total): (Vec<Named<T>>, u64)) -> (Vec<Value>, u64) {
    (
        rows.into_iter()
            .map(|Named(v, n)| {
                let mut item = json!(v);
                item["userName"] = json!(n);
                item
            })
            .collect(),
        total,
    )
}
fn user_filter(s: &mut Select, a: &AuthContext, q: &Filters) {
    s.tenant(a.admin_scope(), "p.tenant_id=?");
    if let Some(id) = q.tenant_id {
        s.number("p.tenant_id=?", id);
    }
    if let Some(id) = q.user_id {
        s.number("u.user_id=?", id);
    }
    if let Some(name) = q.user_name.as_deref().filter(|n| !n.is_empty()) {
        s.and("(u.user_name LIKE CONCAT('%',?,'%') OR u.nick_name LIKE CONCAT('%',?,'%') OR CAST(u.user_id AS CHAR)=?)");
        for _ in 0..3 {
            s.bind_text(name);
        }
    }
}

async fn access(c: &mut MySqlConnection, a: &AuthContext, tid: i64, write: bool) -> AppResult<()> {
    if !a.can_access_tenant(tid) {
        return Err(denied());
    }
    if tid != 0 {
        let r=sqlx::query("SELECT can_view_own_users,can_manage_own_users FROM dnsr1_tenant WHERE id=? AND del_flag='0' AND status='0' AND (expire_time IS NULL OR expire_time>UTC_TIMESTAMP()) LOCK IN SHARE MODE")
            .bind(tid).fetch_one(c).await.map_err(db)?;
        if a.admin_scope() != TenantScope::PlatformAdmin
            && !r.try_get::<bool, _>(usize::from(write)).map_err(db)?
        {
            return Err(denied());
        }
    }
    Ok(())
}

async fn manageable(c: &mut MySqlConnection, a: &AuthContext, id: i64) -> AppResult<i64> {
    if id <= 1 || id == a.user_id {
        return Err(denied());
    }
    let (tid, _) = system::lock_target(c, a, id).await?;
    access(c, a, tid, true).await?;
    // A delegated profile manager must never be able to take over an operator.
    let elevated=sqlx::query("SELECT r.role_key FROM sys_user_role ur JOIN sys_role r ON r.role_id=ur.role_id
        WHERE ur.user_id=? AND (r.role_key='admin' OR r.role_id=1 OR (r.role_id<>2 AND ?=0)) LIMIT 1 FOR UPDATE")
        .bind(id).bind(a.admin_scope()==TenantScope::PlatformAdmin).fetch_optional(c).await.map_err(db)?;
    if elevated.is_some() {
        return Err(denied());
    }
    Ok(tid)
}

async fn assign(
    c: &mut MySqlConnection,
    id: i64,
    tid: i64,
    group: i64,
    expires: Option<NaiveDateTime>,
) -> AppResult<UserMemberRecord> {
    sqlx::query("SELECT id FROM dnsr1_member_group WHERE id=? AND tenant_id IN (0,?) AND status='0' LOCK IN SHARE MODE")
        .bind(group).bind(tid).fetch_one(&mut *c).await.map_err(db)?;
    sqlx::query("INSERT INTO dnsr1_user_member(user_id,tenant_id,group_id,start_time,expire_time)
        VALUES(?,?,?,UTC_TIMESTAMP(6),?) ON DUPLICATE KEY UPDATE group_id=VALUES(group_id),start_time=UTC_TIMESTAMP(6),expire_time=VALUES(expire_time),status='0'")
        .bind(id).bind(tid).bind(group).bind(expires).execute(&mut *c).await.map_err(db)?;
    let r=sqlx::query("SELECT m.*,g.group_name FROM dnsr1_user_member m JOIN dnsr1_member_group g ON m.group_id=g.id WHERE m.user_id=? AND m.tenant_id=?")
        .bind(id).bind(tid).fetch_one(c).await.map_err(db)?;
    UserMemberRecord::decode(&r).map_err(db)
}

impl MySqlRepo {
    pub async fn profile_page(
        &self,
        a: &AuthContext,
        q: &Filters,
        p: &PageQuery,
        options: bool,
    ) -> AppResult<(Vec<Value>, u64)> {
        let mut conn = self.pool.acquire().await.map_err(db)?;
        access(&mut conn, a, a.tenant_id, false).await?;
        drop(conn);
        let mut s = system::profiles();
        user_filter(&mut s, a, q);
        s.text("u.email LIKE CONCAT('%',?,'%')", q.email.as_deref());
        s.text(
            "u.status=?",
            q.account_status.as_deref().or(q.status.as_deref()),
        );
        if let Some(group) = q.member_group_id.or(q.group_id) {
            s.number("m.group_id=?", group);
        }
        if let Some(status) = q.realname_status {
            s.number("p.realname_status=?", status);
        }
        let (rows, n) = s
            .page::<UserProfileRecord>(
                &self.pool,
                p,
                "p.user_id DESC",
                &[("userName", "u.user_name")],
            )
            .await?;
        Ok((rows.into_iter().map(|row|{
            if options { return json!({"userId":row.user_id,"userName":row.user_name,"nickName":row.nick_name,"tenantId":row.tenant_id}); }
            let mut item=json!(row); item["accountStatus"]=json!(row.status);item
        }).collect(),n))
    }

    pub async fn group_page(
        &self,
        a: &AuthContext,
        q: &Filters,
        p: &PageQuery,
    ) -> AppResult<(Vec<Value>, u64)> {
        let mut s = Select::new("*", "FROM dnsr1_member_group WHERE 1=1");
        s.tenant(a.admin_scope(), "tenant_id=?");
        if let Some(t) = q.tenant_id {
            s.number("tenant_id=?", t);
        }
        s.text("group_name LIKE CONCAT('%',?,'%')", q.group_name.as_deref());
        s.text("status=?", q.status.as_deref());
        let (rows, n) = s
            .page::<MemberGroupRecord>(
                &self.pool,
                p,
                "sort_order,id",
                &[("groupName", "group_name"), ("sortOrder", "sort_order")],
            )
            .await?;
        Ok((
            rows.into_iter()
                .map(|row| {
                    let mut v = json!(row);
                    for k in ["defaultFlag", "requireRealName", "allowHiddenDomain"] {
                        v[k] = json!(i32::from(v[k] == true));
                    }
                    v
                })
                .collect(),
            n,
        ))
    }

    pub async fn admin_members(
        &self,
        a: &AuthContext,
        q: &Filters,
        p: &PageQuery,
    ) -> AppResult<(Vec<Value>, u64)> {
        let mut s=Select::new("m.*,g.group_name,u.user_name","FROM dnsr1_user_member m JOIN sys_user u ON u.user_id=m.user_id
            JOIN dnsr1_user_profile p ON p.user_id=u.user_id AND p.tenant_id=m.tenant_id
            JOIN dnsr1_member_group g ON g.id=m.group_id AND g.tenant_id IN (0,p.tenant_id) WHERE u.del_flag='0'");
        user_filter(&mut s, a, q);
        if let Some(id) = q.group_id {
            s.number("m.group_id=?", id);
        }
        s.text("m.status=?", q.status.as_deref());
        Ok(named(
            s.page::<Named<UserMemberRecord>>(&self.pool, p, "m.id DESC", &[])
                .await?,
        ))
    }

    pub async fn admin_messages(
        &self,
        a: &AuthContext,
        q: &Filters,
        p: &PageQuery,
    ) -> AppResult<(Vec<Value>, u64)> {
        let mut s=Select::new("m.*,u.user_name","FROM dnsr1_site_message m JOIN sys_user u ON m.user_id=u.user_id
            JOIN dnsr1_user_profile p ON p.user_id=u.user_id AND p.tenant_id=m.tenant_id WHERE u.del_flag='0'");
        user_filter(&mut s, a, q);
        s.text("m.msg_type=?", q.msg_type.as_deref());
        if let Some(status) = q.read_status {
            s.number("m.read_status=?", status);
        }
        Ok(named(
            s.page::<Named<SiteMessageRecord>>(&self.pool, p, "m.id DESC", &[])
                .await?,
        ))
    }

    pub async fn send_site_message(
        &self,
        a: &AuthContext,
        m: Message,
    ) -> AppResult<SiteMessageRecord> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let (tid, _) = system::lock_target(&mut tx, a, m.user_id).await?;
        let title = m.msg_title.trim();
        let kind = m
            .msg_type
            .filter(|k| !k.trim().is_empty())
            .unwrap_or_else(|| "SYSTEM".into());
        check(
            !title.is_empty()
                && title.chars().count() <= 128
                && kind.len() <= 64
                && !m.msg_content.trim().is_empty(),
        )?;
        let id=sqlx::query("INSERT INTO dnsr1_site_message(user_id,tenant_id,msg_title,msg_content,msg_type) VALUES(?,?,?,?,?)")
            .bind(m.user_id).bind(tid).bind(title).bind(m.msg_content).bind(kind).execute(&mut *tx).await.map_err(db)?.last_insert_id();
        let r = sqlx::query("SELECT * FROM dnsr1_site_message WHERE id=?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
        let result = SiteMessageRecord::decode(&r).map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(result)
    }

    pub async fn assign_member(
        &self,
        a: &AuthContext,
        v: Assignment,
    ) -> AppResult<UserMemberRecord> {
        let expires = v
            .expire_time
            .filter(|t| !t.is_empty())
            .map(|t| NaiveDateTime::parse_from_str(&t, "%Y-%m-%d %H:%M:%S").map_err(|_| invalid()))
            .transpose()?;
        check(expires.is_none_or(|t| t > Utc::now().naive_utc()))?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let tid = manageable(&mut tx, a, v.user_id).await?;
        let row = assign(&mut tx, v.user_id, tid, v.group_id, expires).await?;
        tx.commit().await.map_err(db)?;
        Ok(row)
    }

    pub async fn save_group(&self, a: &AuthContext, v: Group) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let current = if let Some(id) = v.id {
            let r = sqlx::query("SELECT * FROM dnsr1_member_group WHERE id=? FOR UPDATE")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
            Some(MemberGroupRecord::decode(&r).map_err(db)?)
        } else {
            None
        };
        let tid = current
            .as_ref()
            .map(|g| g.tenant_id)
            .or(v.tenant_id)
            .unwrap_or(a.tenant_id);
        check(v.tenant_id.is_none_or(|t| t == tid))?;
        access(&mut tx, a, tid, true).await?;
        let code = v
            .group_code
            .filter(|x| !x.trim().is_empty())
            .map(|x| x.trim().to_uppercase())
            .or_else(|| current.as_ref().map(|x| x.group_code.clone()))
            .unwrap_or_else(|| format!("GROUP_{}", uuid::Uuid::new_v4().simple()));
        let status = v.status.as_deref().unwrap_or("0");
        let default = flag(v.default_flag)?;
        let raw_discount = v.discount_rate.unwrap_or(Decimal::ONE);
        let discount = raw_discount.round_dp(4);
        check(
            !v.group_name.trim().is_empty()
                && v.group_name.chars().count() <= 255
                && code.len() <= 128
                && matches!(status, "0" | "1")
                && (!default || status == "0")
                && v.lowest_points >= Decimal::ZERO
                && v.sold_points >= Decimal::ZERO
                && raw_discount > Decimal::ZERO
                && raw_discount <= Decimal::ONE
                && discount > Decimal::ZERO
                && discount <= Decimal::ONE
                && v.max_records >= 0,
        )?;
        if default {
            sqlx::query(
                "UPDATE dnsr1_member_group SET default_flag=0 WHERE tenant_id=? AND default_flag=1",
            )
            .bind(tid)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        } else if current.as_ref().is_some_and(|g| g.default_flag) {
            return Err(AppError::Conflict("请先设置其他默认会员组".into()));
        }
        let stmt = if v.id.is_some() {
            "UPDATE dnsr1_member_group SET group_code=?,group_name=?,lowest_points=?,sold_points=?,discount_rate=?,max_records=?,require_real_name=?,allow_hidden_domain=?,default_flag=?,status=?,sort_order=? WHERE tenant_id=? AND id=?"
        } else {
            "INSERT INTO dnsr1_member_group(group_code,group_name,lowest_points,sold_points,discount_rate,max_records,require_real_name,allow_hidden_domain,default_flag,status,sort_order,tenant_id,id) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)"
        };
        sqlx::query(stmt)
            .bind(code)
            .bind(v.group_name.trim())
            .bind(v.lowest_points)
            .bind(v.sold_points)
            .bind(discount)
            .bind(v.max_records)
            .bind(flag(v.require_real_name)?)
            .bind(flag(v.allow_hidden_domain)?)
            .bind(default)
            .bind(status)
            .bind(v.sort_order)
            .bind(tid)
            .bind(v.id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn remove_group(&self, a: &AuthContext, id: i64) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = sqlx::query("SELECT * FROM dnsr1_member_group WHERE id=? FOR UPDATE")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
        let g = MemberGroupRecord::decode(&r).map_err(db)?;
        access(&mut tx, a, g.tenant_id, true).await?;
        if id == 1
            || g.default_flag
            || sqlx::query("SELECT id FROM dnsr1_user_member WHERE group_id=? LIMIT 1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?
                .is_some()
        {
            return Err(AppError::Conflict("默认组或已分配的会员组不能删除".into()));
        }
        sqlx::query("DELETE FROM dnsr1_member_group WHERE id=?")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn quick_profile(
        &self,
        a: &AuthContext,
        c: Profile,
        hash: &str,
    ) -> AppResult<UserProfileRecord> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let tid = c.tenant_id.unwrap_or(a.tenant_id);
        access(&mut tx, a, tid, true).await?;
        let name = c.user_name.as_deref().unwrap_or_default().trim();
        let email = c.email.as_deref().unwrap_or_default().trim();
        let nick = c.nick_name.as_deref().unwrap_or_default().trim();
        let status = c.status.as_deref().unwrap_or("0");
        let role = c.role_id.unwrap_or(2);
        check(
            name.chars().count() <= 20
                && email.len() <= 50
                && nick.chars().count() <= 30
                && matches!(status, "0" | "1"),
        )?;
        system::validate_login(name, email)?;
        system::require_install(&mut tx).await?;
        if role != 2 && a.admin_scope() != TenantScope::PlatformAdmin {
            return Err(denied());
        }
        let result=sqlx::query("INSERT INTO sys_user(user_name,nick_name,email,sex,password,status,remark,create_by,pwd_update_date)
            VALUES(?,?,NULLIF(?,''),'2',?,?,?,?,UTC_TIMESTAMP(6))").bind(name).bind(nick).bind(email)
            .bind(hash).bind(status).bind(c.remark).bind(&a.user_name).execute(&mut *tx).await.map_err(db)?;
        let id = i64::try_from(result.last_insert_id()).map_err(|_| invalid())?;
        check(id > 1)?;
        system::assign_roles(&mut tx, a, id, &[role]).await?;
        system::init_account(&mut tx, id, tid).await?;
        sqlx::query("UPDATE dnsr1_user_profile SET status=?,user_category='USER' WHERE user_id=?")
            .bind(status)
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        if let Some(group) = c.group_id {
            assign(&mut tx, id, tid, group, None).await?;
        }
        tx.commit().await.map_err(db)?;
        let mut s = system::profiles();
        s.number("p.user_id=?", id);
        s.number("p.tenant_id=?", tid);
        s.one(&self.pool).await?.ok_or_else(invalid)
    }

    pub async fn edit_profile(&self, a: &AuthContext, v: Profile) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let id = v.user_id.ok_or_else(invalid)?;
        let tid = manageable(&mut tx, a, id).await?;
        check(v.tenant_id.is_none_or(|t| t == tid))?;
        let row=sqlx::query("SELECT u.user_name,COALESCE(u.email,'') email,u.status,p.realname_status,p.phone_auth_status FROM sys_user u JOIN dnsr1_user_profile p ON u.user_id=p.user_id WHERE u.user_id=?")
            .bind(id).fetch_one(&mut *tx).await.map_err(db)?;
        let name = v
            .user_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(row.try_get("user_name").map_err(db)?);
        let email = v.email.unwrap_or(row.try_get("email").map_err(db)?);
        let status = v
            .account_status
            .or(v.status)
            .unwrap_or(row.try_get("status").map_err(db)?);
        let real: i32 = row.try_get("realname_status").map_err(db)?;
        let phone: i32 = row.try_get("phone_auth_status").map_err(db)?;
        if (v.realname_status.is_some_and(|s| s != real)
            || v.phone_auth_status.is_some_and(|s| s != phone))
            && a.admin_scope() != TenantScope::PlatformAdmin
        {
            return Err(denied());
        }
        check(
            matches!(status.as_str(), "0" | "1")
                && name.trim().chars().count() <= 20
                && email.trim().len() <= 50
                && v.nick_name.as_ref().is_none_or(|s| s.chars().count() <= 30)
                && v.realname_status.is_none_or(|s| (0..=3).contains(&s))
                && v.phone_auth_status.is_none_or(|s| (0..=1).contains(&s)),
        )?;
        system::validate_login(name.trim(), email.trim())?;
        sqlx::query("UPDATE sys_user SET user_name=?,nick_name=COALESCE(?,nick_name),email=NULLIF(?,''),status=?,remark=COALESCE(?,remark),update_by=?,update_time=UTC_TIMESTAMP(6) WHERE user_id=?")
            .bind(name.trim()).bind(v.nick_name).bind(email.trim()).bind(&status).bind(v.remark).bind(&a.user_name).bind(id)
            .execute(&mut *tx).await.map_err(db)?;
        sqlx::query("UPDATE dnsr1_user_profile SET status=?,realname_status=?,phone_auth_status=? WHERE user_id=?")
            .bind(status).bind(v.realname_status.unwrap_or(real)).bind(v.phone_auth_status.unwrap_or(phone)).bind(id)
            .execute(&mut *tx).await.map_err(db)?;
        system::invalidate(&mut tx, id).await?;
        tx.commit().await.map_err(db)
    }

    pub async fn manage_profile(
        &self,
        a: &AuthContext,
        id: i64,
        password_hash: Option<&str>,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        manageable(&mut tx, a, id).await?;
        if let Some(hash) = password_hash {
            system::write_password(&mut tx, id, hash, &a.user_name).await?;
        } else {
            sqlx::query("UPDATE sys_user SET del_flag='2',status='1',update_by=?,update_time=UTC_TIMESTAMP(6) WHERE user_id=?")
                .bind(&a.user_name).bind(id).execute(&mut *tx).await.map_err(db)?;
            sqlx::query("UPDATE dnsr1_user_profile SET status='1' WHERE user_id=?")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
            system::invalidate(&mut tx, id).await?;
            for stmt in [
                "DELETE FROM sys_user_role WHERE user_id=?",
                "DELETE FROM sys_user_post WHERE user_id=?",
            ] {
                sqlx::query(stmt)
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
            }
        }
        tx.commit().await.map_err(db)
    }
}
