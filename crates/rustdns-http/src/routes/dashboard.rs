use super::*;
use chrono::{Duration, NaiveDate, Utc};
pub fn router() -> Router<AppState> {
    Router::new().route("/dnsr1/dashboard/admin/overview", get(overview))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Range {
    start_date: Option<String>,
    end_date: Option<String>,
    days: Option<i64>,
    site_code: Option<String>,
}
impl Range {
    fn dates(&self, today: NaiveDate) -> AppResult<(NaiveDate, NaiveDate)> {
        let date = |s: &Option<String>| {
            s.as_deref()
                .filter(|v| !v.is_empty())
                .map(|v| v.parse::<NaiveDate>().map_err(|_| bad()))
                .transpose()
        };
        let end = date(&self.end_date)?.unwrap_or(today);
        let days = self.days.unwrap_or(1);
        if !(1..=366).contains(&days)
            || end > today
            || end < NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()
        {
            return Err(bad());
        }
        let start = date(&self.start_date)?.unwrap_or(end - Duration::days(days - 1));
        if !(0..366).contains(&(end - start).num_days()) {
            return Err(bad());
        }
        Ok((start, end))
    }
}
async fn overview(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Range>) -> Api {
    require_perm(&a, "dnsr1:dashboard:admin:view")?;
    let today = (Utc::now() + Duration::hours(8)).date_naive();
    let (from, to) = q.dates(today)?;
    let site = q.site_code.as_deref().unwrap_or("").trim();
    if site.len() > 253 {
        return Err(bad().into());
    }
    data(
        s.billing
            .as_ref()
            .ok_or_else(missing)?
            .overview(&a, from, to, today, site)
            .await?,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_dates() {
        let now = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let mut r = Range {
            start_date: None,
            end_date: None,
            days: Some(7),
            site_code: None,
        };
        assert_eq!(r.dates(now).unwrap().0.to_string(), "2025-12-26");
        r.start_date = Some("2027-01-01".into());
        assert!(r.dates(now).is_err());
        r.start_date = Some("2024-01-01".into());
        assert!(r.dates(now).is_err());
    }
}
