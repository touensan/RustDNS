use super::*;
use axum::{
    body::to_bytes,
    extract::Request,
    http::{Method, StatusCode, header},
    response::{IntoResponse, Response},
};
use percent_encoding::percent_decode_str;
use rust_decimal::Decimal;
use rustdns_adapters::payment::{Fields, Submission, submit};
use rustdns_db::{
    MySqlRepo,
    payment::{BillingService, Filters, PackageEdit, PaymentEvent, Purchase, exact},
};
use serde_json::value::RawValue;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/payment/packages", get(active))
        .route("/dnsr1/payment/orders", post(create))
        .route("/dnsr1/payment/orders/{orderNo}", get(own))
        .route("/dnsr1/payment/notify/epay", get(notify).post(notify))
        .route("/dnsr1/payment/return/epay", get(browser).post(browser))
        .route("/dnsr1/payment/admin/packages/list", get(packages))
        .route("/dnsr1/payment/admin/packages", post(add).put(edit))
        .route("/dnsr1/payment/admin/packages/{id}", delete(remove))
        .route("/dnsr1/payment/admin/orders/list", get(orders))
        .route(
            "/dnsr1/payment/admin/orders/{orderNo}/supplement",
            post(supplement),
        )
}

fn repo(s: &AppState) -> AppResult<&MySqlRepo> {
    s.billing
        .as_deref()
        .ok_or_else(|| AppError::ServiceUnavailable("支付服务不可用".into()))
}

async fn active(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(repo(&s)?.active_packages(&a).await?)
}

async fn own(State(s): Shared, RequireAuth(a): RequireAuth, Param(no): Param<String>) -> Api {
    data(found(repo(&s)?.own_payment_order(&a, &no).await?)?)
}

async fn orders(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Page(page): Page,
    Q(f): Q<Filters>,
) -> Api {
    require_perm(&a, "dnsr1:payment:order:list")?;
    table(repo(&s)?.payment_orders(&a, f, &page).await?)
}

async fn packages(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Page(page): Page,
    Q(f): Q<Filters>,
) -> Api {
    require_perm(&a, "dnsr1:payment:package:list")?;
    table(repo(&s)?.payment_packages(&a, f, &page).await?)
}

async fn remove(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a, "dnsr1:payment:package:remove")?;
    repo(&s)?.remove_package(&a, id).await?;
    data(1)
}

fn decimal(raw: &RawValue, scale: usize) -> AppResult<Decimal> {
    let v = raw.get();
    exact(
        v.strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(v),
        scale,
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackageBody {
    id: Option<i64>,
    tenant_id: Option<i64>,
    package_name: String,
    amount: Box<RawValue>,
    points: Box<RawValue>,
    package_type: Option<String>,
    visible_to_user: Option<i32>,
    sort_order: Option<i32>,
    status: Option<String>,
}

impl PackageBody {
    fn parse(self) -> AppResult<PackageEdit> {
        Ok(PackageEdit {
            id: self.id,
            tenant_id: self.tenant_id,
            package_name: self.package_name,
            amount: decimal(&self.amount, 2)?,
            points: decimal(&self.points, 4)?,
            package_type: self.package_type.unwrap_or_else(|| "NORMAL".into()),
            visible_to_user: self.visible_to_user.unwrap_or(1),
            sort_order: self.sort_order.unwrap_or(0),
            status: self.status.unwrap_or_else(|| "0".into()),
        })
    }
}

async fn add(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(p): JsonBody<PackageBody>,
) -> Api {
    require_perm(&a, "dnsr1:payment:package:add")?;
    if p.id.is_some() {
        return Err(bad().into());
    }
    repo(&s)?.save_package(&a, p.parse()?).await?;
    data(1)
}

async fn edit(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(p): JsonBody<PackageBody>,
) -> Api {
    require_perm(&a, "dnsr1:payment:package:edit")?;
    if p.id.is_none() {
        return Err(bad().into());
    }
    repo(&s)?.save_package(&a, p.parse()?).await?;
    data(1)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Create {
    package_id: Option<i64>,
    points: Option<Box<RawValue>>,
    payment_type: Option<String>,
    device: Option<String>,
}

async fn create(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Peer(ip, _): Peer,
    JsonBody(p): JsonBody<Create>,
) -> Api {
    let device = p.device.as_deref().unwrap_or("pc");
    if !matches!(device, "pc" | "mobile" | "qq" | "wechat" | "alipay") {
        return Err(bad().into());
    }
    let request = Purchase {
        package_id: p.package_id,
        points: p.points.as_deref().map(|raw| decimal(raw, 2)).transpose()?,
        method: p.payment_type.unwrap_or_else(|| "alipay".into()),
        ip,
    };
    data(
        repo(&s)?
            .create_payment_order(&a, request, |config, q| {
                submit(
                    config,
                    Submission {
                        order_no: q.order_no,
                        subject: q.subject,
                        method: q.payment_type,
                        money: format!("{:.2}", q.gateway_amount),
                        device,
                        user_id: a.user_id,
                        ip: q.ip,
                    },
                )
            })
            .await?,
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Supplement {
    gateway_trade_no: Option<String>,
    reason: Option<String>,
}

async fn supplement(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Param(no): Param<String>,
    JsonBody(p): JsonBody<Supplement>,
) -> Api {
    require_perm(&a, "dnsr1:payment:order:supplement")?;
    let event = PaymentEvent::Supplement {
        actor: &a,
        reason: p.reason.as_deref().unwrap_or(""),
        trade: p.gateway_trade_no.as_deref(),
    };
    let (success, already, message) = match BillingService(repo(&s)?)
        .settle_payment_order(&no, event)
        .await
    {
        Ok(true) => (true, true, "订单已支付".to_owned()),
        Ok(false) => (true, false, "补单成功".to_owned()),
        Err(e @ (AppError::BadRequest(_) | AppError::Conflict(_) | AppError::NotFound(_))) => {
            (false, false, e.client_message())
        }
        Err(e) => return Err(e.into()),
    };
    data(json!({"success":success,"alreadyProcessed":already,"message":message,"orderNo":no}))
}

// Parse query and form as a single signed map. Reject duplicates (even across
// transports), malformed percent escapes and lossy UTF-8 conversion.
fn decode(raw: &str) -> AppResult<String> {
    let bytes = raw.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'%'
            && !(bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
                && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit))
        {
            return Err(bad());
        }
    }
    percent_decode_str(&raw.replace('+', " "))
        .decode_utf8()
        .map(|s| s.into_owned())
        .map_err(|_| bad())
}

fn append(fields: &mut Fields, raw: &str) -> AppResult<()> {
    for pair in raw.split('&').filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=').ok_or_else(bad)?;
        let key = decode(key)?;
        if key.is_empty()
            || key.len() > 64
            || fields.len() >= 64
            || fields.insert(key, decode(value)?).is_some()
        {
            return Err(bad());
        }
    }
    Ok(())
}

async fn callback(
    s: &AppState,
    req: Request,
    browser: bool,
    fields: &mut Fields,
) -> AppResult<bool> {
    let (parts, body) = req.into_parts();
    if parts.method != Method::GET && parts.method != Method::POST {
        return Err(bad());
    }
    let query = parts.uri.query().unwrap_or("");
    if query.len() > 16384 {
        return Err(bad());
    }
    append(fields, query)?;
    let bytes = to_bytes(body, 16384).await.map_err(|_| bad())?;
    if !bytes.is_empty() {
        let mime = parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(';').next())
            .unwrap_or("")
            .trim();
        if parts.method != Method::POST
            || !mime.eq_ignore_ascii_case("application/x-www-form-urlencoded")
        {
            return Err(bad());
        }
        append(fields, std::str::from_utf8(&bytes).map_err(|_| bad())?)?;
    }
    let no = fields.get("out_trade_no").ok_or_else(bad)?;
    BillingService(repo(s)?)
        .settle_payment_order(
            no,
            PaymentEvent::Callback {
                params: fields,
                browser,
            },
        )
        .await
}

async fn notify(State(s): Shared, req: Request) -> &'static str {
    if callback(&s, req, false, &mut Fields::new()).await.is_ok() {
        "success"
    } else {
        "fail"
    }
}

async fn browser(State(s): Shared, req: Request) -> Response {
    let mut fields = Fields::new();
    let result = callback(&s, req, true, &mut fields).await;
    let (status, message) = match result {
        Ok(true) => ("success", "订单已支付"),
        Ok(false) => ("success", "支付成功"),
        Err(_) => ("fail", "支付结果未确认，请查询订单"),
    };
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    for name in ["out_trade_no", "trade_status", "type"] {
        let value = fields.get(name).filter(|s| {
            s.len() <= 64
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        });
        query.append_pair(name, value.map_or("", String::as_str));
    }
    query
        .append_pair("status", status)
        .append_pair("message", message);
    let location = format!("/payment/return?{}", query.finish());
    (
        StatusCode::FOUND,
        [
            (header::LOCATION, location),
            (header::CACHE_CONTROL, "no-store".to_owned()),
            (header::REFERRER_POLICY, "no-referrer".to_owned()),
        ],
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ambiguous_callbacks_are_rejected() {
        let mut f = Fields::new();
        append(&mut f, "pid=1&sign=a%2Bb%3D%3D").unwrap();
        assert_eq!(f["sign"], "a+b==");
        for bad in ["%70id=2", "x=%ff", "x=%2", "x=%gg", "x=1&x=2"] {
            assert!(append(&mut f.clone(), bad).is_err());
        }
    }
}
