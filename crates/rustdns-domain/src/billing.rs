//! Monetary rules shared by checkout, registration, rewards and DNS debits.
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rustdns_core::{AppError, AppResult};
use serde::{Deserialize, Deserializer, de::Error};
use serde_json::value::RawValue;
use url::Url;

fn invalid() -> AppError {
    AppError::BadRequest("积分数值或精度无效".into())
}

pub fn check_points(value: Decimal) -> AppResult<Decimal> {
    if value.normalize().scale() > 4 || value.abs() >= Decimal::from(100_000_000_000_000_i64) {
        return Err(invalid());
    }
    Ok(value)
}

pub fn parse_points(raw: &str) -> AppResult<Decimal> {
    let raw = raw.trim();
    if raw.is_empty()
        || !raw.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        || raw
            .split_once('.')
            .is_some_and(|(a, b)| a.is_empty() || b.is_empty() || b.len() > 4)
    {
        return Err(invalid());
    }
    check_points(Decimal::from_str_exact(raw).map_err(|_| invalid())?)
}

// Read the original decimal token without ever passing through f64.
fn exact<'de, D: Deserializer<'de>>(d: D) -> Result<Decimal, D::Error> {
    let raw = Box::<RawValue>::deserialize(d)?;
    let v = raw.get();
    parse_points(
        v.strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(v),
    )
    .map_err(D::Error::custom)
}

pub fn balance_after(before: Decimal, delta: Decimal) -> AppResult<Decimal> {
    check_points(delta)?;
    let after = check_points(before.checked_add(delta).ok_or_else(invalid)?)?;
    if after.is_sign_negative() && !after.is_zero() {
        return Err(AppError::BadRequest("积分余额不足".into()));
    }
    Ok(after)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Adjust {
    pub user_id: i64,
    #[serde(deserialize_with = "exact")]
    pub points: Decimal,
    pub direction: i32,
    pub reason: Option<String>,
    pub idempotency_key: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Generate {
    #[serde(deserialize_with = "exact")]
    pub points: Decimal,
    pub count: Option<u32>,
    pub max_uses: Option<u32>,
    pub description: Option<String>,
    #[serde(default, with = "rustdns_core::serde_dt::option")]
    pub expires_time: Option<DateTime<Utc>>,
    pub owner_user_id: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: Option<i64>,
    pub task_code: String,
    pub task_name: String,
    pub description: Option<String>,
    pub provider: Option<String>,
    pub verify_mode: Option<String>,
    #[serde(deserialize_with = "exact")]
    pub reward_points: Decimal,
    pub action_url: Option<String>,
    pub requirements: Option<String>,
    pub content_html: Option<String>,
    pub sort_order: Option<i32>,
    pub status: Option<String>,
}

impl Task {
    pub fn validate(&mut self) -> AppResult<()> {
        self.task_code = self.task_code.trim().to_ascii_uppercase();
        self.task_name = self.task_name.trim().to_owned();
        if !(3..=32).contains(&self.task_code.len())
            || !self
                .task_code
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            || !(1..=128).contains(&self.task_name.chars().count())
            || [self.provider.as_deref(), self.verify_mode.as_deref()]
                .into_iter()
                .flatten()
                .any(|v| v != "MANUAL")
            || self
                .status
                .as_deref()
                .is_some_and(|s| !matches!(s, "0" | "1"))
            || self
                .description
                .as_ref()
                .is_some_and(|v| v.chars().count() > 500)
            || self
                .requirements
                .as_ref()
                .is_some_and(|v| v.chars().count() > 1000)
            || self
                .content_html
                .as_ref()
                .is_some_and(|v| v.chars().count() > 20000 || !safe_markup(v))
            || self.action_url.as_ref().is_some_and(|v| {
                !v.is_empty()
                    && (v.chars().count() > 500
                        || !Url::parse(v).is_ok_and(|u| {
                            matches!(u.scheme(), "http" | "https")
                                && u.has_host()
                                && u.username().is_empty()
                                && u.password().is_none()
                        }))
            })
        {
            return Err(AppError::BadRequest(
                "仅支持人工任务，请检查任务字段、链接及 HTML 格式".into(),
            ));
        }
        Ok(())
    }
}

// Vue renders this field as HTML. Only fixed formatting tags without attributes.
fn safe_markup(html: &str) -> bool {
    html.split('<').skip(1).all(|s| {
        s.split_once('>').is_some_and(|(tag, _)| {
            matches!(
                tag,
                "br" | "br/"
                    | "br /"
                    | "p"
                    | "/p"
                    | "b"
                    | "/b"
                    | "strong"
                    | "/strong"
                    | "i"
                    | "/i"
                    | "em"
                    | "/em"
                    | "ul"
                    | "/ul"
                    | "ol"
                    | "/ol"
                    | "li"
                    | "/li"
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_decimal_boundary() {
        let v: Generate = serde_json::from_str(r#"{"points":99999999999999.9999}"#).unwrap();
        assert_eq!(v.points.to_string(), "99999999999999.9999");
        assert!(balance_after(v.points, Decimal::new(1, 4)).is_err());
        assert!(balance_after(Decimal::ZERO, -Decimal::new(1, 4)).is_err());
        assert_eq!(
            balance_after(Decimal::ONE, -Decimal::ONE).unwrap(),
            Decimal::ZERO
        );
        for v in ["-1", "1.00001", "1e5", "1_000", "NaN", "100000000000000"] {
            assert!(parse_points(v).is_err());
        }
    }
    #[test]
    fn manual_markup_does_not_accept_script_or_event_attributes() {
        assert!(safe_markup("<p>联系管理员<br/>提交凭证</p>"));
        for html in [
            "<img src=x onerror=alert()>",
            "<p onclick=x>",
            "<svg/onload=x>",
            "<<p>",
        ] {
            assert!(!safe_markup(html));
        }
    }
}
