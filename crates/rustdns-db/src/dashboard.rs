//! All charts in one response use the same InnoDB snapshot. Date filters are
//! Beijing calendar days, converted to half-open UTC ranges before binding.
use crate::{MySqlRepo, db};
use chrono::{Duration, NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use rustdns_core::{AppError, AppResult, AuthContext, TenantScope};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn midnight(day: NaiveDate) -> NaiveDateTime {
    day.and_hms_opt(0, 0, 0).unwrap() - Duration::hours(8)
}

impl MySqlRepo {
    pub async fn overview(
        &self,
        a: &AuthContext,
        from: NaiveDate,
        to: NaiveDate,
        today: NaiveDate,
        site: &str,
    ) -> AppResult<Value> {
        if !a.has_permission("dnsr1:dashboard:admin:view") || a.impersonator_user_id.is_some() {
            return Err(AppError::Forbidden("无权查看运营数据".into()));
        }
        let admin = a.admin_scope() == TenantScope::PlatformAdmin;
        let tenant = (!admin).then_some(a.tenant_id);
        let mut tx = self.pool.begin().await.map_err(db)?;
        let (users, records, orders) = if a.tenant_id == 0 {
            (
                true,
                true,
                admin || a.has_permission("dnsr1:payment:order:list"),
            )
        } else {
            sqlx::query_as::<_,(bool,bool,bool)>("SELECT can_view_own_users,can_view_records,can_view_orders FROM dnsr1_tenant WHERE id=? AND status='0' AND del_flag='0' AND (expire_time IS NULL OR expire_time>UTC_TIMESTAMP())")
                .bind(a.tenant_id).fetch_one(&mut *tx).await.map_err(db)?
        };
        let start = midnight(from);
        let end = midnight(to + Duration::days(1));
        let days = (to - from).num_days() + 1;
        let dates: Vec<_> = (0..days).map(|d| from + Duration::days(d)).collect();
        let labels: Vec<_> = dates
            .iter()
            .map(|d| d.format("%m-%d").to_string())
            .collect();
        let mut registered = BTreeMap::new();
        let mut created = BTreeMap::new();
        let mut total_users = 0i64;
        let mut counts = (0i64, 0i64, 0i64);
        if users {
            let base = "FROM sys_user u JOIN dnsr1_user_profile p ON u.user_id=p.user_id WHERE u.del_flag='0' AND (? IS NULL OR p.tenant_id=?)";
            total_users = sqlx::query_scalar(&format!("SELECT COUNT(*) {base}"))
                .bind(tenant)
                .bind(tenant)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
            registered=sqlx::query_as::<_,(NaiveDate,i64)>(&format!("SELECT DATE(u.create_time + INTERVAL 8 HOUR),COUNT(*) {base} AND u.create_time>=? AND u.create_time<? GROUP BY 1"))
                .bind(tenant).bind(tenant).bind(start).bind(end).fetch_all(&mut *tx).await.map_err(db)?.into_iter().collect();
        }
        let mut recent_records = vec![];
        if records {
            let base = "FROM dnsr1_dns_record WHERE del_flag='0' AND (? IS NULL OR tenant_id=?)";
            counts = sqlx::query_as(&format!(
                "SELECT COUNT(*),COUNT(IF(status=0,1,NULL)),COUNT(IF(status=1,1,NULL)) {base}"
            ))
            .bind(tenant)
            .bind(tenant)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
            created=sqlx::query_as::<_,(NaiveDate,i64)>(&format!("SELECT DATE(create_time + INTERVAL 8 HOUR),COUNT(*) {base} AND create_time>=? AND create_time<? GROUP BY 1"))
                .bind(tenant).bind(tenant).bind(start).bind(end).fetch_all(&mut *tx).await.map_err(db)?.into_iter().collect();
            if admin || a.has_permission("dnsr1:domain:record:list") {
                for (id, fqdn, kind, status) in sqlx::query_as::<_, (i64, String, String, i32)>(
                    &format!("SELECT id,fqdn,record_type,status {base} ORDER BY id DESC LIMIT 10"),
                )
                .bind(tenant)
                .bind(tenant)
                .fetch_all(&mut *tx)
                .await
                .map_err(db)?
                {
                    recent_records
                        .push(json!({"id":id,"fqdn":fqdn,"recordType":kind,"status":status}));
                }
            }
        }
        let (mut amount, mut paid, mut paying) = (Decimal::ZERO, 0i64, 0i64);
        let mut revenue = BTreeMap::new();
        let mut channels = vec![];
        let mut packages = vec![];
        let mut recent_orders = vec![];
        let mut snapshots = json!({});
        if orders {
            let base = "FROM dnsr1_payment_order WHERE status=1 AND package_type='NORMAL' AND (? IS NULL OR tenant_id=?)";
            let range = format!("{base} AND paid_time>=? AND paid_time<?");
            (amount, paid, paying) = sqlx::query_as(&format!(
                "SELECT COALESCE(SUM(amount),0),COUNT(*),COUNT(DISTINCT user_id) {range}"
            ))
            .bind(tenant)
            .bind(tenant)
            .bind(start)
            .bind(end)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
            for (day,sum,n,customers) in sqlx::query_as::<_,(NaiveDate,Decimal,i64,i64)>(&format!("SELECT DATE(paid_time + INTERVAL 8 HOUR),SUM(amount),COUNT(*),COUNT(DISTINCT user_id) {range} GROUP BY 1"))
                .bind(tenant).bind(tenant).bind(start).bind(end).fetch_all(&mut *tx).await.map_err(db)?{
                revenue.insert(day,(sum,n,customers));
            }
            for (key, lo, hi) in [
                ("today", today, today + Duration::days(1)),
                ("yesterday", today - Duration::days(1), today),
                ("week", today - Duration::days(6), today + Duration::days(1)),
                (
                    "total",
                    NaiveDate::from_ymd_opt(1970, 1, 1).unwrap(),
                    today + Duration::days(1),
                ),
            ] {
                let (sum, n): (Decimal, i64) =
                    sqlx::query_as(&format!("SELECT COALESCE(SUM(amount),0),COUNT(*) {range}"))
                        .bind(tenant)
                        .bind(tenant)
                        .bind(midnight(lo))
                        .bind(midnight(hi))
                        .fetch_one(&mut *tx)
                        .await
                        .map_err(db)?;
                snapshots[format!("{key}Amount")] = json!(sum);
                snapshots[format!("{key}Orders")] = json!(n);
            }
            for (column, rows) in [("payment_type", &mut channels), ("subject", &mut packages)] {
                for (name,amt,n,u) in sqlx::query_as::<_,(String,Decimal,i64,i64)>(&format!("SELECT {column},SUM(amount),COUNT(*),COUNT(DISTINCT user_id) {range} GROUP BY 1 ORDER BY 2 DESC LIMIT 10"))
                    .bind(tenant).bind(tenant).bind(start).bind(end).fetch_all(&mut *tx).await.map_err(db)?{
                    rows.push(json!({"paymentType":name,"packageName":name,"amount":amt,"orders":n,"users":u}));
                }
            }
            if a.has_permission("dnsr1:payment:order:list") {
                for (id, kind, sum, uid) in
                    sqlx::query_as::<_, (i64, String, Decimal, i64)>(&format!(
                        "SELECT id,payment_type,amount,user_id {range} ORDER BY id DESC LIMIT 10"
                    ))
                    .bind(tenant)
                    .bind(tenant)
                    .bind(start)
                    .bind(end)
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(db)?
                {
                    recent_orders.push(
                        json!({"id":id,"paymentType":kind,"amount":sum,"userId":uid,"status":1}),
                    );
                }
            }
        }
        let visits = "FROM dnsr1_portal_visit WHERE (? IS NULL OR tenant_id=?) AND create_time>=? AND create_time<? AND (?='' OR site_code=?)";
        macro_rules! visit {
            ($sql:expr,$ty:ty) => {
                sqlx::query_as::<_, $ty>($sql)
                    .bind(tenant)
                    .bind(tenant)
                    .bind(start)
                    .bind(end)
                    .bind(site)
                    .bind(site)
            };
        }
        let (pv,uv,sessions,active)=visit!(&format!("SELECT COUNT(*),COUNT(DISTINCT visitor_id),COUNT(DISTINCT session_id),COUNT(DISTINCT IF(duration>0,visitor_id,NULL)) {visits}"),(i64,i64,i64,i64)).fetch_one(&mut *tx).await.map_err(db)?;
        let mut traffic = BTreeMap::new();
        for (day,n,people,s) in visit!(&format!("SELECT DATE(create_time + INTERVAL 8 HOUR),COUNT(*),COUNT(DISTINCT visitor_id),COUNT(DISTINCT session_id) {visits} GROUP BY 1"),(NaiveDate,i64,i64,i64)).fetch_all(&mut *tx).await.map_err(db)?{
            traffic.insert(day,(n,people,s));
        }
        let mut rankings = json!({});
        for (key, column) in [
            ("trafficSites", "site_code"),
            ("pages", "path"),
            ("sources", "referrer"),
            ("devices", "screen"),
        ] {
            let mut rows = vec![];
            for (label,n,u) in visit!(&format!("SELECT {column},COUNT(*),COUNT(DISTINCT visitor_id) {visits} GROUP BY 1 ORDER BY 2 DESC LIMIT 20"),(String,i64,i64)).fetch_all(&mut *tx).await.map_err(db)?{
                rows.push(json!({"siteCode":label,"visitPath":label,"source":label,"device":label,"pageViews":n,"visitors":u}));
            }
            rankings[key] = json!(rows);
        }
        let recent = visit!(
            &format!("SELECT path,title {visits} ORDER BY id DESC LIMIT 10"),
            (String, String)
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)?;
        let v: Vec<_> = dates
            .iter()
            .map(|d| traffic.get(d).copied().unwrap_or_default())
            .collect();
        let f: Vec<_> = dates
            .iter()
            .map(|d| revenue.get(d).copied().unwrap_or_default())
            .collect();
        let series = |series: &BTreeMap<NaiveDate, i64>| {
            dates
                .iter()
                .map(|d| series.get(d).copied().unwrap_or_default())
                .collect::<Vec<_>>()
        };
        let range = json!({"paidOrders":paid,"payingUsers":paying,"rechargeAmount":amount,"registeredUsers":registered.values().sum::<i64>(),"dnsRecords":created.values().sum::<i64>()});
        let amounts: Vec<_> = f.iter().map(|e| e.0).collect();
        let mut response = json!({"rangeStart":from,"rangeEnd":to,"rangeDays":days,"sensitiveMasked":!admin,"range":range,
            "total":{"registeredUsers":total_users,"dnsRecords":counts.0,"activeDnsRecords":counts.1,"pausedDnsRecords":counts.2},
            "traffic":{"visitors":uv,"pageViews":pv,"sessions":sessions,"activeVisitors":active},
            "trafficTrend":{"labels":labels,"pageViews":v.iter().map(|e|e.0).collect::<Vec<_>>(),"visitors":v.iter().map(|e|e.1).collect::<Vec<_>>(),"sessions":v.iter().map(|e|e.2).collect::<Vec<_>>()},
            "businessTrend":{"labels":labels,"registrations":series(&registered),"rechargeAmount":amounts,"dnsRecords":series(&created)},
            "finance":{"range":range,"snapshots":snapshots,"channels":channels,"packages":packages,"trend":{"labels":labels,"amount":amounts,"orders":f.iter().map(|e|e.1).collect::<Vec<_>>(),"users":f.iter().map(|e|e.2).collect::<Vec<_>>() }},
            "recent":{"visits":recent.into_iter().map(|(path,title)|json!({"visitPath":path,"pageTitle":title})).collect::<Vec<_>>(),"records":recent_records,"orders":recent_orders}
        });
        response
            .as_object_mut()
            .unwrap()
            .extend(rankings.as_object().unwrap().clone());
        Ok(response)
    }
}
