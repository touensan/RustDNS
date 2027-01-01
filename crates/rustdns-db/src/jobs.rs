//! Only bounded local cleanup is schedulable. DNS expiry stays behind the
//! existing dnsr1:expiry lease and integration policy in rustdns-worker.
use crate::{MySqlRepo, billing::actor, db, rows::DecodeRow, select::Select};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Timelike};
use rustdns_core::{AppError, AppResult, AuthContext, PageQuery, TenantScope};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Row, mysql::MySqlRow};

fn invalid() -> AppError {
    AppError::BadRequest("任务别名、调度策略或参数无效".into())
}
fn check(a: &AuthContext, perm: &str) -> AppResult<()> {
    if a.admin_scope() != TenantScope::PlatformAdmin
        || a.impersonator_user_id.is_some()
        || !a.has_permission(perm)
    {
        return Err(AppError::Forbidden("仅平台管理员可管理任务".into()));
    }
    Ok(())
}

fn statement(alias: &str) -> AppResult<&'static str> {
    match alias {
        "session.purgeExpired" => Ok(
            "DELETE FROM rustdns_session WHERE expires_at<=UTC_TIMESTAMP(6) ORDER BY expires_at,sid_hash LIMIT 500",
        ),
        "captcha.purgeExpired" => Ok(
            "DELETE FROM rustdns_captcha WHERE expires_at<=UTC_TIMESTAMP(6) ORDER BY expires_at,challenge LIMIT 500",
        ),
        _ => Err(invalid()),
    }
}

// Numeric Quartz subset: seconds through weekday, optional wildcard year.
// A missed tick is skipped (misfirePolicy 3). Validate every alternative
// even after a match, so malformed suffixes never enter the database.
fn cron(expr: &str, now: NaiveDateTime) -> AppResult<bool> {
    let f: Vec<_> = expr.split_ascii_whitespace().collect();
    if expr.len() > 128
        || !(f.len() == 6 || f.len() == 7 && f[6] == "*")
        || (f[3] == "?") == (f[5] == "?")
    {
        return Err(invalid());
    }
    let mut matched = true;
    for (i, (lo, hi, value)) in [
        (0, 59, now.second()),
        (0, 59, now.minute()),
        (0, 23, now.hour()),
        (1, 31, now.day()),
        (1, 12, now.month()),
        (1, 7, now.weekday().number_from_sunday()),
    ]
    .into_iter()
    .enumerate()
    {
        if matches!(i, 3 | 5) && f[i] == "?" {
            continue;
        }
        let mut hit = false;
        for item in f[i].split(',') {
            let number = |s: &str| s.parse::<u32>().map_err(|_| invalid());
            let (range, step) = match item.split_once('/') {
                Some((r, n)) => (r, number(n)?),
                None => (item, 1),
            };
            let (start, end) = if range == "*" {
                (lo, hi)
            } else if let Some((a, b)) = range.split_once('-') {
                (number(a)?, number(b)?)
            } else {
                let v = number(range)?;
                (v, if item.contains('/') { hi } else { v })
            };
            if start < lo || end > hi || start > end || step == 0 || step > hi {
                return Err(invalid());
            }
            hit |= (start..=end).contains(&value) && (value - start) % step == 0;
        }
        matched &= hit;
    }
    Ok(matched)
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct JobInput {
    pub job_id: Option<i64>,
    pub job_name: String,
    pub job_group: String,
    pub invoke_target: String,
    pub cron_expression: String,
    pub misfire_policy: String,
    pub concurrent: String,
    pub status: String,
}
impl JobInput {
    fn validate(&self) -> AppResult<()> {
        for s in [&self.job_name, &self.job_group] {
            if s.trim().is_empty() || s.chars().count() > 64 || s.chars().any(char::is_control) {
                return Err(invalid());
            }
        }
        if !matches!(self.status.as_str(), "0" | "1")
            || !matches!(self.concurrent.as_str(), "" | "1")
            || !matches!(self.misfire_policy.as_str(), "" | "3")
        {
            return Err(invalid());
        }
        statement(&self.invoke_target)?;
        cron(&self.cron_expression, chrono::Utc::now().naive_utc())?;
        Ok(())
    }
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct JobFilter {
    pub job_name: String,
    pub job_group: String,
    pub invoke_target: String,
    pub status: String,
    #[serde(rename = "params[beginTime]", alias = "beginTime")]
    pub begin: String,
    #[serde(rename = "params[endTime]", alias = "endTime")]
    pub end: String,
}
struct JobRow(Value);
impl DecodeRow for JobRow {
    fn decode(r: &MySqlRow) -> Result<Self, sqlx::Error> {
        let mut row = json!({"jobId":r.try_get::<i64,_>("job_id")?,"jobName":r.try_get::<String,_>("job_name")?,
            "jobGroup":r.try_get::<String,_>("job_group")?,"invokeTarget":r.try_get::<String,_>("invoke_target")?,
            "status":r.try_get::<String,_>("status")?});
        let time = |name: &str| -> Result<Value, sqlx::Error> {
            let date = r.try_get::<NaiveDateTime, _>(name)? + Duration::hours(8);
            Ok(json!(date.format("%Y-%m-%d %H:%M:%S").to_string()))
        };
        if let Ok(id) = r.try_get::<i64, _>("job_log_id") {
            row["jobLogId"] = json!(id);
            row["jobMessage"] = json!(r.try_get::<String, _>("job_message")?);
            row["exceptionInfo"] = json!(r.try_get::<String, _>("exception_info")?);
            row["startTime"] = time("start_time")?;
            row["endTime"] = time("end_time")?;
            row["createTime"] = row["startTime"].clone();
        } else {
            row["cronExpression"] = json!(r.try_get::<String, _>("cron_expression")?);
            row["misfirePolicy"] = json!("3");
            row["concurrent"] = json!("1");
            row["createTime"] = time("create_time")?;
        }
        Ok(Self(row))
    }
}
fn selection(log: bool) -> Select {
    Select::new(
        "*",
        if log {
            "FROM rustdns_job_log WHERE 1=1"
        } else {
            "FROM rustdns_job WHERE 1=1"
        },
    )
}

impl MySqlRepo {
    pub async fn jobs_list(
        &self,
        a: &AuthContext,
        log: bool,
        q: &JobFilter,
        page: Option<&PageQuery>,
    ) -> AppResult<(Vec<Value>, u64)> {
        check(
            a,
            if page.is_some() {
                "monitor:job:list"
            } else {
                "monitor:job:export"
            },
        )?;
        let mut s = selection(log);
        s.text("job_name LIKE CONCAT('%',?,'%')", Some(&q.job_name));
        s.text("job_group=?", Some(&q.job_group));
        s.text(
            "invoke_target LIKE CONCAT('%',?,'%')",
            Some(&q.invoke_target),
        );
        s.text("status=?", Some(&q.status));
        for (start, v) in [(true, &q.begin), (false, &q.end)] {
            if v.is_empty() {
                continue;
            }
            let date = NaiveDate::parse_from_str(v, "%Y-%m-%d").map_err(|_| invalid())?;
            let date = if start {
                date
            } else {
                date.succ_opt().ok_or_else(invalid)?
            };
            let t = date.and_hms_opt(0, 0, 0).ok_or_else(invalid)? - Duration::hours(8);
            s.and(match (log, start) {
                (true, true) => "start_time>=?",
                (true, false) => "start_time<?",
                (false, true) => "create_time>=?",
                (false, false) => "create_time<?",
            });
            s.bind_text(&t.to_string());
        }
        let (rows, total) = if let Some(p) = page {
            s.page::<JobRow>(
                &self.pool,
                p,
                if log {
                    "job_log_id DESC"
                } else {
                    "job_id DESC"
                },
                &[],
            )
            .await?
        } else {
            let rows = s
                .all::<JobRow>(
                    &self.pool,
                    if log {
                        "job_log_id DESC LIMIT 10001"
                    } else {
                        "job_id DESC LIMIT 10001"
                    },
                )
                .await?;
            if rows.len() > 10000 {
                return Err(AppError::BadRequest(
                    "导出超过一万行，请缩小筛选范围".into(),
                ));
            }
            let total = rows.len() as u64;
            (rows, total)
        };
        Ok((rows.into_iter().map(|r| r.0).collect(), total))
    }
    pub async fn job_detail(
        &self,
        a: &AuthContext,
        log: bool,
        id: i64,
    ) -> AppResult<Option<Value>> {
        check(a, "monitor:job:query")?;
        let mut s = selection(log);
        s.number(if log { "job_log_id=?" } else { "job_id=?" }, id);
        Ok(s.one::<JobRow>(&self.pool).await?.map(|r| r.0))
    }
    pub async fn save_job(&self, a: &AuthContext, x: &JobInput, edit: bool) -> AppResult<()> {
        check(
            a,
            if edit {
                "monitor:job:edit"
            } else {
                "monitor:job:add"
            },
        )?;
        x.validate()?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let mut q=sqlx::query(if edit{"UPDATE rustdns_job SET job_name=?,job_group=?,invoke_target=?,cron_expression=?,status=? WHERE job_id=?"}
            else{"INSERT INTO rustdns_job(job_name,job_group,invoke_target,cron_expression,status) VALUES(?,?,?,?,?)"})
            .bind(&x.job_name).bind(&x.job_group).bind(&x.invoke_target).bind(&x.cron_expression).bind(&x.status);
        if edit {
            let id = x.job_id.ok_or_else(invalid)?;
            sqlx::query("SELECT job_id FROM rustdns_job WHERE job_id=? FOR UPDATE")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
            q = q.bind(id);
        }
        q.execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)
    }
    pub async fn set_job_status(&self, a: &AuthContext, id: i64, status: &str) -> AppResult<()> {
        check(a, "monitor:job:changeStatus")?;
        if !matches!(status, "0" | "1") {
            return Err(invalid());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        sqlx::query("SELECT job_id FROM rustdns_job WHERE job_id=? FOR UPDATE")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
        sqlx::query("UPDATE rustdns_job SET status=? WHERE job_id=?")
            .bind(status)
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)
    }
    pub async fn remove_jobs(
        &self,
        a: &AuthContext,
        log: bool,
        ids: Option<&[i64]>,
    ) -> AppResult<()> {
        check(a, "monitor:job:remove")?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        match ids {
            None if log => {
                sqlx::query("DELETE FROM rustdns_job_log")
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
            }
            Some(ids) if (1..=200).contains(&ids.len()) => {
                for id in ids {
                    let result = sqlx::query(if log {
                        "DELETE FROM rustdns_job_log WHERE job_log_id=?"
                    } else {
                        "DELETE FROM rustdns_job WHERE job_id=?"
                    })
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
                    if result.rows_affected() != 1 {
                        return Err(AppError::NotFound("任务或日志不存在".into()));
                    }
                }
            }
            _ => return Err(invalid()),
        }
        tx.commit().await.map_err(db)
    }
    pub async fn run_job(&self, a: &AuthContext, id: i64) -> AppResult<()> {
        check(a, "monitor:job:changeStatus")?;
        self.execute_job(id, Some(a)).await
    }
    pub async fn jobs_tick(&self, stopping: impl Fn() -> bool) -> AppResult<()> {
        let rows=sqlx::query("SELECT job_id,cron_expression,UTC_TIMESTAMP() AS tick FROM rustdns_job WHERE status='0'").fetch_all(&self.pool).await.map_err(db)?;
        let mut failure = None;
        for row in rows {
            if stopping() { break; }
            let time: NaiveDateTime = row.try_get("tick").map_err(db)?;
            if cron(
                row.try_get("cron_expression").map_err(db)?,
                time + Duration::hours(8),
            )? {
                if let Err(e) = self
                    .execute_job(row.try_get("job_id").map_err(db)?, None)
                    .await
                {
                    failure = Some(e);
                }
            }
        }
        failure.map_or(Ok(()), Err)
    }
    // Serialize manual and scheduled invocation on the same row. The DB tick,
    // successful deletion and log entry commit together across all replicas.
    async fn execute_job(&self, id: i64, a: Option<&AuthContext>) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        if let Some(a) = a {
            actor(&mut tx, a).await?;
        }
        let row = sqlx::query(
            "SELECT *,UTC_TIMESTAMP() AS tick FROM rustdns_job WHERE job_id=? FOR UPDATE",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        let start: NaiveDateTime = row.try_get("tick").map_err(db)?;
        let last: Option<NaiveDateTime> = row.try_get("last_tick").map_err(db)?;
        if a.is_none()
            && (row.try_get::<&str, _>("status").map_err(db)? != "0"
                || !cron(
                    row.try_get("cron_expression").map_err(db)?,
                    start + Duration::hours(8),
                )?
                || last.is_some_and(|t| t >= start))
        {
            return Ok(());
        }
        let target: &str = row.try_get("invoke_target").map_err(db)?;
        let name: &str = row.try_get("job_name").map_err(db)?;
        let group: &str = row.try_get("job_group").map_err(db)?;
        let source = if let Some(a) = a {
            format!("手动执行 (用户 {})", a.user_id)
        } else {
            "定时执行".to_owned()
        };
        let result = sqlx::query(statement(target)?).execute(&mut *tx).await;
        let insert="INSERT INTO rustdns_job_log(job_id,job_name,job_group,invoke_target,start_time,end_time,status,job_message,exception_info)
            VALUES(?,?,?,?,?,UTC_TIMESTAMP(6),?,?,?)";
        let log = sqlx::query(insert)
            .bind(id)
            .bind(name)
            .bind(group)
            .bind(target)
            .bind(start);
        match result {
            Ok(r) => {
                sqlx::query("UPDATE rustdns_job SET last_tick=? WHERE job_id=?")
                    .bind(start)
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
                log.bind("0")
                    .bind(format!("{source}，清理 {} 条", r.rows_affected()))
                    .bind("")
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
                tx.commit().await.map_err(db)
            }
            Err(e) => {
                tx.rollback().await.map_err(db)?;
                log.bind("1")
                    .bind(source)
                    .bind("清理执行失败")
                    .execute(&self.pool)
                    .await
                    .map_err(db)?;
                Err(db(e))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quartz_numeric_subset_validates_whole_expression() {
        let t = NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(14, 20, 0)
            .unwrap();
        assert!(cron("0 0/10 * * * ?", t).unwrap());
        assert!(cron("0 0,20,40 8-17 ? * 2-6 *", t).unwrap());
        assert!(!cron("0 0/15 * * * ?", t).unwrap());
        for v in [
            "0 20,99 * * * ?",
            "0 */0 * * * ?",
            "0 * * ? * ?",
            "@hourly",
            "0 * * * * *",
            "0 * * ? * 0",
            "0 * 24 ? * 1",
            "0 * * * * ?;",
        ] {
            assert!(cron(v, t).is_err(), "{v}");
        }
    }
    #[test]
    fn no_dynamic_targets_or_secondary_expiry_path() {
        for target in ["session.purgeExpired", "captcha.purgeExpired"] {
            assert!(statement(target).unwrap().contains("LIMIT 500"));
        }
        for target in [
            "session.purgeExpired()",
            "dnsr1RecordExpiryMailTask.processExpiry()",
            "java.lang.Runtime.exec",
            "captcha.purgeExpired;",
        ] {
            assert!(statement(target).is_err());
        }
    }
}
