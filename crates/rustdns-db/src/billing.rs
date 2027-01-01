use crate::{MySqlRepo, db, rows::DecodeRow, select::Select};
use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use rustdns_core::{AppError, AppResult, AuthContext, PageQuery};
use rustdns_domain::billing::{Adjust, Generate, Task, balance_after, parse_points};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{MySql, MySqlConnection, Row, Transaction, mysql::MySqlRow};
use uuid::Uuid;

fn denied() -> AppError {
    AppError::Forbidden("无权操作该账户或兑换资源".into())
}
fn invalid() -> AppError {
    AppError::BadRequest("积分操作参数无效".into())
}
fn expired() -> AppError {
    AppError::BadRequest("兑换码无效、已使用或已过期".into())
}
fn next_status(status: &str) -> Option<String> {
    let n = if status == "UNUSED" { 1 } else { status.strip_prefix("OPEN:")?.parse::<u32>().ok()? };
    match n {
        1 => Some("REDEEMED".into()),
        2..=10000 => Some(format!("OPEN:{}", n - 1)),
        _ => None,
    }
}

#[test]
fn bounded_redemption() {
    assert_eq!(next_status("OPEN:2").as_deref(), Some("OPEN:1"));
    assert_eq!(next_status("OPEN:1"), next_status("UNUSED"));
    assert_eq!(next_status("UNUSED").as_deref(), Some("REDEEMED"));
    for s in ["OPEN:0","OPEN:10001","REDEEMED","DISABLED"] { assert!(next_status(s).is_none()); }
}

fn nonce() -> String {
    Uuid::new_v4().simple().to_string()
}

pub(crate) async fn actor(conn: &mut MySqlConnection, a: &AuthContext) -> AppResult<()> {
    if a.impersonator_user_id.is_some() {
        return Err(denied());
    }
    sqlx::query("SELECT 1 FROM sys_user u JOIN rustdns_session s ON s.user_id=u.user_id
        JOIN dnsr1_user_profile p ON p.user_id=u.user_id AND p.tenant_id=s.tenant_id
        WHERE u.user_id=? AND u.status='0' AND u.del_flag='0' AND u.auth_version=?
        AND s.sid_hash=? AND s.auth_version=u.auth_version AND s.tenant_id=?
        AND s.impersonator_user_id IS NULL AND s.revoked_at IS NULL AND s.expires_at>UTC_TIMESTAMP(6)
        LOCK IN SHARE MODE")
        .bind(a.user_id).bind(a.auth_version).bind(a.sid_hash.as_slice()).bind(a.tenant_id)
        .fetch_optional(conn).await.map_err(db)?.ok_or_else(denied)?;
    Ok(())
}

async fn tenant_of(conn: &mut MySqlConnection, user: i64) -> AppResult<i64> {
    sqlx::query_scalar(
        "SELECT p.tenant_id FROM dnsr1_user_profile p JOIN sys_user u ON u.user_id=p.user_id
        WHERE p.user_id=? AND u.del_flag='0' LOCK IN SHARE MODE",
    )
    .bind(user)
    .fetch_optional(conn)
    .await
    .map_err(db)?
    .ok_or_else(denied)
}

async fn ensure_account(conn: &mut MySqlConnection, user: i64) -> AppResult<()> {
    sqlx::query("INSERT INTO dnsr1_point_account(user_id) VALUES (?) ON DUPLICATE KEY UPDATE user_id=VALUES(user_id)")
        .bind(user).execute(conn).await.map_err(db)?;
    Ok(())
}

pub(crate) struct Posting<'a> {
    pub user: i64,
    pub tenant: i64,
    pub delta: Decimal,
    pub business: &'static str,
    pub key: String,
    pub ledger: Option<String>,
    pub order: Option<&'a str>,
    pub related: Option<i64>,
    pub description: &'a str,
    pub operator: &'a str,
}

// Caller owns the transaction and locks the business record before the account.
// Never retry a posting outside its enclosing order / redemption / DNS transaction.
pub(crate) async fn post(conn: &mut MySqlConnection, p: Posting<'_>) -> AppResult<i64> {
    if p.key.trim().is_empty()
        || p.key.chars().count() > 128
        || (p.delta.is_zero() && p.business != "PAYMENT_TEST")
    {
        return Err(invalid());
    }
    ensure_account(conn, p.user).await?;
    let before: Decimal =
        sqlx::query_scalar("SELECT balance FROM dnsr1_point_account WHERE user_id=? FOR UPDATE")
            .bind(p.user)
            .fetch_one(&mut *conn)
            .await
            .map_err(db)?;
    let after = balance_after(before, p.delta)?;
    let result = sqlx::query("INSERT INTO dnsr1_point_ledger
        (ledger_no,idempotency_key,user_id,biz_type,direction,change_points,balance_before,balance_after,
         related_order_no,related_id,description,tenant_id,create_by) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)")
        .bind(p.ledger.unwrap_or_else(nonce)).bind(p.key).bind(p.user).bind(p.business)
        .bind(if p.delta < Decimal::ZERO {"OUT"} else {"IN"}).bind(p.delta.abs()).bind(before).bind(after)
        .bind(p.order).bind(p.related).bind(p.description).bind(p.tenant).bind(p.operator)
        .execute(&mut *conn).await.map_err(db)?;
    let id = i64::try_from(result.last_insert_id()).map_err(|_| invalid())?;
    if sqlx::query("UPDATE dnsr1_point_account SET balance=?,version=version+1,last_ledger_id=? WHERE user_id=?")
        .bind(after).bind(id).bind(p.user).execute(conn).await.map_err(db)?.rows_affected()!=1 {
        return Err(AppError::Conflict("积分账户状态已变化".into()));
    }
    Ok(id)
}

pub(crate) async fn credit_payment(
    tx: &mut Transaction<'_, MySql>,
    user_id: i64,
    tenant_id: i64,
    points: Decimal,
    order_no: &str,
    test: bool,
) -> AppResult<i64> {
    if points < Decimal::ZERO || (!test && points.is_zero()) || order_no.trim().is_empty() {
        return Err(invalid());
    }
    if tenant_of(tx, user_id).await? != tenant_id {
        return Err(denied());
    }
    let id:i64 = sqlx::query_scalar("SELECT id FROM dnsr1_payment_order WHERE order_no=? AND user_id=? AND tenant_id=? FOR UPDATE")
        .bind(order_no).bind(user_id).bind(tenant_id).fetch_one(&mut **tx).await.map_err(db)?;
    post(
        tx,
        Posting {
            user: user_id,
            tenant: tenant_id,
            delta: points,
            business: if test { "PAYMENT_TEST" } else { "RECHARGE" },
            key: format!("PAYMENT_{order_no}"),
            ledger: None,
            order: Some(order_no),
            related: Some(id),
            description: if test {
                "支付测试商品完成"
            } else {
                "积分充值到账"
            },
            operator: "payment",
        },
    )
    .await
}

pub(crate) async fn register_bonus(conn: &mut MySqlConnection, user: i64) -> AppResult<()> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT config_value FROM dnsr1_system_config
        WHERE tenant_id=0 AND config_key='points.registerBonus' LOCK IN SHARE MODE",
    )
    .fetch_optional(&mut *conn)
    .await
    .map_err(db)?;
    let points = parse_points(
        raw.as_deref()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or("1"),
    )?;
    if !points.is_zero() {
        let key = format!("REGISTER_{user}");
        post(
            conn,
            Posting {
                user,
                tenant: 0,
                delta: points,
                business: "REGISTER_BONUS",
                key: key.clone(),
                ledger: None,
                order: Some(&key),
                related: Some(user),
                description: "注册赠送积分",
                operator: "register",
            },
        )
        .await?;
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerFilter {
    user_id: Option<i64>,
    user_name: Option<String>,
    ledger_no: Option<String>,
    biz_type: Option<String>,
    direction: Option<String>,
    related_order_no: Option<String>,
    tenant_id: Option<i64>,
    #[serde(rename = "params[beginTime]")]
    begin: Option<String>,
    #[serde(rename = "params[endTime]")]
    end: Option<String>,
}

fn stamp(row: &MySqlRow, col: &str) -> Result<Option<String>, sqlx::Error> {
    Ok(row
        .try_get::<Option<NaiveDateTime>, _>(col)?
        .map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string()))
}

fn ledger_order(page: &PageQuery) -> AppResult<Vec<(&'static str, bool)>> {
    const COLUMNS: &[(&str, &str)] = &[
        ("id", "l.id"),
        ("ledgerNo", "l.ledger_no"),
        ("userId", "l.user_id"),
        ("userName", "u.user_name"),
        ("bizType", "l.biz_type"),
        ("direction", "l.direction"),
        ("changePoints", "l.change_points"),
        ("balanceBefore", "l.balance_before"),
        ("balanceAfter", "l.balance_after"),
        ("relatedOrderNo", "l.related_order_no"),
        ("relatedId", "l.related_id"),
        ("description", "l.description"),
        ("tenantId", "l.tenant_id"),
        ("createBy", "l.create_by"),
        ("createTime", "l.create_time"),
    ];
    let mut order = Vec::new();
    if let Some(raw) = page
        .order_by_column
        .as_deref()
        .filter(|v| !v.trim().is_empty())
    {
        for item in raw.split(',') {
            if order.len() >= COLUMNS.len() {
                return Err(invalid());
            }
            let mut words = item.split_whitespace();
            let key = words.next().ok_or_else(invalid)?;
            let &(_, column) = COLUMNS
                .iter()
                .find(|(camel, sql)| {
                    let plain = sql.split_once('.').map_or(*sql, |(_, n)| n);
                    [*camel, *sql, plain]
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(key))
                })
                .ok_or_else(invalid)?;
            let direction = words.next().or(page.is_asc.as_deref()).unwrap_or("asc");
            let desc = match direction.to_ascii_lowercase().as_str() {
                "asc" | "ascending" | "" => false,
                "desc" | "descending" => true,
                _ => return Err(invalid()),
            };
            if words.next().is_some() {
                return Err(invalid());
            }
            order.push((column, desc));
        }
    }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ledger_order_allowlist() {
        let mut p = PageQuery {
            order_by_column: Some("l.create_time DESC,userName asc,change_points".into()),
            ..PageQuery::default()
        };
        assert_eq!(
            ledger_order(&p).unwrap(),
            vec![
                ("l.create_time", true),
                ("u.user_name", false),
                ("l.change_points", false)
            ]
        );
        for raw in [
            "u.password",
            "id,",
            "l.id desc --",
            "id desc;DELETE",
            "u.id",
        ] {
            p.order_by_column = Some(raw.into());
            assert!(ledger_order(&p).is_err());
        }
    }
}

struct Ledger(Value);
impl DecodeRow for Ledger {
    fn decode(r: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self(json!({
            "id":r.try_get::<i64,_>("id")?, "ledgerNo":r.try_get::<String,_>("ledger_no")?,
            "userId":r.try_get::<i64,_>("user_id")?, "userName":r.try_get::<Option<String>,_>("user_name")?,
            "bizType":r.try_get::<String,_>("biz_type")?,
            "direction":if r.try_get::<String,_>("direction")?=="OUT" {2} else {1},
            "changePoints":r.try_get::<Decimal,_>("change_points")?,
            "balanceBefore":r.try_get::<Decimal,_>("balance_before")?, "balanceAfter":r.try_get::<Decimal,_>("balance_after")?,
            "relatedOrderNo":r.try_get::<Option<String>,_>("related_order_no")?,
            "relatedId":r.try_get::<Option<i64>,_>("related_id")?,
            "description":r.try_get::<Option<String>,_>("description")?,
            "tenantId":r.try_get::<i64,_>("tenant_id")?, "createBy":r.try_get::<String,_>("create_by")?,
            "createTime":stamp(r,"create_time")?,
        })))
    }
}

impl MySqlRepo {
    pub async fn point_balance(&self, a: &AuthContext) -> AppResult<Value> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        if tenant_of(&mut tx, a.user_id).await? != a.tenant_id {
            return Err(denied());
        }
        ensure_account(&mut tx, a.user_id).await?;
        let (balance,frozen,version,last):(Decimal,Decimal,i64,Option<i64>)=sqlx::query_as(
            "SELECT balance,frozen_balance,version,last_ledger_id FROM dnsr1_point_account WHERE user_id=?")
            .bind(a.user_id).fetch_one(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(
            json!({"userId":a.user_id,"tenantId":a.tenant_id,"balance":balance,"frozenBalance":frozen,"version":version,"lastLedgerId":last}),
        )
    }

    pub async fn point_ledger(
        &self,
        a: &AuthContext,
        admin: bool,
        q: LedgerFilter,
        page: &PageQuery,
    ) -> AppResult<(Vec<Value>, u64)> {
        if a.roles.iter().any(|r| r == "restricted")
            || (admin && !a.has_permission("dnsr1:points:ledger:list"))
        {
            return Err(denied());
        }
        let mut s = Select::new(
            "l.*,u.user_name",
            "FROM dnsr1_point_ledger l LEFT JOIN sys_user u ON u.user_id=l.user_id WHERE 1=1",
        );
        s.scope(
            if admin {
                a.admin_scope()
            } else {
                a.self_scope()
            },
            "l.tenant_id=?",
            "l.user_id=?",
        );
        if admin {
            if let Some(user) = q.user_id {
                s.number("l.user_id=?", user);
            }
            if let Some(tenant) = q.tenant_id {
                s.number("l.tenant_id=?", tenant);
            }
            s.text(
                "(u.user_name LIKE CONCAT('%',?,'%') OR CAST(l.user_id AS CHAR)=?)",
                q.user_name.as_deref(),
            );
            if let Some(name) = q.user_name.as_deref().filter(|v| !v.is_empty()) {
                s.bind_text(name);
            }
        }
        s.text("l.ledger_no LIKE CONCAT('%',?,'%')", q.ledger_no.as_deref());
        s.text("l.biz_type=?", q.biz_type.as_deref());
        s.text(
            "l.related_order_no LIKE CONCAT('%',?,'%')",
            q.related_order_no.as_deref(),
        );
        s.text("l.create_time>=?", q.begin.as_deref());
        s.text(
            "l.create_time<DATE_ADD(DATE(?),INTERVAL 1 DAY)",
            q.end.as_deref(),
        );
        match q.direction.as_deref() {
            Some("1" | "IN") => s.and("l.direction='IN'"),
            Some("2" | "OUT") => s.and("l.direction='OUT'"),
            None | Some("") => (),
            _ => return Err(invalid()),
        }
        let order = ledger_order(page)?;
        let (rows, total) = s
            .ordered_page::<Ledger>(&self.pool, page, &order, "l.id DESC")
            .await?;
        Ok((rows.into_iter().map(|r| r.0).collect(), total))
    }

    pub async fn adjust_points(&self, a: &AuthContext, x: Adjust) -> AppResult<Value> {
        if !a.has_permission("dnsr1:points:ledger:adjust") {
            return Err(denied());
        }
        let reason = x
            .reason
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .unwrap_or("手动调整");
        if x.points <= Decimal::ZERO || reason.chars().count() > 480 {
            return Err(invalid());
        }
        let (delta, desc) = match x.direction {
            1 => (x.points, format!("管理员充值：{reason}")),
            2 => (-x.points, format!("管理员扣除：{reason}")),
            _ => return Err(invalid()),
        };
        let legacy = x.idempotency_key.is_none();
        let request = x.idempotency_key.unwrap_or_else(nonce);
        if request.trim().is_empty() || request.len() > 96 || !request.is_ascii() {
            return Err(invalid());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let tenant = tenant_of(&mut tx, x.user_id).await?;
        if !a.can_access_tenant(tenant) {
            return Err(denied());
        }
        // Old clients have no request UUID. Serialize against the account and
        // reject an indistinguishable immediate retry. New clients use a stable key.
        if legacy {
            ensure_account(&mut tx, x.user_id).await?;
            sqlx::query("SELECT balance FROM dnsr1_point_account WHERE user_id=? FOR UPDATE")
                .bind(x.user_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
            if sqlx::query(
                "SELECT id FROM dnsr1_point_ledger WHERE user_id=? AND tenant_id=?
                AND biz_type='ADMIN_ADJUST' AND create_by=? AND description=? AND change_points=?
                AND create_time>=UTC_TIMESTAMP(6)-INTERVAL 60 SECOND LIMIT 1 LOCK IN SHARE MODE",
            )
            .bind(x.user_id)
            .bind(tenant)
            .bind(&a.user_name)
            .bind(&desc)
            .bind(x.points)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db)?
            .is_some()
            {
                return Err(AppError::Conflict(
                    "重复调账，请核对流水或指定新的幂等键".into(),
                ));
            }
        }
        let id = post(
            &mut tx,
            Posting {
                user: x.user_id,
                tenant,
                delta,
                business: "ADMIN_ADJUST",
                key: format!("ADJ_{}_{}", a.user_id, request),
                ledger: None,
                order: None,
                related: None,
                description: &desc,
                operator: &a.user_name,
            },
        )
        .await?;
        let row=sqlx::query("SELECT l.*,u.user_name FROM dnsr1_point_ledger l JOIN sys_user u ON u.user_id=l.user_id WHERE l.id=?")
            .bind(id).fetch_one(&mut *tx).await.map_err(db)?;
        let value = Ledger::decode(&row).map_err(db)?.0;
        tx.commit().await.map_err(db)?;
        Ok(value)
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CodeFilter {
    code_value: Option<String>,
    source_type: Option<String>,
    status: Option<String>,
    owner_user_id: Option<i64>,
}

struct Code(Value);
impl DecodeRow for Code {
    fn decode(r: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self(json!({
            "id":r.try_get::<i64,_>("id")?, "codeValue":r.try_get::<String,_>("code_value")?,
            "sourceType":r.try_get::<String,_>("source_type")?, "sourceId":r.try_get::<Option<i64>,_>("source_id")?,
            "ownerUserId":r.try_get::<Option<i64>,_>("owner_user_id")?,
            "ownerUserName":r.try_get::<Option<String>,_>("owner_user_name")?,
            "rewardPoints":r.try_get::<Decimal,_>("reward_points")?, "status":r.try_get::<String,_>("status")?,
            "redeemedByUserId":r.try_get::<Option<i64>,_>("redeemed_by_user_id")?,
            "redeemedByUserName":r.try_get::<Option<String>,_>("redeemed_by_user_name")?,
            "redeemedTime":stamp(r,"redeemed_time")?, "expiresTime":stamp(r,"expires_time")?,
            "ledgerId":r.try_get::<Option<i64>,_>("ledger_id")?,
            "description":r.try_get::<String,_>("description")?,
            "tenantId":r.try_get::<i64,_>("tenant_id")?, "createBy":r.try_get::<String,_>("create_by")?,
            "createTime":stamp(r,"create_time")?,
        })))
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskFilter {
    task_code: Option<String>,
    task_name: Option<String>,
    status: Option<String>,
    provider: Option<String>,
}

struct Reward(Value);
impl DecodeRow for Reward {
    fn decode(r: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self(json!({
            "id":r.try_get::<i64,_>("id")?, "taskCode":r.try_get::<String,_>("task_code")?,
            "taskName":r.try_get::<String,_>("task_name")?, "provider":"MANUAL", "verifyMode":"MANUAL",
            "description":r.try_get::<Option<String>,_>("description")?,
            "rewardPoints":r.try_get::<Decimal,_>("reward_points")?,
            "actionUrl":r.try_get::<Option<String>,_>("action_url")?,
            "requirements":r.try_get::<Option<String>,_>("requirements")?,
            "contentHtml":r.try_get::<Option<String>,_>("content_html")?,
            "status":r.try_get::<String,_>("status")?, "sortOrder":r.try_get::<i32,_>("sort_order")?,
            "createTime":stamp(r,"create_time")?, "updateTime":stamp(r,"update_time")?,
        })))
    }
}

async fn enabled(conn: &mut MySqlConnection, tenant: i64) -> AppResult<bool> {
    let flag: Option<String> = sqlx::query_scalar(
        "SELECT config_value FROM dnsr1_system_config
        WHERE tenant_id=? AND config_key='exchange.enabled' LOCK IN SHARE MODE",
    )
    .bind(tenant)
    .fetch_optional(conn)
    .await
    .map_err(db)?;
    Ok(flag.as_deref() == Some("1"))
}

fn closed() -> AppError {
    AppError::BadRequest("兑换中心暂未开放".into())
}

impl MySqlRepo {
    pub async fn exchange_settings(
        &self,
        a: &AuthContext,
        change: Option<bool>,
    ) -> AppResult<Value> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        if let Some(flag) = change {
            if !a.has_permission("dnsr1:exchange:config:edit") {
                return Err(denied());
            }
            sqlx::query("INSERT INTO dnsr1_system_config(tenant_id,config_key,config_value)
                VALUES (?,'exchange.enabled',?) ON DUPLICATE KEY UPDATE config_value=VALUES(config_value)")
                .bind(a.tenant_id).bind(if flag {"1"} else {"0"}).execute(&mut *tx).await.map_err(db)?;
        } else if !a.has_permission("dnsr1:exchange:code:list") {
            return Err(denied());
        }
        let flag = enabled(&mut tx, a.tenant_id).await?;
        tx.commit().await.map_err(db)?;
        Ok(json!({"enabled":flag}))
    }

    pub async fn generate_codes(&self, a: &AuthContext, x: Generate) -> AppResult<Vec<Value>> {
        if !a.has_permission("dnsr1:exchange:code:add") {
            return Err(denied());
        }
        let count = x.count.unwrap_or(1);
        let uses = x.max_uses.unwrap_or(1);
        if !(1..=10000).contains(&uses) || (uses > 1 && x.owner_user_id.is_some()) {
            return Err(invalid());
        }
        let status = if uses == 1 { "UNUSED".to_owned() } else { format!("OPEN:{uses}") };
        let desc = x
            .description
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("兑换中心积分卡密");
        if !(1..=100).contains(&count)
            || x.points <= Decimal::ZERO
            || x.points > Decimal::from(100000)
            || desc.chars().count() > 500
            || x.expires_time.is_some_and(|t| t <= Utc::now())
        {
            return Err(invalid());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        if let Some(owner) = x.owner_user_id {
            if tenant_of(&mut tx, owner).await? != a.tenant_id {
                return Err(denied());
            }
        }
        let mut codes = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let code = format!("BY-{}", nonce().to_ascii_uppercase());
            let id=sqlx::query("INSERT INTO dnsr1_exchange_code
                (tenant_id,code_value,reward_points,description,expires_time,owner_user_id,create_by,status) VALUES (?,?,?,?,?,?,?,?)")
                .bind(a.tenant_id).bind(&code).bind(x.points).bind(desc).bind(x.expires_time.map(|t|t.naive_utc()))
                .bind(x.owner_user_id).bind(&a.user_name).bind(&status).execute(&mut *tx).await.map_err(db)?.last_insert_id();
            codes.push(json!({"id":id,"codeValue":code,"sourceType":"MANUAL","status":"UNUSED","maxUses":uses,"rewardPoints":x.points,
                "description":desc,"expiresTime":x.expires_time.map(|t|t.format("%Y-%m-%d %H:%M:%S").to_string()),
                "ownerUserId":x.owner_user_id,"tenantId":a.tenant_id}));
        }
        tx.commit().await.map_err(db)?;
        Ok(codes)
    }

    pub async fn exchange_codes(
        &self,
        a: &AuthContext,
        q: CodeFilter,
        page: Option<&PageQuery>,
    ) -> AppResult<(Vec<Value>, u64)> {
        if a.impersonator_user_id.is_some() {
            return Err(denied());
        }
        let mut s = Select::new(
            "c.*,ou.user_name AS owner_user_name,ru.user_name AS redeemed_by_user_name",
            "FROM dnsr1_exchange_code c LEFT JOIN sys_user ou ON ou.user_id=c.owner_user_id
            LEFT JOIN sys_user ru ON ru.user_id=c.redeemed_by_user_id WHERE 1=1",
        );
        s.number("c.tenant_id=?", a.tenant_id);
        let (rows, total) = if let Some(page) = page {
            if !a.has_permission("dnsr1:exchange:code:list") {
                return Err(denied());
            }
            s.text(
                "c.code_value LIKE CONCAT('%',?,'%')",
                q.code_value.as_deref(),
            );
            s.text("c.source_type=?", q.source_type.as_deref());
            s.text("c.status=?", q.status.as_deref());
            if let Some(owner) = q.owner_user_id {
                s.number("c.owner_user_id=?", owner);
            }
            s.page::<Code>(&self.pool, page, "c.id DESC", &[]).await?
        } else {
            self.ensure_exchange(a).await?;
            s.number("c.owner_user_id=?", a.user_id);
            let rows = s.all::<Code>(&self.pool, "c.id DESC").await?;
            let total = rows.len() as u64;
            (rows, total)
        };
        Ok((rows.into_iter().map(|r| r.0).collect(), total))
    }

    async fn ensure_exchange(&self, a: &AuthContext) -> AppResult<()> {
        let mut conn = self.pool.acquire().await.map_err(db)?;
        if !enabled(&mut conn, a.tenant_id).await? {
            return Err(closed());
        }
        Ok(())
    }

    pub async fn redeem_code(&self, a: &AuthContext, raw: &str) -> AppResult<Value> {
        use rustdns_core::{models::RateLimitDecision, repos::RateLimitRepo};
        use sha2::{Digest, Sha256};
        let key: [u8; 32] =
            Sha256::digest(format!("exchange:redeem:{}", a.user_id).as_bytes()).into();
        if matches!(
            self.record_hit(&key, 60, 30, 60).await?,
            RateLimitDecision::Locked { .. }
        ) {
            return Err(AppError::TooManyRequests("兑换请求过于频繁".into()));
        }
        let code = raw.trim().to_ascii_uppercase();
        if !(1..=64).contains(&code.len())
            || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(expired());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        if a.has_permission("dnsr1:exchange:code:add") {
            return Err(denied());
        }
        // The code row serializes all claimants. Legacy UNUSED means one use.
        let (id,points,desc,status):(i64,Decimal,String,String)=sqlx::query_as(
            "SELECT id,reward_points,description,status FROM dnsr1_exchange_code
            WHERE code_value=? AND tenant_id=? AND source_type='MANUAL'
            AND (owner_user_id IS NULL OR owner_user_id=?)
            AND (expires_time IS NULL OR expires_time>UTC_TIMESTAMP(6)) FOR UPDATE")
            .bind(&code).bind(a.tenant_id).bind(a.user_id).fetch_optional(&mut *tx).await.map_err(db)?.ok_or_else(expired)?;
        let next = next_status(&status).ok_or_else(expired)?;
        let key = format!("EXCHANGE_{id}");
        if sqlx::query("SELECT 1 FROM dnsr1_point_ledger WHERE tenant_id=? AND user_id=? AND biz_type='EXCHANGE_CODE' AND idempotency_key=?")
            .bind(a.tenant_id).bind(a.user_id).bind(&key).fetch_optional(&mut *tx).await.map_err(db)?.is_some() {
            return Err(expired());
        }
        if points <= Decimal::ZERO {
            return Err(expired());
        }
        let ledger = post(
            &mut tx,
            Posting {
                user: a.user_id,
                tenant: a.tenant_id,
                delta: points,
                business: "EXCHANGE_CODE",
                key,
                ledger: None,
                order: Some(&code),
                related: Some(id),
                description: &desc,
                operator: &a.user_name,
            },
        )
        .await?;
        if sqlx::query("UPDATE dnsr1_exchange_code SET status=?,redeemed_by_user_id=?,redeemed_time=UTC_TIMESTAMP(6),
            ledger_id=? WHERE id=? AND tenant_id=? AND status=? AND (owner_user_id IS NULL OR owner_user_id=?)
            AND (expires_time IS NULL OR expires_time>UTC_TIMESTAMP(6))")
            .bind(next).bind(a.user_id).bind(ledger).bind(id).bind(a.tenant_id).bind(status).bind(a.user_id)
            .execute(&mut *tx).await.map_err(db)?.rows_affected()!=1 {return Err(expired());}
        tx.commit().await.map_err(db)?;
        Ok(json!({"points":points,"ledgerId":ledger,"message":"兑换成功，积分已到账"}))
    }

    pub async fn reward_tasks(
        &self,
        a: &AuthContext,
        q: TaskFilter,
        page: Option<&PageQuery>,
    ) -> AppResult<(Vec<Value>, u64)> {
        let mut s = Select::new("*", "FROM dnsr1_reward_task WHERE 1=1");
        s.number("tenant_id=?", a.tenant_id);
        let (rows, total) = if let Some(page) = page {
            if !a.has_permission("dnsr1:exchange:config:edit") {
                return Err(denied());
            }
            s.text("task_code LIKE CONCAT('%',?,'%')", q.task_code.as_deref());
            s.text("task_name LIKE CONCAT('%',?,'%')", q.task_name.as_deref());
            s.text("status=?", q.status.as_deref());
            if q.provider
                .as_deref()
                .is_some_and(|p| !p.is_empty() && p != "MANUAL")
            {
                return Ok((vec![], 0));
            }
            s.page::<Reward>(&self.pool, page, "sort_order,id", &[])
                .await?
        } else {
            self.ensure_exchange(a).await?;
            s.and("status='0'");
            let rows = s.all::<Reward>(&self.pool, "sort_order,id").await?;
            let total = rows.len() as u64;
            (rows, total)
        };
        Ok((rows.into_iter().map(|r| r.0).collect(), total))
    }

    pub async fn save_reward_task(&self, a: &AuthContext, mut x: Task) -> AppResult<Value> {
        if !a.has_permission("dnsr1:exchange:config:edit") {
            return Err(denied());
        }
        x.validate()?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let id = if let Some(id) = x.id {
            sqlx::query("SELECT id FROM dnsr1_reward_task WHERE id=? AND tenant_id=? AND task_code=? FOR UPDATE")
                .bind(id).bind(a.tenant_id).bind(&x.task_code).fetch_one(&mut *tx).await.map_err(db)?;
            sqlx::query("UPDATE dnsr1_reward_task SET task_name=?,description=?,reward_points=?,action_url=?,
                requirements=?,content_html=?,sort_order=?,status=?,update_by=? WHERE id=? AND tenant_id=?")
                .bind(x.task_name).bind(x.description).bind(x.reward_points).bind(x.action_url).bind(x.requirements)
                .bind(x.content_html).bind(x.sort_order.unwrap_or(100)).bind(x.status.as_deref().unwrap_or("0"))
                .bind(&a.user_name).bind(id).bind(a.tenant_id).execute(&mut *tx).await.map_err(db)?;
            id
        } else {
            sqlx::query("INSERT INTO dnsr1_reward_task(task_name,description,reward_points,action_url,requirements,
                content_html,sort_order,status,create_by,task_code,tenant_id) VALUES (?,?,?,?,?,?,?,?,?,?,?)")
                .bind(x.task_name).bind(x.description).bind(x.reward_points).bind(x.action_url).bind(x.requirements)
                .bind(x.content_html).bind(x.sort_order.unwrap_or(100)).bind(x.status.as_deref().unwrap_or("0"))
                .bind(&a.user_name).bind(x.task_code).bind(a.tenant_id).execute(&mut *tx).await.map_err(db)?.last_insert_id() as i64
        };
        let row = sqlx::query("SELECT * FROM dnsr1_reward_task WHERE id=? AND tenant_id=?")
            .bind(id)
            .bind(a.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
        let value = Reward::decode(&row).map_err(db)?.0;
        tx.commit().await.map_err(db)?;
        Ok(value)
    }
}
