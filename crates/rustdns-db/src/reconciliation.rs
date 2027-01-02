//! Paid synchronizations may share a task. Always follow the exact debit
//! recorded by the initiating transaction, never "the latest" record charge.
use crate::{
    MySqlRepo,
    billing::{Posting, actor, post},
    db,
    dns_write::clear_window,
    rows::DecodeRow,
    select::Select,
};
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use rustdns_core::{
    AppError, AppResult, AuthContext, PageQuery, dns_models::*, models::DnsRecordItem, serde_dt,
};
use rustdns_domain::billing::balance_after;
use serde::Serialize;
use sqlx::{FromRow, MySqlConnection, mysql::MySqlRow};

fn conflict() -> AppError {
    AppError::Conflict("原扣款或对账状态已变更".into())
}
fn denied() -> AppError {
    AppError::Forbidden("无权操作该对账单".into())
}

pub(crate) async fn link(
    conn: &mut MySqlConnection,
    r: &DnsRecordItem,
    task: i64,
    ledger: i64,
) -> AppResult<()> {
    let count = sqlx::query("INSERT INTO rustdns_dns_charge
        (ledger_id,task_id,record_id,record_version,tenant_id,user_id)
        SELECT l.id,t.id,t.record_id,t.record_version,l.tenant_id,l.user_id
        FROM dnsr1_point_ledger l JOIN dnsr1_dns_sync_task t ON t.id=?
        WHERE l.id=? AND l.user_id=? AND l.tenant_id=? AND l.direction='OUT' AND l.change_points>0
        AND l.related_order_no=? AND l.biz_type IN ('DNS_CREATE','DNS_EDIT','DNS_RENEW')
        AND t.record_no=l.related_order_no AND t.record_id=? AND t.record_version=? AND t.status='PENDING'")
        .bind(task).bind(ledger).bind(r.user_id).bind(r.tenant_id).bind(&r.record_no)
        .bind(r.id).bind(r.record_version).execute(conn).await.map_err(db)?.rows_affected();
    if count != 1 {
        return Err(conflict());
    }
    Ok(())
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Charge {
    ledger_id: i64,
    task_id: i64,
    record_id: i64,
    record_version: u64,
    tenant_id: i64,
    user_id: i64,
    status: String,
    reversal_id: Option<i64>,
    reason: Option<String>,
    resolved_by: Option<i64>,
    #[serde(serialize_with = "serde_dt::naive")]
    create_time: NaiveDateTime,
    #[serde(serialize_with = "serde_dt::naive")]
    update_time: NaiveDateTime,
    record_no: String,
    biz_type: String,
    change_points: Decimal,
    task_status: String,
    operation: String,
    task_version: u64,
}

impl DecodeRow for Charge {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Self::from_row(row)
    }
}

const COLUMNS: &str = "c.*,t.record_no,l.biz_type,l.change_points,t.status AS task_status,
    t.operation,t.record_version AS task_version";
const SOURCE:&str="FROM rustdns_dns_charge c
    JOIN dnsr1_dns_sync_task t ON t.id=c.task_id AND t.record_id=c.record_id
    JOIN dnsr1_point_ledger l ON l.id=c.ledger_id AND l.user_id=c.user_id AND l.tenant_id=c.tenant_id
    WHERE l.direction='OUT' AND l.change_points>0 AND l.related_order_no=t.record_no
    AND l.biz_type IN ('DNS_CREATE','DNS_EDIT','DNS_RENEW')";

impl Charge {
    async fn resolve(
        &self,
        conn: &mut MySqlConnection,
        refund: bool,
        reason: &str,
        admin: Option<&AuthContext>,
    ) -> AppResult<Option<i64>> {
        if self.status != "REVIEW"
            || !matches!(
                self.task_status.as_str(),
                SYNC_STATUS_DEAD | SYNC_STATUS_SUCCESS
            )
        {
            return Err(conflict());
        }
        let reversal = if refund {
            let member = sqlx::query(
                "SELECT p.user_id FROM dnsr1_user_profile p
                JOIN sys_user u ON u.user_id=p.user_id AND u.del_flag='0'
                WHERE p.user_id=? AND p.tenant_id=? LOCK IN SHARE MODE",
            )
            .bind(self.user_id)
            .bind(self.tenant_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(db)?;
            if member.is_none() {
                return Err(conflict());
            }
            Some(
                post(
                    conn,
                    Posting {
                        user: self.user_id,
                        tenant: self.tenant_id,
                        delta: self.change_points,
                        business: "DNS_REVERSAL",
                        key: format!("DNS_REVERSAL_{}", self.ledger_id),
                        ledger: None,
                        order: Some(&self.record_no),
                        related: Some(self.ledger_id),
                        description: "DNS 同步扣费冲正",
                        operator: admin.map_or("worker", |a| a.user_name.as_str()),
                    },
                )
                .await?,
            )
        } else {
            None
        };
        let count = sqlx::query(
            "UPDATE rustdns_dns_charge SET status=?,reason=?,resolved_by=?,reversal_id=?
            WHERE ledger_id=? AND status='REVIEW' AND reversal_id IS NULL",
        )
        .bind(if refund { "REFUNDED" } else { "KEPT" })
        .bind(crate::audit_text(reason))
        .bind(admin.map(|a| a.user_id))
        .bind(reversal)
        .bind(self.ledger_id)
        .execute(conn)
        .await
        .map_err(db)?
        .rows_affected();
        if count != 1 {
            return Err(conflict());
        }
        Ok(reversal)
    }
}

// The caller holds the record and task locks in that order. On CREATE the
// durable CREATING fence precedes the first network write. On UPDATE and
// RENEW we cannot establish non-delivery from an error string or HTTP status.
pub(crate) async fn finish(conn: &mut MySqlConnection, task: i64) -> AppResult<()> {
    let (status, remark): (String, Option<String>) =
        sqlx::query_as("SELECT status,remark FROM dnsr1_dns_sync_task WHERE id=? FOR UPDATE")
            .bind(task)
            .fetch_one(&mut *conn)
            .await
            .map_err(db)?;
    match status.as_str() {
        SYNC_STATUS_SUCCESS if remark.as_deref() != Some("SUCCESS") => {
            // A superseded or skipped task is terminal, but proves no delivery.
            sqlx::query("UPDATE rustdns_dns_charge SET status='REVIEW',reason='同步已跳过，需核对后续任务及交付状态' WHERE task_id=? AND status='PENDING'")
                .bind(task).execute(conn).await.map_err(db)?;
            return Ok(());
        }
        SYNC_STATUS_SUCCESS => {
            sqlx::query("UPDATE rustdns_dns_charge SET status='APPLIED' WHERE task_id=? AND status='PENDING'")
                .bind(task).execute(conn).await.map_err(db)?;
            return Ok(());
        }
        SYNC_STATUS_DEAD => (),
        _ => return Ok(()),
    }
    let count = sqlx::query(
        "UPDATE rustdns_dns_charge SET status='REVIEW',reason='同步终止，需核对上游与本地权益'
        WHERE task_id=? AND status='PENDING'",
    )
    .bind(task)
    .execute(&mut *conn)
    .await
    .map_err(db)?
    .rows_affected();
    if count != 1 {
        return Ok(());
    }
    let sql = format!("SELECT {COLUMNS} {SOURCE} AND c.task_id=? AND c.status='REVIEW' FOR UPDATE");
    let Some(c) = sqlx::query_as::<_, Charge>(&sql)
        .bind(task)
        .fetch_optional(&mut *conn)
        .await
        .map_err(db)?
    else {
        return Ok(());
    };
    if c.operation != SYNC_OP_CREATE
        || c.biz_type != "DNS_CREATE"
        || c.record_version != 1
        || c.task_version != 1
    {
        return Ok(());
    }
    let eligible=sqlx::query("SELECT id FROM dnsr1_dns_record WHERE id=? AND record_no=? AND user_id=?
        AND tenant_id=? AND record_version=1 AND sync_status='QUEUED' AND del_flag='0'
        AND pending_delete_task_id IS NULL AND aggregate_record_id IS NULL AND ssl_enabled=0 FOR UPDATE")
        .bind(c.record_id).bind(&c.record_no).bind(c.user_id).bind(c.tenant_id)
        .fetch_optional(&mut *conn).await.map_err(db)?;
    if eligible.is_none() {
        return Ok(());
    }
    let proxy = sqlx::query(
        "SELECT id FROM dnsr1_proxy_site WHERE active_record_id=? LIMIT 1 LOCK IN SHARE MODE",
    )
    .bind(c.record_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(db)?;
    if proxy.is_some() {
        return Ok(());
    }
    // A changed account owner or an account at its precision ceiling must not
    // prevent the terminal worker transition. Leave such cases in REVIEW.
    let balance: Option<Decimal> = sqlx::query_scalar(
        "SELECT a.balance FROM dnsr1_user_profile p
        JOIN sys_user u ON u.user_id=p.user_id AND u.del_flag='0'
        JOIN dnsr1_point_account a ON a.user_id=p.user_id
        WHERE p.user_id=? AND p.tenant_id=? FOR UPDATE",
    )
    .bind(c.user_id)
    .bind(c.tenant_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(db)?;
    if !balance.is_some_and(|b| balance_after(b, c.change_points).is_ok()) {
        return Ok(());
    }
    c.resolve(conn, true, "上游创建前终止，无已交付资源，自动冲正", None)
        .await?;
    let count=sqlx::query("UPDATE dnsr1_dns_record SET del_flag='2',active_fqdn=NULL,
        record_version=record_version+1,sync_status='FAILED',sync_error='创建前终止，已冲正',update_time=UTC_TIMESTAMP(6)
        WHERE id=? AND record_version=1 AND del_flag='0' AND aggregate_record_id IS NULL
        AND pending_delete_task_id IS NULL AND sync_status='QUEUED'")
        .bind(c.record_id).execute(&mut *conn).await.map_err(db)?.rows_affected();
    if count != 1 {
        return Err(conflict());
    }
    clear_window(conn, c.record_id).await
}

impl MySqlRepo {
    pub async fn dns_charge_list(
        &self,
        a: &AuthContext,
        status: Option<&str>,
        page: &PageQuery,
    ) -> AppResult<(Vec<Charge>, u64)> {
        if !a.has_permission("dnsr1:points:ledger:list") {
            return Err(denied());
        }
        let mut s = Select::new(COLUMNS, SOURCE);
        s.tenant(a.admin_scope(), "c.tenant_id=?");
        s.text("c.status=?", status);
        s.page(&self.pool, page, "c.ledger_id DESC", &[]).await
    }

    pub async fn resolve_dns_charge(
        &self,
        a: &AuthContext,
        ledger: i64,
        decision: &str,
        reason: &str,
    ) -> AppResult<Option<i64>> {
        if !a.has_permission("dnsr1:points:ledger:adjust") {
            return Err(denied());
        }
        let reason = reason.trim();
        if !matches!(decision, "REFUND" | "KEEP")
            || reason.is_empty()
            || reason.chars().count() > 500
            || reason.chars().any(char::is_control)
        {
            return Err(AppError::BadRequest(
                "请选择 REFUND 或 KEEP 并填写对账依据".into(),
            ));
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, a).await?;
        let sql = format!("SELECT {COLUMNS} {SOURCE} AND c.ledger_id=? FOR UPDATE");
        let c = sqlx::query_as::<_, Charge>(&sql)
            .bind(ledger)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
        if !a.can_access_tenant(c.tenant_id) {
            return Err(denied());
        }
        let refund = decision == "REFUND";
        if (refund && c.status == "REFUNDED") || (!refund && c.status == "KEPT") {
            return Ok(c.reversal_id);
        }
        let reversal = c.resolve(&mut tx, refund, reason, Some(a)).await?;
        tx.commit().await.map_err(db)?;
        Ok(reversal)
    }
}
