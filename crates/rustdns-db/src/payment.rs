//! Package pricing and exactly-once payment posting. No network operations
//! occur inside a payment transaction.
use crate::{MySqlRepo, db, rows::DecodeRow, select::Select};
use chrono::NaiveDateTime;
use rust_decimal::{Decimal, RoundingStrategy::MidpointAwayFromZero};
use rustdns_core::{AppError, AppResult, AuthContext, PageQuery, serde_dt};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, MySqlConnection, mysql::MySqlRow};
use std::collections::BTreeMap;
use uuid::Uuid;

type Fields = BTreeMap<String, String>;

fn bad() -> AppError {
    AppError::BadRequest("支付参数无效".into())
}
fn denied() -> AppError {
    AppError::Forbidden("无权操作该支付资源".into())
}
fn conflict() -> AppError {
    AppError::Conflict("订单状态或交易信息不一致".into())
}

/// Reject excessive scale before parsing, including differences smaller than a
/// cent. Decimal::from_str_exact avoids rounding long callback strings.
pub fn exact(text: &str, scale: usize) -> AppResult<Decimal> {
    if scale > 18 {
        return Err(bad());
    }
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, fractional) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty()
        || whole.len() > 18 - scale
        || fractional.len() > scale
        || digits.ends_with('.')
        || !whole
            .bytes()
            .chain(fractional.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(bad());
    }
    Decimal::from_str_exact(text).map_err(|_| bad())
}

fn upstream(amount: Decimal, rate: Decimal) -> AppResult<Decimal> {
    if amount <= Decimal::ZERO || rate < Decimal::ZERO || rate >= Decimal::from(100) {
        return Err(bad());
    }
    let factor = Decimal::ONE + rate / Decimal::from(100);
    let result = (amount / factor)
        .round_dp_with_strategy(8, MidpointAwayFromZero)
        .round_dp_with_strategy(2, MidpointAwayFromZero);
    if result <= Decimal::ZERO {
        return Err(bad());
    }
    Ok(result)
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Package {
    pub id: i64,
    pub tenant_id: i64,
    pub package_name: String,
    pub package_type: String,
    pub points: Decimal,
    pub amount: Decimal,
    pub payable_amount: Decimal,
    pub visible_to_user: i32,
    pub sort_order: i32,
    pub status: String,
}

impl DecodeRow for Package {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Self::from_row(row)
    }
}

pub struct PackageEdit {
    pub id: Option<i64>,
    pub tenant_id: Option<i64>,
    pub package_name: String,
    pub package_type: String,
    pub amount: Decimal,
    pub points: Decimal,
    pub visible_to_user: i32,
    pub sort_order: i32,
    pub status: String,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    id: i64,
    order_no: String,
    tenant_id: i64,
    user_id: i64,
    user_name: Option<String>,
    package_id: Option<i64>,
    gateway_code: String,
    payment_type: String,
    gateway_trade_no: Option<String>,
    subject: String,
    amount: Decimal,
    payable_amount: Decimal,
    fee_rate_percent: Decimal,
    gateway_amount: Option<Decimal>,
    points: Decimal,
    status: i32,
    notify_count: i32,
    #[serde(serialize_with = "serde_dt::naive")]
    create_time: NaiveDateTime,
    #[serde(serialize_with = "serde_dt::naive_option")]
    paid_time: Option<NaiveDateTime>,
    #[serde(serialize_with = "serde_dt::naive_option")]
    last_notify_time: Option<NaiveDateTime>,
}

impl DecodeRow for Order {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Self::from_row(row)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filters {
    package_name: Option<String>,
    package_type: Option<String>,
    status: Option<String>,
    order_no: Option<String>,
    user_id: Option<String>,
    tenant_id: Option<String>,
}

fn filter_id(query: &mut Select, predicate: &'static str, text: Option<&str>) -> AppResult<()> {
    if let Some(value) = text.filter(|v| !v.is_empty()) {
        query.number(predicate, value.parse().map_err(|_| bad())?);
    }
    Ok(())
}

fn packages() -> Select {
    Select::new(
        "p.*,p.amount AS payable_amount",
        "FROM dnsr1_point_package p WHERE p.del_flag='0'",
    )
}

fn orders() -> Select {
    Select::new(
        "o.*,u.user_name",
        "FROM dnsr1_payment_order o LEFT JOIN sys_user u ON u.user_id=o.user_id WHERE 1=1",
    )
}

use crate::billing::actor as live;

fn enabled(config: &Fields, key: &str) -> bool {
    config
        .get(key)
        .is_some_and(|s| s == "1" || s.eq_ignore_ascii_case("true"))
}

// Never fall back to another tenant's merchant key.
async fn settings(conn: &mut MySqlConnection, tenant: i64) -> AppResult<Fields> {
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT config_key,config_value FROM dnsr1_system_config
        WHERE tenant_id=? AND (config_key LIKE 'epay.%' OR config_key='payment.customPointsEnabled')
        LOCK IN SHARE MODE",
    )
    .bind(tenant)
    .fetch_all(conn)
    .await
    .map_err(db)?;
    let mut config: Fields = rows.into_iter().collect();
    if !enabled(&config, "epay.enabled") {
        return Err(AppError::ServiceUnavailable("易支付未启用".into()));
    }
    let pid = config.get("epay.pid").ok_or_else(bad)?;
    if !identifier(pid, 64) {
        return Err(bad());
    }
    let mode = config
        .entry("epay.mode".into())
        .or_insert_with(|| "V1".into());
    mode.make_ascii_uppercase();
    if !matches!(mode.as_str(), "V1" | "V2") {
        return Err(bad());
    }
    Ok(config)
}

pub struct Purchase {
    pub package_id: Option<i64>,
    pub points: Option<Decimal>,
    pub method: String,
    pub ip: String,
}

pub struct Quote<'a> {
    pub order_no: &'a str,
    pub subject: &'a str,
    pub gateway_amount: Decimal,
    pub payment_type: &'a str,
    pub ip: &'a str,
}

impl MySqlRepo {
    pub async fn active_packages(&self, a: &AuthContext) -> AppResult<Vec<Package>> {
        let mut s = packages();
        s.number("p.tenant_id=?", a.tenant_id);
        s.and("p.status='0' AND p.visible_to_user=1 AND p.package_type='NORMAL'");
        s.all(&self.pool, "p.sort_order,p.id").await
    }

    pub async fn payment_packages(
        &self,
        a: &AuthContext,
        f: Filters,
        page: &PageQuery,
    ) -> AppResult<(Vec<Package>, u64)> {
        let mut s = packages();
        s.tenant(a.admin_scope(), "p.tenant_id=?");
        s.text(
            "p.package_name LIKE CONCAT('%',?,'%')",
            f.package_name.as_deref(),
        );
        s.text("p.package_type=?", f.package_type.as_deref());
        s.text("p.status=?", f.status.as_deref());
        filter_id(&mut s, "p.tenant_id=?", f.tenant_id.as_deref())?;
        s.page(
            &self.pool,
            page,
            "p.sort_order,p.id",
            &[("amount", "p.amount"), ("points", "p.points")],
        )
        .await
    }

    pub async fn save_package(&self, a: &AuthContext, p: PackageEdit) -> AppResult<()> {
        let tenant = p.tenant_id.unwrap_or(a.tenant_id);
        if !a.can_access_tenant(tenant) || tenant < 0 {
            return Err(denied());
        }
        let name = p.package_name.trim();
        if name.is_empty()
            || name.chars().count() > 100
            || name.chars().any(char::is_control)
            || name.contains('&')
            || !matches!(p.status.as_str(), "0" | "1")
            || !matches!(p.visible_to_user, 0 | 1)
            || !matches!(p.package_type.as_str(), "NORMAL" | "PAYMENT_TEST")
            || p.points < Decimal::ZERO
            || (p.package_type == "NORMAL" && p.points <= Decimal::ZERO)
            || p.amount <= Decimal::ZERO
        {
            return Err(bad());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        live(&mut tx, a).await?;
        let result = if let Some(id) = p.id {
            sqlx::query(
                "UPDATE dnsr1_point_package SET package_name=?, package_type=?, points=?, amount=?,
                visible_to_user=?, sort_order=?, status=?, update_by=?, update_time=UTC_TIMESTAMP(6)
                WHERE id=? AND tenant_id=? AND del_flag='0'",
            )
            .bind(name)
            .bind(p.package_type)
            .bind(p.points)
            .bind(p.amount)
            .bind(p.visible_to_user)
            .bind(p.sort_order)
            .bind(p.status)
            .bind(a.user_id)
            .bind(id)
            .bind(tenant)
            .execute(&mut *tx)
            .await
            .map_err(db)?
        } else {
            sqlx::query("INSERT INTO dnsr1_point_package (package_name,package_type,points,amount,visible_to_user,
                sort_order,status,tenant_id,create_by,update_by,create_time,update_time)
                VALUES (?,?,?,?,?,?,?,?,?,?,UTC_TIMESTAMP(6),UTC_TIMESTAMP(6))")
                .bind(name).bind(p.package_type).bind(p.points).bind(p.amount).bind(p.visible_to_user)
                .bind(p.sort_order).bind(p.status).bind(tenant).bind(a.user_id).bind(a.user_id)
                .execute(&mut *tx).await.map_err(db)?
        };
        if result.rows_affected() != 1 {
            return Err(conflict());
        }
        tx.commit().await.map_err(db)
    }

    pub async fn remove_package(&self, a: &AuthContext, id: i64) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        live(&mut tx, a).await?;
        let tenant: i64 = sqlx::query_scalar(
            "SELECT tenant_id FROM dnsr1_point_package WHERE id=? AND del_flag='0' FOR UPDATE",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        if !a.can_access_tenant(tenant) {
            return Err(denied());
        }
        sqlx::query("UPDATE dnsr1_point_package SET del_flag='1',update_by=?,update_time=UTC_TIMESTAMP(6) WHERE id=?")
            .bind(a.user_id).bind(id).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn payment_orders(
        &self,
        a: &AuthContext,
        f: Filters,
        page: &PageQuery,
    ) -> AppResult<(Vec<Order>, u64)> {
        if !a.has_permission("dnsr1:payment:order:list") || a.impersonator_user_id.is_some() {
            return Err(denied());
        }
        let mut s = orders();
        if a.tenant_id != 0 {
            s.text("EXISTS (SELECT 1 FROM dnsr1_tenant t WHERE t.id=o.tenant_id AND t.status='0' AND t.can_view_orders=1 AND (t.expire_time IS NULL OR t.expire_time>UTC_TIMESTAMP()) AND t.id=?)",Some(&a.tenant_id.to_string()));
        }
        s.tenant(a.admin_scope(), "o.tenant_id=?");
        s.text("o.order_no LIKE CONCAT('%',?,'%')", f.order_no.as_deref());
        filter_id(&mut s, "o.status=?", f.status.as_deref())?;
        filter_id(&mut s, "o.user_id=?", f.user_id.as_deref())?;
        filter_id(&mut s, "o.tenant_id=?", f.tenant_id.as_deref())?;
        s.page(
            &self.pool,
            page,
            "o.id DESC",
            &[("amount", "o.amount"), ("createTime", "o.create_time")],
        )
        .await
    }

    pub async fn own_payment_order(&self, a: &AuthContext, no: &str) -> AppResult<Option<Order>> {
        if !identifier(no, 64) {
            return Err(bad());
        }
        let mut s = orders();
        s.scope(a.self_scope(), "o.tenant_id=?", "o.user_id=?");
        s.text("o.order_no=?", Some(no));
        s.one(&self.pool).await
    }

    pub async fn create_payment_order(
        &self,
        a: &AuthContext,
        p: Purchase,
        sign: impl FnOnce(&Fields, Quote<'_>) -> AppResult<String> + Send,
    ) -> AppResult<Value> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        live(&mut tx, a).await?;
        let config = settings(&mut tx, a.tenant_id).await?;
        let methods = config
            .get("epay.enabledMethods")
            .map_or("alipay,wxpay,qqpay", String::as_str);
        if !matches!(p.method.as_str(), "alipay" | "wxpay" | "qqpay")
            || !methods.split(',').any(|m| m.trim() == p.method)
        {
            return Err(bad());
        }
        let (amount, points, subject, kind) = if let Some(id) = p.package_id {
            let item=sqlx::query_as::<_,Package>("SELECT p.*,p.amount AS payable_amount FROM dnsr1_point_package p
                WHERE p.id=? AND p.tenant_id=? AND p.status='0' AND p.del_flag='0' LOCK IN SHARE MODE")
                .bind(id).bind(a.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
            if (item.visible_to_user != 1 || item.package_type == "PAYMENT_TEST")
                && !a.has_permission("dnsr1:payment:package:edit")
            {
                return Err(denied());
            }
            if !matches!(item.package_type.as_str(), "NORMAL" | "PAYMENT_TEST")
                || item.points < Decimal::ZERO
                || (item.package_type == "NORMAL" && item.points <= Decimal::ZERO)
            {
                return Err(bad());
            }
            (
                item.amount,
                item.points,
                item.package_name,
                item.package_type,
            )
        } else {
            if !enabled(&config, "payment.customPointsEnabled") {
                return Err(denied());
            }
            let points = p.points.ok_or_else(bad)?;
            if points <= Decimal::ZERO || points > Decimal::from(100000) || points.scale() > 2 {
                return Err(bad());
            }
            (
                points,
                points,
                format!("充值{}积分", points.normalize()),
                "NORMAL".to_string(),
            )
        };
        let rate = exact(
            config
                .get("epay.feeRatePercent")
                .filter(|s| !s.is_empty())
                .map_or("0", String::as_str),
            4,
        )?;
        let gateway = upstream(amount, rate)?;
        let no = format!("P{}", Uuid::new_v4().simple());
        let url = sign(
            &config,
            Quote {
                order_no: &no,
                subject: &subject,
                gateway_amount: gateway,
                payment_type: &p.method,
                ip: &p.ip,
            },
        )?;
        sqlx::query("INSERT INTO dnsr1_payment_order (order_no,tenant_id,user_id,package_id,package_type,subject,
            gateway_code,merchant_pid,api_mode,payment_type,amount,payable_amount,fee_rate_percent,gateway_amount,
            points,client_ip,create_time) VALUES (?,?,?,?,?,?,'epay',?,?,?,?,?,?,?,?,?,UTC_TIMESTAMP(6))")
            .bind(&no).bind(a.tenant_id).bind(a.user_id).bind(p.package_id).bind(kind).bind(&subject)
            .bind(&config["epay.pid"]).bind(&config["epay.mode"]).bind(&p.method).bind(amount).bind(amount)
            .bind(rate).bind(gateway).bind(points).bind(&p.ip).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(
            json!({"orderNo":no,"payUrl":url,"amount":amount,"payableAmount":amount,
            "feeRatePercent":rate,"points":points,"paymentType":p.method,"status":0}),
        )
    }
}

fn identifier(value: &str, limit: usize) -> bool {
    !value.is_empty()
        && value.len() <= limit
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

#[derive(FromRow)]
struct LockedOrder {
    id: i64,
    order_no: String,
    tenant_id: i64,
    user_id: i64,
    gateway_code: String,
    merchant_pid: String,
    api_mode: String,
    payment_type: String,
    gateway_trade_no: Option<String>,
    amount: Decimal,
    gateway_amount: Option<Decimal>,
    points: Decimal,
    package_type: String,
    status: i32,
}

pub enum PaymentEvent<'a> {
    Callback {
        params: &'a Fields,
        browser: bool,
    },
    Supplement {
        actor: &'a AuthContext,
        reason: &'a str,
        trade: Option<&'a str>,
    },
}

fn field<'a>(params: &'a Fields, key: &str) -> AppResult<&'a str> {
    params
        .get(key)
        .map(String::as_str)
        .filter(|v| !v.is_empty())
        .ok_or_else(bad)
}

// Some gateways pad cents with extra zeroes. Never round a nonzero digit.
fn callback_amount(text: &str) -> AppResult<Decimal> {
    if text.len() > 64 || text.starts_with('-') || text.ends_with('.') {
        return Err(bad());
    }
    let normalized = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        text
    };
    if text.matches('.').count() > 1 {
        return Err(bad());
    }
    exact(normalized, 2)
}

fn verify_fields(order: &LockedOrder, config: &Fields, params: &Fields) -> AppResult<()> {
    let amount = order
        .gateway_amount
        .filter(|v| *v > Decimal::ZERO)
        .unwrap_or(order.amount);
    if amount <= Decimal::ZERO
        || callback_amount(field(params, "money")?)? != amount
        || field(params, "out_trade_no")? != order.order_no
        || field(params, "pid")? != order.merchant_pid
        || config["epay.mode"] != order.api_mode
        || params
            .get("type")
            .is_some_and(|t| !t.is_empty() && *t != order.payment_type)
        || ["currency", "currency_code", "fee_type"]
            .iter()
            .any(|key| params.get(*key).is_some_and(|c| c != "CNY"))
        || params
            .get("param")
            .is_some_and(|p| !p.is_empty() && *p != order.user_id.to_string())
    {
        return Err(conflict());
    }
    Ok(())
}

pub struct BillingService<'a>(pub &'a MySqlRepo);
impl BillingService<'_> {
    /// All sources share one commit boundary. The trade unique key prevents
    /// reusing a signed transaction across distinct orders; the order lock
    /// serializes browser redirects, server notifications and staff overrides.
    pub async fn settle_payment_order(&self, no: &str, event: PaymentEvent<'_>) -> AppResult<bool> {
        let callback = match &event {
            PaymentEvent::Callback { params, browser } => Some((*params, *browser)),
            _ => None,
        };
        let mut outcome = "REJECTED";
        let result = self.post_order(no, event, &mut outcome).await;
        // The posting transaction has released its locks or rolled back by now.
        // Never commit a partial payment just to preserve failure diagnostics.
        if result.is_err()
            && let Some((params, browser)) = callback
            && identifier(no, 64)
        {
            self.audit_failure(no, params, browser, outcome).await?;
        }
        result
    }

    async fn audit_failure(
        &self,
        no: &str,
        params: &Fields,
        browser: bool,
        label: &str,
    ) -> AppResult<()> {
        let mut tx = self.0.pool.begin().await.map_err(db)?;
        let Some(tenant) = sqlx::query_scalar::<_, i64>(
            "SELECT tenant_id FROM dnsr1_payment_order WHERE order_no=? FOR UPDATE",
        )
        .bind(no)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?
        else {
            return Ok(());
        };
        let digest = Sha256::digest(serde_json::to_vec(params).map_err(|_| bad())?).to_vec();
        let verified = match label {
            "BAD_SIGN" => Some(false),
            "NOT_SUCCESS" | "REJECTED" => None,
            _ => Some(true),
        };
        sqlx::query(
            "INSERT INTO dnsr1_payment_notify_log
            (tenant_id,order_no,source,outcome,signature_verified,request_sha256,create_time)
            SELECT ?,?,?,?,?,?,UTC_TIMESTAMP(6) FROM DUAL WHERE NOT EXISTS (
                SELECT 1 FROM dnsr1_payment_notify_log WHERE tenant_id=? AND order_no=?
                AND outcome=? AND create_time>UTC_TIMESTAMP(6)-INTERVAL 1 MINUTE)",
        )
        .bind(tenant)
        .bind(no)
        .bind(if browser { "RETURN" } else { "NOTIFY" })
        .bind(label)
        .bind(verified)
        .bind(digest)
        .bind(tenant)
        .bind(no)
        .bind(label)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)
    }

    async fn post_order(
        &self,
        no: &str,
        event: PaymentEvent<'_>,
        outcome: &mut &'static str,
    ) -> AppResult<bool> {
        if !identifier(no, 64) {
            return Err(bad());
        }
        let mut tx = self.0.pool.begin().await.map_err(db)?;
        let order = sqlx::query_as::<_, LockedOrder>(
            "SELECT * FROM dnsr1_payment_order WHERE order_no=? FOR UPDATE",
        )
        .bind(no)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        if order.order_no != no || order.gateway_code != "epay" {
            return Err(conflict());
        }

        let manual = format!("MANUAL-{no}");
        let (source, operator, reason, trade, digest) = match event {
            PaymentEvent::Callback { params, browser } => {
                let config = settings(&mut tx, order.tenant_id).await?;
                let verified = rustdns_adapters::payment::verify(
                    &config,
                    params,
                    chrono::Utc::now().timestamp(),
                );
                let failure = if verified.is_err() {
                    Some(
                        if params.get("trade_status").is_none_or(|v| {
                            !matches!(
                                v.to_ascii_uppercase().as_str(),
                                "TRADE_SUCCESS" | "TRADE_FINISHED"
                            )
                        }) {
                            "NOT_SUCCESS"
                        } else {
                            "BAD_SIGN"
                        },
                    )
                } else if params
                    .get("money")
                    .and_then(|v| callback_amount(v).ok())
                    .is_none_or(|v| v <= Decimal::ZERO)
                {
                    Some("BAD_AMOUNT")
                } else if verify_fields(&order, &config, params).is_err() {
                    Some("AMOUNT_MISMATCH_OR_ORDER")
                } else {
                    None
                };
                let digest =
                    Sha256::digest(serde_json::to_vec(params).map_err(|_| bad())?).to_vec();
                if let Some(label) = failure {
                    *outcome = label;
                    return Err(bad());
                }
                *outcome = "BAD_TRADE_NO";
                let trade = field(params, "trade_no")?;
                if !identifier(trade, 128) || trade.to_ascii_uppercase().starts_with("MANUAL-") {
                    return Err(bad());
                }
                *outcome = if matches!(order.status, 0 | 1) {
                    "TRADE_CONFLICT"
                } else {
                    "BAD_STATUS"
                };
                (
                    if browser { "RETURN" } else { "NOTIFY" },
                    None,
                    None,
                    trade,
                    Some(digest),
                )
            }
            PaymentEvent::Supplement {
                actor,
                reason,
                trade,
            } => {
                if !actor.has_permission("dnsr1:payment:order:supplement")
                    || !actor.can_access_tenant(order.tenant_id)
                {
                    return Err(denied());
                }
                live(&mut tx, actor).await?;
                let reason = reason.trim();
                let trade = trade.map(str::trim).filter(|s| !s.is_empty());
                if reason.is_empty()
                    || reason.chars().count() > 255
                    || reason.chars().any(char::is_control)
                    || trade.is_some_and(|v| {
                        !identifier(v, 128) || v.to_ascii_uppercase().starts_with("MANUAL-")
                    })
                {
                    return Err(bad());
                }
                (
                    "SUPPLEMENT",
                    Some(actor.user_id),
                    Some(reason),
                    trade.unwrap_or(&manual),
                    None,
                )
            }
        };

        let duplicate = match order.status {
            0 => {
                if order.gateway_trade_no.is_some()
                    || !matches!(order.package_type.as_str(), "NORMAL" | "PAYMENT_TEST")
                {
                    return Err(conflict());
                }
                let result=sqlx::query("UPDATE dnsr1_payment_order SET status=1,gateway_trade_no=?,paid_time=UTC_TIMESTAMP(6)
                    WHERE id=? AND status=0 AND gateway_trade_no IS NULL")
                    .bind(trade).bind(order.id).execute(&mut *tx).await.map_err(db)?;
                if result.rows_affected() != 1 {
                    return Err(conflict());
                }
                *outcome = "POSTING_FAILED";
                let ledger = crate::billing::credit_payment(
                    &mut tx,
                    order.user_id,
                    order.tenant_id,
                    order.points,
                    no,
                    order.package_type == "PAYMENT_TEST",
                )
                .await?;
                sqlx::query(
                    "INSERT INTO rustdns_payment_outbox
                    (tenant_id,user_id,order_no,ledger_id,event_type,create_time)
                    VALUES (?,?,?,?,'RECHARGE_PAID',UTC_TIMESTAMP(6))",
                )
                .bind(order.tenant_id)
                .bind(order.user_id)
                .bind(no)
                .bind(ledger)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                false
            }
            1 => {
                // A manual posting may precede the gateway. Bind a subsequently
                // authenticated trade exactly once without posting a second time.
                if operator.is_none() && order.gateway_trade_no.as_deref() != Some(trade) {
                    if order.gateway_trade_no.as_deref() != Some(manual.as_str()) {
                        return Err(conflict());
                    }
                    let affected = sqlx::query(
                        "UPDATE dnsr1_payment_order SET gateway_trade_no=?
                        WHERE id=? AND status=1 AND gateway_trade_no=?",
                    )
                    .bind(trade)
                    .bind(order.id)
                    .bind(&manual)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
                    if affected.rows_affected() != 1 {
                        return Err(conflict());
                    }
                }
                true
            }
            _ => return Err(conflict()),
        };
        if operator.is_none() {
            sqlx::query("UPDATE dnsr1_payment_order SET notify_count=notify_count+1,last_notify_time=UTC_TIMESTAMP(6) WHERE id=?")
                .bind(order.id).execute(&mut *tx).await.map_err(db)?;
        }
        sqlx::query("INSERT INTO dnsr1_payment_notify_log (tenant_id,order_no,source,outcome,operator_id,reason,
            signature_verified,request_sha256,create_time) VALUES (?,?,?,?,?,?,?,?,UTC_TIMESTAMP(6))")
            .bind(order.tenant_id).bind(no).bind(source).bind(if duplicate {"ALREADY_PAID"} else {"POSTED"})
            .bind(operator).bind(reason.map(crate::audit_text))
            .bind(digest.as_ref().map(|_| true)).bind(digest).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(duplicate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_decimal_and_fee() {
        for raw in [
            "1.001",
            "1.00000000000000000000000000000001",
            "1e2",
            "+1",
            "1.",
            ".50",
            "1.2.3",
            "1_000",
            " 1",
        ] {
            assert!(exact(raw, 2).is_err(), "{raw}");
        }
        assert_eq!(
            upstream(exact("100.00", 2).unwrap(), exact("2.50", 4).unwrap()).unwrap(),
            Decimal::new(9756, 2)
        );
        assert!(upstream(Decimal::ONE, Decimal::from(100)).is_err());
    }
}
