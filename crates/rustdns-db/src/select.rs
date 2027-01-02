//! Only static SQL fragments may enter a query. Values are bound separately.
use chrono::{NaiveDate, NaiveTime};
use rustdns_core::{
    AppError, auth::TenantScope, error::AppResult, response::PageQuery, serde_dt::BEIJING,
};
use sqlx::{MySql, MySqlPool, mysql::MySqlArguments, query::Query};
use crate::{db, rows::DecodeRow};

enum Value {
    Number(i64),
    Text(String),
}

pub(crate) struct Select {
    columns: &'static str,
    from: String,
    values: Vec<Value>,
}

impl Select {
    // All base clauses end with a WHERE predicate.
    pub fn new(columns: &'static str, from: &'static str) -> Self {
        Self { columns, from: from.into(), values: Vec::new() }
    }

    pub fn and(&mut self, predicate: &'static str) {
        self.from.push_str(" AND ");
        self.from.push_str(predicate);
    }

    pub fn bind_text(&mut self, value: &str) {
        self.values.push(Value::Text(value.into()));
    }

    pub fn bind_number(&mut self, value: i64) {
        self.values.push(Value::Number(value));
    }

    pub fn number(&mut self, predicate: &'static str, value: i64) {
        self.and(predicate);
        self.values.push(Value::Number(value));
    }

    pub fn text(&mut self, predicate: &'static str, value: Option<&str>) {
        if let Some(value) = value.filter(|v| !v.is_empty()) {
            self.and(predicate);
            self.values.push(Value::Text(value.into()));
        }
    }

    /// Beijing calendar days, both included, bound as a half-open UTC range.
    /// Some pickers add a time of day, which does not narrow the range.
    pub fn days(
        &mut self,
        from: &'static str,
        before: &'static str,
        begin: Option<&str>,
        end: Option<&str>,
    ) -> AppResult<()> {
        for (predicate, raw, extra) in [(from, begin, 0), (before, end, 1)] {
            let Some(raw) = raw.filter(|v| !v.is_empty()) else { continue };
            let start = raw
                .get(..10)
                .and_then(|day| NaiveDate::parse_from_str(day, "%Y-%m-%d").ok())
                .and_then(|day| day.checked_add_days(chrono::Days::new(extra)))
                .ok_or_else(|| AppError::BadRequest("日期格式不正确".into()))?
                .and_time(NaiveTime::MIN);
            self.and(predicate);
            self.bind_text(&(start - BEIJING).to_string());
        }
        Ok(())
    }

    pub fn tenant(&mut self, scope: TenantScope, predicate: &'static str) {
        match scope {
            TenantScope::PlatformAdmin => {}
            TenantScope::Tenant(id) => self.number(predicate, id),
            TenantScope::SelfOnly { .. } => self.and("1=0"),
        }
    }

    pub fn scope(&mut self, scope: TenantScope, tenant: &'static str, owner: &'static str) {
        match scope {
            TenantScope::PlatformAdmin => {}
            TenantScope::Tenant(id) => self.number(tenant, id),
            TenantScope::SelfOnly { tenant_id, user_id } => {
                self.number(tenant, tenant_id);
                self.number(owner, user_id);
            }
        }
    }

    pub fn in_numbers(
        &mut self,
        column: &'static str,
        values: &[i64],
        or_owner: Option<(&'static str, i64)>,
    ) {
        if values.is_empty() {
            if let Some((owner_col, owner_id)) = or_owner {
                self.from.push_str(" AND ");
                self.from.push_str(owner_col);
                self.from.push_str("=?");
                self.values.push(Value::Number(owner_id));
            } else {
                self.and("1=0");
            }
            return;
        }
        self.from.push_str(" AND (");
        self.from.push_str(column);
        self.from.push_str(" IN (");
        for (idx, &v) in values.iter().enumerate() {
            if idx > 0 {
                self.from.push(',');
            }
            self.from.push('?');
            self.values.push(Value::Number(v));
        }
        self.from.push(')');
        if let Some((owner_col, owner_id)) = or_owner {
            self.from.push_str(" OR ");
            self.from.push_str(owner_col);
            self.from.push_str("=?");
            self.values.push(Value::Number(owner_id));
        }
        self.from.push(')');
    }

    fn bind<'a>(&self, sql: &'a str) -> Query<'a, MySql, MySqlArguments> {
        let mut query = sqlx::query(sql);
        for value in &self.values {
            query = match value {
                Value::Number(v) => query.bind(*v),
                Value::Text(v) => query.bind(v.clone()),
            };
        }
        query
    }

    pub async fn one<T: DecodeRow>(&self, pool: &MySqlPool) -> AppResult<Option<T>> {
        let sql = format!("SELECT {} {}", self.columns, self.from);
        self.bind(&sql).fetch_optional(pool).await.map_err(db)?
            .as_ref().map(T::decode).transpose().map_err(db)
    }

    pub async fn all<T: DecodeRow>(&self, pool: &MySqlPool, order: &'static str) -> AppResult<Vec<T>> {
        let sql = format!("SELECT {} {} ORDER BY {order}", self.columns, self.from);
        self.bind(&sql).fetch_all(pool).await.map_err(db)?
            .iter().map(T::decode).collect::<Result<_, _>>().map_err(db)
    }

    pub async fn page<T: DecodeRow>(&self, pool: &MySqlPool, page: &PageQuery,
        default: &'static str, sorts: &[(&str, &'static str)]) -> AppResult<(Vec<T>, u64)> {
        let order = match sorts.iter().find(|(key, _)| Some(*key) == page.order_by_column.as_deref()) {
            Some((_, column)) => format!("{} {}, {}", column, if page.is_desc() { "DESC" } else { "ASC" }, default),
            None => default.to_owned(),
        };
        self.fetch_page(pool, page, order).await
    }

    // Only columns selected from a static allowlist may be used for multi-column sorting.
    pub async fn ordered_page<T: DecodeRow>(&self, pool: &MySqlPool, page: &PageQuery,
        columns: &[(&'static str, bool)], default: &'static str) -> AppResult<(Vec<T>, u64)> {
        let mut order = String::new();
        for &(name, desc) in columns {
            order.push_str(name);
            order.push_str(if desc { " DESC, " } else { " ASC, " });
        }
        order.push_str(default);
        self.fetch_page(pool, page, order).await
    }

    async fn fetch_page<T: DecodeRow>(&self, pool: &MySqlPool, page: &PageQuery, order: String) -> AppResult<(Vec<T>, u64)> {
        use sqlx::Row;
        let count = format!("SELECT CAST(COUNT(*) AS UNSIGNED) AS `total` {}", self.from);
        let mut tx = pool.begin().await.map_err(db)?;
        let total = self.bind(&count).fetch_one(&mut *tx).await.map_err(db)?
            .try_get("total").map_err(db)?;
        let sql = format!("SELECT {} {} ORDER BY {order} LIMIT ? OFFSET ?", self.columns, self.from);
        let size = page.clamped_page_size();
        let offset = (page.clamped_page_num() - 1).saturating_mul(size);
        let rows = self.bind(&sql).bind(size).bind(offset).fetch_all(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        let data = rows.iter().map(T::decode).collect::<Result<_, _>>().map_err(db)?;
        Ok((data, total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_beijing_calendar_days() {
        let mut s = Select::new("*", "FROM t WHERE 1=1");
        s.days("a>=?", "a<?", Some("2027-01-01"), Some("2027-01-01 23:59:59")).unwrap();
        s.days("a>=?", "a<?", Some(""), None).unwrap();
        assert_eq!(s.from, "FROM t WHERE 1=1 AND a>=? AND a<?");
        let bound: Vec<&str> = s.values.iter()
            .map(|v| match v { Value::Text(t) => t.as_str(), Value::Number(_) => unreachable!() })
            .collect();
        assert_eq!(bound, ["2026-12-31 16:00:00", "2027-01-01 16:00:00"]);
        for raw in ["2027-1-1", "2027-02-30", "今天到明天"] {
            assert!(s.days("a>=?", "a<?", Some(raw), None).is_err(), "{raw}");
        }
    }
}
