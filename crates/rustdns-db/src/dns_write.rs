use async_trait::async_trait;
use rust_decimal::Decimal;
use rustdns_core::{
    adapters::AggregateDnsDomain, auth::{AuthContext, TenantScope}, dns_models::*,
    error::{AppError, AppResult}, models::*, repos::DnsWriteRepo, response::PageQuery,
};
use sqlx::{MySqlConnection, Row};
use crate::{MySqlRepo, db, dns_read::available, rows::DecodeRow, select::Select};

pub(crate) fn scope(auth: &AuthContext, tenant: i64) -> AppResult<()> {
    if !auth.can_access_tenant(tenant) {
        return Err(AppError::Forbidden("无权访问该租户".into()));
    }
    Ok(())
}

pub(crate) fn platform(auth: &AuthContext) -> bool {
    matches!(auth.admin_scope(), TenantScope::PlatformAdmin)
}

fn global(auth: &AuthContext) -> AppResult<()> {
    scope(auth, 0)
}

fn required(id: Option<i64>) -> AppResult<i64> {
    id.ok_or_else(|| AppError::BadRequest("缺少编号".into()))
}

fn check_owner(auth: &AuthContext, admin: bool, user: i64, tenant: i64) -> AppResult<()> {
    if !admin && (auth.user_id != user || auth.tenant_id != tenant) {
        return Err(AppError::Forbidden("无权操作该记录".into()));
    }
    scope(auth, tenant)
}

pub(crate) async fn record(conn: &mut MySqlConnection, id: i64, lock: bool) -> AppResult<Option<DnsRecordItem>> {
    // Lock just the record first. Avoid taking exclusive locks on unrelated catalog rows.
    if lock && sqlx::query("SELECT `id` FROM `dnsr1_dns_record` WHERE `id`=? FOR UPDATE")
        .bind(id).fetch_optional(&mut *conn).await.map_err(db)?.is_none() {
        return Ok(None);
    }
    sqlx::query("SELECT r.*,u.`user_name`,d.`domain_name`,p.`plan_name` FROM `dnsr1_dns_record` r
        LEFT JOIN `dnsr1_user_profile` f ON f.`user_id`=r.`user_id` AND f.`tenant_id`=r.`tenant_id`
        LEFT JOIN `sys_user` u ON u.`user_id`=f.`user_id`
        LEFT JOIN `dnsr1_domain` d ON d.`id`=r.`domain_id` AND d.`tenant_id`=r.`tenant_id`
        LEFT JOIN `dnsr1_domain_plan` p ON p.`id`=r.`plan_id` AND p.`tenant_id`=r.`tenant_id` AND p.`domain_id`=r.`domain_id`
        WHERE r.`id`=?").bind(id).fetch_optional(conn).await.map_err(db)?
        .as_ref().map(DnsRecordItem::decode).transpose().map_err(db)
}

async fn locked(conn: &mut MySqlConnection, auth: &AuthContext, id: i64, admin: bool, deleted: bool) -> AppResult<DnsRecordItem> {
    let r = record(conn, id, true).await?.filter(|r| r.del_flag == if deleted { "2" } else { "0" })
        .ok_or_else(|| AppError::NotFound("解析记录不存在".into()))?;
    check_owner(auth, admin, r.user_id, r.tenant_id)?;
    Ok(r)
}

fn record_error(error: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(e) = &error {
        if e.is_unique_violation() && e.message().contains("uk_active_fqdn") {
            return AppError::Conflict("域名已被使用".into());
        }
    }
    db(error)
}

fn check_pending(r: &DnsRecordItem) -> AppResult<()> {
    if r.pending_delete_task_id.is_some() {
        return Err(AppError::Conflict("记录正在删除中，无法修改".into()));
    }
    Ok(())
}

async fn check_edit(conn: &mut MySqlConnection, r: &DnsRecordItem, allow_expired: bool) -> AppResult<()> {
    check_pending(r)?;
    if !allow_expired {
        let now: chrono::NaiveDateTime = sqlx::query_scalar("SELECT UTC_TIMESTAMP(6)")
            .fetch_one(conn).await.map_err(db)?;
        if r.status == RECORD_STATUS_EXPIRED || r.expire_time.is_some_and(|t| t <= now.and_utc()) {
            return Err(AppError::BadRequest("记录已过期，请先续费".into()));
        }
    }
    Ok(())
}

async fn member_rate(
    conn: &mut MySqlConnection,
    user: i64,
    tenant: i64,
    require_real: bool,
    create: bool,
    domain_access: Option<(i32, Option<i64>)>,
) -> AppResult<Decimal> {
    let verified: i32 = sqlx::query_scalar("SELECT `realname_status` FROM `dnsr1_user_profile`
        WHERE `user_id`=? AND `tenant_id`=? FOR UPDATE")
        .bind(user).bind(tenant).fetch_one(&mut *conn).await.map_err(db)?;
    let group: Option<(i64, i32, bool, bool, Decimal)> = sqlx::query_as(
        "SELECT m.`group_id`,g.`max_records`,g.`require_real_name`,g.`allow_hidden_domain`,g.`discount_rate`
        FROM `dnsr1_user_member` m JOIN `dnsr1_member_group` g ON g.`id`=m.`group_id` AND g.`tenant_id` IN (0,m.`tenant_id`)
        WHERE m.`user_id`=? AND m.`tenant_id`=? AND g.`status`='0' AND m.`status`='0'
        AND (m.`start_time` IS NULL OR m.`start_time`<=UTC_TIMESTAMP(6))
        AND (m.`expire_time` IS NULL OR m.`expire_time`>UTC_TIMESTAMP(6)) LOCK IN SHARE MODE")
        .bind(user).bind(tenant).fetch_optional(&mut *conn).await.map_err(db)?;
    if let Some((hidden_status, domain_group_id)) = domain_access {
        let required_group = domain_group_id.unwrap_or(0);
        let public_visible = hidden_status == 0 && required_group == 0;
        let group_visible = group.as_ref().is_some_and(|(mg, _, _, allow_hidden, _)| {
            (required_group == 0 || *mg == required_group) && (hidden_status == 0 || *allow_hidden)
        });
        if !public_visible && !group_visible {
            return Err(AppError::Forbidden("当前无权使用该域名".into()));
        }
    }
    let (_, cap, group_real, _, rate) = group.unwrap_or((0, 0, false, false, Decimal::ONE));
    let policy_requires_real = verified != 1 && sqlx::query(
        "SELECT 1 FROM dnsr1_realname_config WHERE tenant_id=? AND enabled=1 AND status='0' AND require_for_dns=1 LIMIT 1 LOCK IN SHARE MODE")
        .bind(tenant).fetch_optional(&mut *conn).await.map_err(db)?.is_some();
    if (require_real || group_real || policy_requires_real) && verified != 1 {
        return Err(AppError::Forbidden("请先完成实名认证".into()));
    }
    if create && cap > 0 {
        let used: u64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS UNSIGNED) FROM `dnsr1_dns_record`
            WHERE `user_id`=? AND `tenant_id`=? AND `del_flag`='0'")
            .bind(user).bind(tenant).fetch_one(conn).await.map_err(db)?;
        if used >= cap as u64 { return Err(AppError::BadRequest("已达到解析记录上限".into())) }
    }
    Ok(if rate > Decimal::ZERO && rate <= Decimal::ONE { rate } else { Decimal::ONE })
}

async fn locked_plan(conn: &mut MySqlConnection, id: i64, domain: i64, tenant: i64, renew: bool)
    -> AppResult<(i32, Decimal, Decimal)> {
    sqlx::query_as("SELECT `days`,IF(?,`renewal_points`,`sold_points`),`lowest_points` FROM `dnsr1_domain_plan`
        WHERE `id`=? AND `domain_id`=? AND `tenant_id`=? AND `status`='0' AND `del_flag`='0' AND `days`>0 LOCK IN SHARE MODE")
        .bind(renew).bind(id).bind(domain).bind(tenant).fetch_optional(conn).await.map_err(db)?
        .ok_or_else(|| AppError::BadRequest("套餐无效".into()))
}

fn plan_price(base: Decimal, floor: Decimal, rate: Decimal) -> AppResult<Decimal> {
    if base < Decimal::ZERO || floor < Decimal::ZERO {
        return Err(AppError::BadRequest("套餐积分无效".into()));
    }
    let discounted = base.checked_mul(rate).ok_or_else(|| AppError::BadRequest("套餐积分无效".into()))?;
    Ok(round_points(discounted.max(floor)))
}

fn blocked(host: &str, prefixes: Option<&str>) -> bool {
    let host = host.to_ascii_lowercase();
    prefixes.unwrap_or_default().split(|c: char| c.is_whitespace() || ",，;；".contains(c))
        .filter(|s| !s.is_empty()).any(|s| {
            let p = s.to_ascii_lowercase();
            host == p || host.starts_with(&format!("{p}.")) || host.ends_with(&format!(".{p}"))
        })
}

struct Charge<'a> {
    amount: Decimal,
    ledger: Option<String>,
    key: Option<String>,
    business: &'static str,
    operator: &'a str,
}

async fn debit(conn: &mut MySqlConnection, user: i64, tenant: i64, number: &str, c: Charge<'_>) -> AppResult<Option<i64>> {
    if c.amount < Decimal::ZERO {
        return Err(AppError::BadRequest("扣款积分无效".into()));
    }
    let amount = round_points(c.amount);
    if amount == Decimal::ZERO { return Ok(None) }
    let ledger = c.ledger.unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string());
    let id = crate::billing::post(conn, crate::billing::Posting {
        user, tenant, delta: -amount, business: c.business,
        key: match c.key {
            Some(k) if !k.trim().is_empty() && k.len()<=128 => {
                use sha2::{Digest,Sha256};
                format!("{}_{}_{}_{}",c.business,tenant,user,hex::encode(Sha256::digest(k.as_bytes())))
            }
            Some(_) => return Err(AppError::BadRequest("幂等键无效".into())),
            None => ledger.clone(),
        }, ledger: Some(ledger),
        order: Some(number), related: None, description: "DNS 解析扣费", operator: c.operator,
    }).await?;
    Ok(Some(id))
}

// The current record has already been locked. Read domain, profile and tenant policy
// in the same order as renewal, before locking the points account. Both JWT and
// Open API edits reach this path. Never trust a price or a change flag from the client.
async fn edit_cost(conn: &mut MySqlConnection, r: &DnsRecordItem, cmd: &UpdateDnsRecordCmd) -> AppResult<Decimal> {
    if cmd.is_admin_override { return Ok(Decimal::ZERO); }
    let (require_real, prefixes, hidden, group, domain): (bool, Option<String>, i32, Option<i64>, String) =
        sqlx::query_as("SELECT require_real_name,blocked_prefixes,hidden_status,group_id,domain_name FROM dnsr1_domain
            WHERE id=? AND tenant_id=? AND del_flag='0' AND status='0' LOCK IN SHARE MODE")
            .bind(r.domain_id).bind(r.tenant_id).fetch_optional(&mut *conn).await.map_err(db)?
            .ok_or_else(|| AppError::BadRequest("域名已停用或不可用，无法编辑".into()))?;
    if blocked(&cmd.host_record, prefixes.as_deref()) {
        return Err(AppError::Forbidden("该前缀不可用".into()));
    }
    if !cmd.fqdn.eq_ignore_ascii_case(&format!("{}.{}", cmd.host_record, domain)) {
        return Err(AppError::Conflict("域名已变更，请刷新后重试".into()));
    }
    member_rate(conn, r.user_id, r.tenant_id, require_real, false, Some((hidden, group))).await?;
    if r.host_record == cmd.host_record && r.record_type == cmd.record_type && r.record_line == cmd.record_line
        && r.record_value == cmd.record_value && r.ttl == cmd.ttl {
        return Ok(Decimal::ZERO);
    }
    let raw: Option<String> = sqlx::query_scalar("SELECT config_value FROM dnsr1_system_config
        WHERE tenant_id=? AND config_key='points.editRecordCost' LOCK IN SHARE MODE")
        .bind(r.tenant_id).fetch_optional(conn).await.map_err(db)?;
    rustdns_domain::billing::parse_points(raw.as_deref().unwrap_or("0"))
}

pub(crate) async fn clear_window(conn: &mut MySqlConnection, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM `dnsr1_dns_pause_window` WHERE `record_id`=?")
        .bind(id).execute(conn).await.map_err(db)?;
    Ok(())
}

pub(crate) async fn window(conn: &mut MySqlConnection, id: i64, lock: bool) -> AppResult<Option<DnsPauseWindowRecord>> {
    let sql = if lock { "SELECT * FROM `dnsr1_dns_pause_window` WHERE `record_id`=? FOR UPDATE" }
        else { "SELECT * FROM `dnsr1_dns_pause_window` WHERE `record_id`=?" };
    sqlx::query(sql).bind(id).fetch_optional(conn).await.map_err(db)?
        .as_ref().map(DnsPauseWindowRecord::decode).transpose().map_err(db)
}

pub(crate) fn same_identity(w: &DnsPauseWindowRecord, r: &DnsRecordItem) -> bool {
    w.record_no == r.record_no && w.fqdn == r.fqdn && w.user_id == r.user_id
        && w.tenant_id == r.tenant_id && w.domain_id == r.domain_id
}

async fn maintain_window(conn: &mut MySqlConnection, r: &DnsRecordItem, was_paused: bool) -> AppResult<()> {
    if r.status != RECORD_STATUS_PAUSED { return clear_window(conn, r.id).await }
    if was_paused && window(conn, r.id, true).await?.is_some_and(|w| same_identity(&w, r)) {
        return Ok(());
    }
    clear_window(conn, r.id).await?;
    sqlx::query("INSERT INTO `dnsr1_dns_pause_window`
        (`record_id`,`record_no`,`fqdn`,`user_id`,`tenant_id`,`domain_id`,`paused_at`) VALUES (?,?,?,?,?,?,UTC_TIMESTAMP(6))")
        .bind(r.id).bind(&r.record_no).bind(&r.fqdn).bind(r.user_id).bind(r.tenant_id).bind(r.domain_id)
        .execute(conn).await.map_err(db)?;
    Ok(())
}

pub(crate) fn identity(r: &DnsRecordItem, pause_window_id: Option<i64>) -> String {
    let mut obj = serde_json::json!({
        "recordId": r.id, "recordNo": r.record_no, "operation": if r.del_flag == "2" { SYNC_OP_DELETED_CLEANUP } else { SYNC_OP_EXPIRE_DELETE },
        "fqdn": r.fqdn, "ownerId": r.user_id, "tenantId": r.tenant_id, "domainId": r.domain_id,
        "dnsId": r.aggregate_record_id.as_deref().unwrap_or("")
    });
    if let Some(wid) = pause_window_id {
        obj["pauseWindow"] = serde_json::json!(wid);
    }
    obj.to_string()
}

// Callers hold the record lock. Never coalesce a new edit into an in-flight upstream request.
pub(crate) async fn enqueue(conn: &mut MySqlConnection, r: &DnsRecordItem, op: &str, payload: Option<&str>, actor: &str) -> AppResult<i64> {
    let (priority, attempts) = match op {
        SYNC_OP_EXPIRE_DELETE | SYNC_OP_DELETED_CLEANUP => (90, 30),
        SYNC_OP_DELETE => (90, 10),
        SYNC_OP_FORCE_REPAIR => (85, 12),
        SYNC_OP_PAUSE => (85, 10),
        _ => (50, 10),
    };
    let latest = sqlx::query("SELECT `id`,`operation`,`status`,`request_payload` FROM `dnsr1_dns_sync_task`
        WHERE `record_id`=? AND `record_no`=? ORDER BY `id` DESC LIMIT 1 FOR UPDATE")
        .bind(r.id).bind(&r.record_no).fetch_optional(&mut *conn).await.map_err(db)?;
    if let Some(row) = latest {
        if row.try_get::<String,_>("operation").map_err(db)? == op
            && row.try_get::<String,_>("status").map_err(db)? == SYNC_STATUS_PENDING
            && row.try_get::<Option<String>,_>("request_payload").map_err(db)?.as_deref() == payload {
            let id: i64 = row.try_get("id").map_err(db)?;
            sqlx::query("UPDATE `dnsr1_dns_sync_task` SET `record_version`=? WHERE `id`=?")
                .bind(r.record_version).bind(id).execute(conn).await.map_err(db)?;
            return Ok(id);
        }
    }
    Ok(sqlx::query("INSERT INTO `dnsr1_dns_sync_task` (`record_id`,`record_no`,`operation`,`priority`,
        `max_attempts`,`next_run_time`,`request_payload`,`create_by`,`record_version`) VALUES (?,?,?,?,?,UTC_TIMESTAMP(6),?,?,?)")
        .bind(r.id).bind(&r.record_no).bind(op).bind(priority).bind(attempts).bind(payload).bind(actor).bind(r.record_version)
        .execute(conn).await.map_err(db)?.last_insert_id() as i64)
}

pub(crate) async fn log(conn: &mut MySqlConnection, r: &DnsRecordItem, action: &str, actor: &str,
    success: bool, message: Option<&str>, payload: Option<&str>) -> AppResult<()> {
    sqlx::query("INSERT INTO `dnsr1_dns_operation_log`
        (`record_id`,`record_no`,`operation`,`create_by`,`success`,`message`,`request_payload`) VALUES (?,?,?,?,?,LEFT(?,500),?)")
        .bind(r.id).bind(&r.record_no).bind(action).bind(actor).bind(success).bind(message.map(crate::audit_text)).bind(payload.map(crate::audit_text))
        .execute(conn).await.map_err(db)?;
    Ok(())
}

async fn finish(conn: &mut MySqlConnection, id: i64, op: &str, actor: &str, sync: bool, was_paused: bool, ledger: Option<i64>) -> AppResult<DnsRecordItem> {
    let r = record(conn, id, false).await?.ok_or_else(|| db(sqlx::Error::RowNotFound))?;
    maintain_window(conn, &r, was_paused).await?;
    if sync {
        let task = enqueue(conn, &r, op, None, actor).await?;
        if let Some(ledger) = ledger {
            crate::reconciliation::link(conn, &r, task, ledger).await?;
        }
    }
    log(conn, &r, op, actor, true, None, None).await?;
    Ok(r)
}

#[async_trait]
impl DnsWriteRepo for MySqlRepo {

    async fn list_record_types_admin(&self, query: &RecordTypeQuery, page: &PageQuery) -> AppResult<(Vec<RecordTypeRecord>, u64)> {
        let mut s = Select::new("p.*", "FROM `dnsr1_record_type` p WHERE 1=1");
        s.text("p.`type_code`=?", query.type_code.as_deref());
        s.text("p.`type_name` LIKE CONCAT('%',?,'%')", query.type_name.as_deref());
        s.text("p.`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "p.`sort_order`,p.`id`", &[]).await
    }

    async fn create_record_type(&self, auth: &AuthContext, cmd: UpsertRecordTypeCmd) -> AppResult<i64> {
        global(auth)?;
        let result = sqlx::query("INSERT INTO `dnsr1_record_type` (`type_code`,`type_name`,`status`,`sort_order`) VALUES (?,?,?,?)")
            .bind(cmd.type_code).bind(cmd.type_name).bind(cmd.status).bind(cmd.sort_order)
            .execute(&self.pool).await.map_err(db)?;
        Ok(result.last_insert_id() as i64)
    }

    async fn update_record_type(&self, auth: &AuthContext, cmd: UpsertRecordTypeCmd) -> AppResult<()> {
        global(auth)?;
        let result = sqlx::query("UPDATE `dnsr1_record_type` SET `type_code`=?,`type_name`=?,`status`=?,`sort_order`=? WHERE `id`=?")
            .bind(cmd.type_code).bind(cmd.type_name).bind(cmd.status).bind(cmd.sort_order)
            .bind(required(cmd.id)?)
            .execute(&self.pool).await.map_err(db)?;
        if result.rows_affected() == 0 { return Err(db(sqlx::Error::RowNotFound)) }
        Ok(())
    }

    async fn delete_record_type(&self, auth: &AuthContext, id: i64) -> AppResult<u64> {
        global(auth)?;
        Ok(sqlx::query("DELETE FROM `dnsr1_record_type` WHERE `id`=?")
            .bind(id).execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn list_domain_tags(&self, query: &DomainTagQuery, page: &PageQuery) -> AppResult<(Vec<DomainTagRecord>, u64)> {
        let mut s = Select::new("p.*", "FROM `dnsr1_domain_tag` p WHERE p.`del_flag`='0'");
        s.text("p.`tag_code`=?", query.tag_code.as_deref());
        s.text("p.`tag_name` LIKE CONCAT('%',?,'%')", query.tag_name.as_deref());
        s.text("p.`tag_type`=?", query.tag_type.as_deref());
        s.text("p.`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "p.`sort_order`,p.`id`", &[]).await
    }

    async fn create_domain_tag(&self, auth: &AuthContext, cmd: UpsertDomainTagCmd) -> AppResult<i64> {
        global(auth)?;
        let result = sqlx::query("INSERT INTO `dnsr1_domain_tag` (`tag_code`,`tag_name`,`tag_type`,`status`,`sort_order`,`create_by`) VALUES (?,?,?,?,?,?)")
            .bind(cmd.tag_code).bind(cmd.tag_name).bind(cmd.tag_type).bind(cmd.status)
            .bind(cmd.sort_order).bind(cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        Ok(result.last_insert_id() as i64)
    }

    async fn update_domain_tag(&self, auth: &AuthContext, cmd: UpsertDomainTagCmd) -> AppResult<()> {
        global(auth)?;
        let result = sqlx::query("UPDATE `dnsr1_domain_tag` SET `tag_code`=?,`tag_name`=?,`tag_type`=?,`status`=?,`sort_order`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `del_flag`='0'")
            .bind(cmd.tag_code).bind(cmd.tag_name).bind(cmd.tag_type).bind(cmd.status)
            .bind(cmd.sort_order).bind(cmd.operator).bind(required(cmd.id)?)
            .execute(&self.pool).await.map_err(db)?;
        if result.rows_affected() == 0 { return Err(db(sqlx::Error::RowNotFound)) }
        Ok(())
    }

    async fn delete_domain_tag(&self, auth: &AuthContext, id: i64) -> AppResult<u64> {
        global(auth)?;
        Ok(sqlx::query("UPDATE `dnsr1_domain_tag` SET `del_flag`='2' WHERE `id`=? AND `del_flag`='0'")
            .bind(id).execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn create_domain(&self, auth: &AuthContext, cmd: UpsertDomainCmd) -> AppResult<i64> {
        scope(auth, cmd.tenant_id)?;
        if !platform(auth) && cmd.aggregate_domain_id.as_deref().is_some_and(|id| !id.is_empty()) {
            return Err(AppError::Forbidden("仅平台管理员可绑定聚合域名".into()));
        }
        let result = sqlx::query("INSERT INTO `dnsr1_domain` (`aggregate_domain_id`,`domain_name`,`provider_code`,`provider_type`,`filing_number`,`filing_type`,`base_points`,`require_real_name`,`shared`,`blocked_prefixes`,`group_id`,`hidden_status`,`tag`,`price_mode`,`discount_template_id`,`status`,`sort_order`,`tenant_id`) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(cmd.aggregate_domain_id).bind(cmd.domain_name).bind(cmd.provider_code).bind(cmd.provider_type)
            .bind(cmd.filing_number).bind(cmd.filing_type).bind(cmd.base_points).bind(cmd.require_real_name)
            .bind(cmd.shared).bind(cmd.blocked_prefixes).bind(cmd.group_id).bind(cmd.hidden_status)
            .bind(cmd.tag).bind(cmd.price_mode).bind(cmd.discount_template_id).bind(cmd.status)
            .bind(cmd.sort_order).bind(cmd.tenant_id)
            .execute(&self.pool).await.map_err(db)?;
        Ok(result.last_insert_id() as i64)
    }

    async fn update_domain(&self, auth: &AuthContext, cmd: UpsertDomainCmd) -> AppResult<()> {
        scope(auth, cmd.tenant_id)?;
        if !platform(auth) && cmd.aggregate_domain_id.as_deref().is_some_and(|id| !id.is_empty()) {
            return Err(AppError::Forbidden("仅平台管理员可绑定聚合域名".into()));
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        if !platform(auth) {
            let current: Option<String> = sqlx::query_scalar("SELECT `aggregate_domain_id` FROM `dnsr1_domain`
                WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0' FOR UPDATE")
                .bind(required(cmd.id)?).bind(cmd.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
            if current != cmd.aggregate_domain_id {
                return Err(AppError::Forbidden("仅平台管理员可修改聚合域名绑定".into()));
            }
        }
        let result = sqlx::query("UPDATE `dnsr1_domain` SET `aggregate_domain_id`=?,`domain_name`=?,`provider_code`=?,`provider_type`=?,`filing_number`=?,`filing_type`=?,`base_points`=?,`require_real_name`=?,`shared`=?,`blocked_prefixes`=?,`group_id`=?,`hidden_status`=?,`tag`=?,`price_mode`=?,`discount_template_id`=?,`status`=?,`sort_order`=? WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0'")
            .bind(cmd.aggregate_domain_id).bind(cmd.domain_name).bind(cmd.provider_code).bind(cmd.provider_type)
            .bind(cmd.filing_number).bind(cmd.filing_type).bind(cmd.base_points).bind(cmd.require_real_name)
            .bind(cmd.shared).bind(cmd.blocked_prefixes).bind(cmd.group_id).bind(cmd.hidden_status)
            .bind(cmd.tag).bind(cmd.price_mode).bind(cmd.discount_template_id).bind(cmd.status)
            .bind(cmd.sort_order).bind(required(cmd.id)?).bind(cmd.tenant_id)
            .execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        if result.rows_affected() == 0 { return Err(db(sqlx::Error::RowNotFound)) }
        Ok(())
    }

    async fn delete_domain(&self, auth: &AuthContext, domain_id: i64) -> AppResult<u64> {
        Ok(sqlx::query("UPDATE `dnsr1_domain` SET `del_flag`='2' WHERE `id`=? AND `del_flag`='0' AND (? OR `tenant_id`=?)")
            .bind(domain_id).bind(platform(auth)).bind(auth.tenant_id).execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn list_discount_templates(&self, auth: &AuthContext, query: &DiscountTemplateQuery, page: &PageQuery) -> AppResult<(Vec<DiscountTemplateRecord>, u64)> {
        let mut s = Select::new("p.*", "FROM `dnsr1_discount_template` p WHERE p.`del_flag`='0'");
        s.tenant(auth.admin_scope(), "p.`tenant_id`=?");
        s.text("p.`template_name` LIKE CONCAT('%',?,'%')", query.template_name.as_deref());
        s.text("p.`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "p.`sort_order`,p.`id`", &[]).await
    }

    async fn create_discount_template(&self, auth: &AuthContext, cmd: UpsertDiscountTemplateCmd) -> AppResult<i64> {
        scope(auth, cmd.tenant_id)?;
        let result = sqlx::query("INSERT INTO `dnsr1_discount_template` (`template_name`,`activity_name`,`monthly_rate`,`quarterly_rate`,`semiannual_rate`,`yearly_rate`,`status`,`sort_order`,`tenant_id`,`create_by`) VALUES (?,?,?,?,?,?,?,?,?,?)")
            .bind(cmd.template_name).bind(cmd.activity_name).bind(cmd.monthly_rate).bind(cmd.quarterly_rate)
            .bind(cmd.semiannual_rate).bind(cmd.yearly_rate).bind(cmd.status).bind(cmd.sort_order)
            .bind(cmd.tenant_id).bind(cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        Ok(result.last_insert_id() as i64)
    }

    async fn update_discount_template(&self, auth: &AuthContext, cmd: UpsertDiscountTemplateCmd) -> AppResult<()> {
        scope(auth, cmd.tenant_id)?;
        let result = sqlx::query("UPDATE `dnsr1_discount_template` SET `template_name`=?,`activity_name`=?,`monthly_rate`=?,`quarterly_rate`=?,`semiannual_rate`=?,`yearly_rate`=?,`status`=?,`sort_order`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0'")
            .bind(cmd.template_name).bind(cmd.activity_name).bind(cmd.monthly_rate).bind(cmd.quarterly_rate)
            .bind(cmd.semiannual_rate).bind(cmd.yearly_rate).bind(cmd.status).bind(cmd.sort_order)
            .bind(cmd.operator).bind(required(cmd.id)?).bind(cmd.tenant_id)
            .execute(&self.pool).await.map_err(db)?;
        if result.rows_affected() == 0 { return Err(db(sqlx::Error::RowNotFound)) }
        Ok(())
    }

    async fn delete_discount_template(&self, auth: &AuthContext, id: i64) -> AppResult<u64> {
        Ok(sqlx::query("UPDATE `dnsr1_discount_template` SET `del_flag`='2' WHERE `id`=? AND `del_flag`='0' AND (? OR `tenant_id`=?)")
            .bind(id).bind(platform(auth)).bind(auth.tenant_id).execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn list_admin_plans(&self, auth: &AuthContext, query: &DomainPlanQuery, page: &PageQuery) -> AppResult<(Vec<DomainPlanRecord>, u64)> {
        let mut s = plans(auth);
        if let Some(id) = query.domain_id { s.number("p.`domain_id`=?", id); }
        s.text("p.`plan_name` LIKE CONCAT('%',?,'%')", query.plan_name.as_deref());
        s.text("p.`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "p.`sort_order`,p.`id`", &[]).await
    }

    async fn create_plan(&self, auth: &AuthContext, cmd: UpsertDomainPlanCmd) -> AppResult<i64> {
        scope(auth, cmd.tenant_id)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("SELECT `id` FROM `dnsr1_domain` WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0' FOR UPDATE")
            .bind(cmd.domain_id).bind(cmd.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
        let result = sqlx::query("INSERT INTO `dnsr1_domain_plan` (`domain_id`,`plan_name`,`days`,`lowest_points`,`sold_points`,`renewal_points`,`merchant_points`,`status`,`sort_order`,`tenant_id`) VALUES (?,?,?,?,?,?,?,?,?,?)")
            .bind(cmd.domain_id).bind(cmd.plan_name).bind(cmd.days).bind(cmd.lowest_points)
            .bind(cmd.sold_points).bind(cmd.renewal_points).bind(cmd.merchant_points).bind(cmd.status)
            .bind(cmd.sort_order).bind(cmd.tenant_id)
            .execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(result.last_insert_id() as i64)
    }

    async fn update_plan(&self, auth: &AuthContext, cmd: UpsertDomainPlanCmd) -> AppResult<()> {
        scope(auth, cmd.tenant_id)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("SELECT `id` FROM `dnsr1_domain` WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0' FOR UPDATE")
            .bind(cmd.domain_id).bind(cmd.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
        let result = sqlx::query("UPDATE `dnsr1_domain_plan` SET `domain_id`=?,`plan_name`=?,`days`=?,`lowest_points`=?,`sold_points`=?,`renewal_points`=?,`merchant_points`=?,`status`=?,`sort_order`=? WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0'")
            .bind(cmd.domain_id).bind(cmd.plan_name).bind(cmd.days).bind(cmd.lowest_points)
            .bind(cmd.sold_points).bind(cmd.renewal_points).bind(cmd.merchant_points).bind(cmd.status)
            .bind(cmd.sort_order).bind(required(cmd.id)?).bind(cmd.tenant_id)
            .execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        if result.rows_affected() == 0 { return Err(db(sqlx::Error::RowNotFound)) }
        Ok(())
    }

    async fn delete_plan(&self, auth: &AuthContext, plan_id: i64) -> AppResult<u64> {
        Ok(sqlx::query("UPDATE `dnsr1_domain_plan` SET `del_flag`='2' WHERE `id`=? AND `del_flag`='0' AND (? OR `tenant_id`=?)")
            .bind(plan_id).bind(platform(auth)).bind(auth.tenant_id).execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn get_domain_by_id(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Option<DomainRecord>> {
        let mut s = Select::new("d.*", "FROM `dnsr1_domain` d WHERE d.`del_flag`='0'");
        s.number("d.`id`=?", domain_id);
        s.tenant(auth.admin_scope(), "d.`tenant_id`=?");
        s.one(&self.pool).await
    }

    async fn get_visible_domain_for_user(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Option<DomainRecord>> {
        let mut s = Select::new("d.*", "FROM `dnsr1_domain` d WHERE d.`del_flag`='0'");
        s.number("d.`id`=?", domain_id);
        available(&mut s, auth);
        s.one(&self.pool).await
    }

    async fn get_plan_by_id(&self, auth: &AuthContext, plan_id: i64) -> AppResult<Option<DomainPlanRecord>> {
        let mut s = plans(auth);
        s.number("p.`id`=?", plan_id);
        s.one(&self.pool).await
    }

    async fn batch_update_domains(&self, auth: &AuthContext, cmd: BatchUpdateDomainCmd) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let mut count = 0;
        let mut ids = cmd.ids;
        ids.sort_unstable();
        ids.dedup();
        for id in ids {
            count += sqlx::query("UPDATE `dnsr1_domain` SET `status`=COALESCE(?,`status`),
                `hidden_status`=COALESCE(?,`hidden_status`),`require_real_name`=COALESCE(?,`require_real_name`),
                `shared`=COALESCE(?,`shared`),`group_id`=IF(?,?,`group_id`),`base_points`=COALESCE(?,`base_points`),
                `blocked_prefixes`=COALESCE(?,`blocked_prefixes`),`tag`=IF(?,?,`tag`),
                `price_mode`=COALESCE(?,`price_mode`),`discount_template_id`=IF(?,?,`discount_template_id`)
                WHERE `id`=? AND `del_flag`='0' AND (? OR `tenant_id`=?)")
                .bind(&cmd.status).bind(cmd.hidden_status).bind(cmd.require_real_name).bind(cmd.shared)
                .bind(cmd.group_id.is_some()).bind(cmd.group_id.flatten()).bind(cmd.base_points)
                .bind(&cmd.blocked_prefixes).bind(cmd.tag.is_some()).bind(cmd.tag.as_ref().and_then(|v| v.as_deref()))
                .bind(&cmd.price_mode).bind(cmd.discount_template_id.is_some()).bind(cmd.discount_template_id.flatten())
                .bind(id).bind(platform(auth)).bind(auth.tenant_id).execute(&mut *tx).await.map_err(db)?.rows_affected();
        }
        tx.commit().await.map_err(db)?;
        Ok(count)
    }

    async fn upsert_aggregate_domains(&self, auth: &AuthContext, domains: &[AggregateDnsDomain]) -> AppResult<u64> {
        if !platform(auth) { return Err(AppError::Forbidden("仅平台管理员可同步聚合域名".into())) }
        let mut tx = self.pool.begin().await.map_err(db)?;
        for d in domains {
            let previous: Option<Option<String>> = sqlx::query_scalar("SELECT aggregate_domain_id FROM dnsr1_domain WHERE tenant_id=? AND domain_name=? FOR UPDATE")
                .bind(auth.tenant_id).bind(&d.name).fetch_optional(&mut *tx).await.map_err(db)?;
            if previous.flatten().is_some_and(|v| !v.is_empty() && v!=d.id) {
                return Err(AppError::Conflict("同名域名已绑定其他来源，请取消勾选后重试".into()));
            }
            sqlx::query("INSERT INTO `dnsr1_domain` (`tenant_id`,`domain_name`,`aggregate_domain_id`,`provider_code`,`provider_type`)
                VALUES (?,?,?,?,?) ON DUPLICATE KEY UPDATE `aggregate_domain_id`=VALUES(`aggregate_domain_id`),
                `provider_code`=VALUES(`provider_code`),`provider_type`=VALUES(`provider_type`)")
                .bind(auth.tenant_id).bind(&d.name).bind(&d.id).bind(&d.provider_code).bind(&d.provider_type)
                .execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        Ok(domains.len() as u64)
    }

    async fn list_public_domains(&self, query: &PublicDomainsQuery) -> AppResult<PublicDomainsPayload> {
        const FROM: &str = "FROM `dnsr1_domain` WHERE `del_flag`='0' AND `status`='0' AND `hidden_status`=0 AND `shared`=1";
        const SITE: &str = "EXISTS (SELECT 1 FROM dnsr1_seo_site x WHERE x.id=?
            AND x.tenant_id=dnsr1_domain.tenant_id AND x.status='0' AND x.del_flag='0'
            AND (x.domain_mode='INHERIT' OR EXISTS (SELECT 1 FROM dnsr1_seo_site_domain sd
            WHERE sd.site_id=x.id AND sd.domain_id=dnsr1_domain.id)))";
        let group_type = query.group_type.clone().unwrap_or_else(|| "all".into());
        let sort_by = query.sort_by.clone().unwrap_or_else(|| "default".into());
        let mut s = Select::new("`id`,`domain_name`,`filing_number`,`filing_type`,`base_points`,`require_real_name`,`tag`,`price_mode`,`status`,`sort_order`", FROM);
        s.number("tenant_id=?", query.tenant_id);
        if let Some(id) = query.site_id { s.number(SITE, id); }
        s.text("`domain_name` LIKE CONCAT('%',?,'%')", query.keyword.as_deref());
        match group_type.as_str() {
            "all" | "" => {}
            "filed" => s.and("COALESCE(`filing_number`,'')<>''"),
            "unfiled" => s.and("COALESCE(`filing_number`,'')=''"),
            "free" => s.and("`base_points`=0"),
            "paid" => s.and("`base_points`>0"),
            other => s.text("`filing_type`=?", Some(other)),
        }
        let order = match sort_by.as_str() {
            "priceAsc" | "pointsAsc" => "`base_points`,`id`",
            "priceDesc" | "pointsDesc" => "`base_points` DESC,`id`",
            "newest" => "`id` DESC",
            _ => "`sort_order`,`id`",
        };
        let page = PageQuery { page_num: query.page_num.unwrap_or(1), page_size: query.page_size.unwrap_or(10), ..Default::default() };
        let (rows, total) = s.page(&self.pool, &page, order, &[]).await?;
        let sql = format!("SELECT CAST(COUNT(*) AS UNSIGNED), CAST(COUNT(NULLIF(`filing_number`, '')) AS UNSIGNED),
            CAST(COUNT(IF(`base_points`=0,1,NULL)) AS UNSIGNED) {FROM} AND tenant_id=? AND (? IS NULL OR {SITE}) AND `domain_name` LIKE CONCAT('%',?,'%')");
        let (all, filed, free): (u64,u64,u64) = sqlx::query_as(&sql).bind(query.tenant_id).bind(query.site_id).bind(query.site_id).bind(query.keyword.as_deref().unwrap_or(""))
            .fetch_one(&self.pool).await.map_err(db)?;
        let group_counts = serde_json::json!({"all": all, "filed": filed, "unfiled": all-filed, "free": free, "paid": all-free});
        Ok(PublicDomainsPayload { group_type, sort_by, total, group_counts, rows })
    }

    async fn count_user_active_records(&self, user_id: i64, tenant_id: i64) -> AppResult<u64> {
        sqlx::query_scalar("SELECT CAST(COUNT(*) AS UNSIGNED) FROM `dnsr1_dns_record`
            WHERE `user_id`=? AND `tenant_id`=? AND `del_flag`='0'")
            .bind(user_id).bind(tenant_id).fetch_one(&self.pool).await.map_err(db)
    }

    async fn create_dns_record(&self, auth: &AuthContext, cmd: CreateDnsRecordCmd) -> AppResult<DnsRecordItem> {
        check_owner(auth, auth.is_admin() || auth.has_permission("dnsr1:domain:record:add"), cmd.target_user_id, cmd.tenant_id)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let (require_real, prefixes, hidden_status, group_id): (bool, Option<String>, i32, Option<i64>) = sqlx::query_as(
            "SELECT `require_real_name`,`blocked_prefixes`,`hidden_status`,`group_id` FROM `dnsr1_domain`
             WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0' AND (? OR `status`='0') LOCK IN SHARE MODE")
            .bind(cmd.domain_id).bind(cmd.tenant_id).bind(!cmd.check_member_limits)
            .fetch_one(&mut *tx).await.map_err(db)?;
        let mut amount = cmd.charge_points;
        let mut expiry = cmd.expire_time.map(|v| v.naive_utc());
        if cmd.check_member_limits {
            if blocked(&cmd.host_record, prefixes.as_deref()) {
                return Err(AppError::Forbidden("该前缀不可用".into()));
            }
            let rate = member_rate(
                &mut tx, cmd.target_user_id, cmd.tenant_id, require_real, true,
                Some((hidden_status, group_id)),
            ).await?;
            if let Some(pid) = cmd.plan_id {
                let (days, base, floor) = locked_plan(&mut tx, pid, cmd.domain_id, cmd.tenant_id, false).await?;
                amount = plan_price(base, floor, rate)?;
                expiry = Some(sqlx::query_scalar("SELECT TIMESTAMPADD(DAY,?,UTC_TIMESTAMP(6))")
                    .bind(days).fetch_one(&mut *tx).await.map_err(db)?);
            }
        } else {
            sqlx::query("SELECT `user_id` FROM `dnsr1_user_profile` WHERE `user_id`=? AND `tenant_id`=? FOR UPDATE")
                .bind(cmd.target_user_id).bind(cmd.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
        }
        let ledger = debit(&mut tx, cmd.target_user_id, cmd.tenant_id, &cmd.record_no, Charge {
            amount, ledger: cmd.ledger_no, key: cmd.idempotency_key,
            business: "DNS_CREATE", operator: &cmd.operator,
        }).await?;
        let id = sqlx::query("INSERT INTO `dnsr1_dns_record` (`user_id`,`tenant_id`,`domain_id`,`plan_id`,`record_no`,
            `host_record`,`fqdn`,`active_fqdn`,`main_domain`,`provider_type`,`record_type`,`record_line`,`record_value`,`ttl`,`expire_time`,`tag`,`sync_status`)
            VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(cmd.target_user_id).bind(cmd.tenant_id).bind(cmd.domain_id).bind(cmd.plan_id).bind(cmd.record_no)
            .bind(cmd.host_record).bind(&cmd.fqdn).bind(&cmd.fqdn).bind(cmd.main_domain).bind(cmd.provider_type).bind(cmd.record_type)
            .bind(cmd.record_line).bind(cmd.record_value).bind(cmd.ttl).bind(expiry).bind(cmd.tag)
            .bind(if cmd.enqueue_sync { RECORD_SYNC_QUEUED } else { RECORD_SYNC_LOCAL_ONLY })
            .execute(&mut *tx).await.map_err(record_error)?.last_insert_id() as i64;
        let item = finish(&mut tx, id, SYNC_OP_CREATE, &cmd.operator, cmd.enqueue_sync, false, ledger).await?;
        tx.commit().await.map_err(db)?;
        Ok(item)
    }

    async fn update_dns_record(&self, auth: &AuthContext, cmd: UpdateDnsRecordCmd) -> AppResult<DnsRecordItem> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = locked(&mut tx, auth, cmd.record_id, cmd.is_admin_override, false).await?;
        check_edit(&mut tx, &r, cmd.is_admin_override).await?;
        let amount = edit_cost(&mut tx, &r, &cmd).await?;
        let ledger = debit(&mut tx, r.user_id, r.tenant_id, &r.record_no, Charge {
            amount, ledger: cmd.ledger_no, key: cmd.idempotency_key,
            business: "DNS_EDIT", operator: &cmd.operator,
        }).await?;
        let status = cmd.status.unwrap_or(r.status);
        let next_sync = if r.aggregate_record_id.is_none()
            && r.sync_status == RECORD_SYNC_CREATING
            && r.fqdn.eq_ignore_ascii_case(&cmd.fqdn)
        {
            RECORD_SYNC_CREATING
        } else {
            RECORD_SYNC_QUEUED
        };
        sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`host_record`=?,`fqdn`=?,`active_fqdn`=?,`record_type`=?,`record_line`=?,
            `record_value`=?,`ttl`=?,`tag`=?,`status`=?,`expire_time`=?,`pause_reason`=IF(?=1,`pause_reason`,NULL),
            `sync_status`=?,`sync_error`=NULL,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(cmd.host_record).bind(&cmd.fqdn).bind(&cmd.fqdn).bind(cmd.record_type).bind(cmd.record_line).bind(cmd.record_value)
            .bind(cmd.ttl).bind(cmd.tag).bind(status).bind(cmd.expire_time.unwrap_or(r.expire_time).map(|v| v.naive_utc()))
            .bind(status).bind(next_sync).bind(r.id).execute(&mut *tx).await.map_err(record_error)?;
        let item = finish(&mut tx, r.id, SYNC_OP_UPDATE, &cmd.operator, true, r.status == 1, ledger).await?;
        tx.commit().await.map_err(db)?;
        Ok(item)
    }

    async fn renew_dns_record(&self, auth: &AuthContext, cmd: RenewDnsRecordCmd) -> AppResult<DnsRecordItem> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = locked(&mut tx, auth, cmd.record_id, false, false).await?;
        check_pending(&r)?;
        // A locking read follows the record lock, so it sees a prior renewal
        // even at REPEATABLE READ. This also protects free plans without a debit.
        let request = match cmd.idempotency_key.as_deref() {
            Some(k) if !k.trim().is_empty() && k.len()<=128 => {
                use sha2::{Digest, Sha256};
                Some(hex::encode(Sha256::digest(k.as_bytes())))
            }
            Some(_) => return Err(AppError::BadRequest("幂等键无效".into())),
            None => None,
        };
        let duplicate = sqlx::query("SELECT id FROM dnsr1_dns_operation_log
            WHERE record_id=? AND operation='RENEW' AND success=1
            AND ((? IS NULL AND create_time>=UTC_TIMESTAMP(6)-INTERVAL 60 SECOND)
                 OR request_payload=?) LIMIT 1 LOCK IN SHARE MODE")
            .bind(r.id).bind(&request).bind(&request).fetch_optional(&mut *tx).await.map_err(db)?;
        if duplicate.is_some() {
            return Err(AppError::Conflict("重复续费，请核对有效期或使用新的幂等键".into()));
        }
        let (days, base, floor) = locked_plan(&mut tx, cmd.plan_id, r.domain_id, r.tenant_id, true).await?;
        let (require_real, hidden_status, group_id): (bool, i32, Option<i64>) = sqlx::query_as(
            "SELECT `require_real_name`,`hidden_status`,`group_id` FROM `dnsr1_domain`
            WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0' AND `status`='0' LOCK IN SHARE MODE")
            .bind(r.domain_id).bind(r.tenant_id).fetch_optional(&mut *tx).await.map_err(db)?
            .ok_or_else(|| AppError::BadRequest("域名已停用或不可用，无法续费".into()))?;
        let rate = member_rate(
            &mut tx, r.user_id, r.tenant_id, require_real, false,
            Some((hidden_status, group_id)),
        ).await?;
        let ledger = debit(&mut tx, r.user_id, r.tenant_id, &r.record_no, Charge {
            amount: plan_price(base, floor, rate)?, ledger: cmd.ledger_no, key: cmd.idempotency_key,
            business: "DNS_RENEW", operator: &cmd.operator,
        }).await?;
        let next_sync = if r.aggregate_record_id.is_none() && r.sync_status == RECORD_SYNC_CREATING {
            RECORD_SYNC_CREATING
        } else {
            RECORD_SYNC_QUEUED
        };
        sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`plan_id`=?,`expire_time`=TIMESTAMPADD(DAY,?,
            GREATEST(COALESCE(`expire_time`,UTC_TIMESTAMP(6)),UTC_TIMESTAMP(6))),`pause_reason`=IF(`status`=2,NULL,`pause_reason`),
            `status`=IF(`status`=2,0,`status`),`sync_status`=?,`sync_error`=NULL,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(cmd.plan_id).bind(days).bind(next_sync).bind(r.id).execute(&mut *tx).await.map_err(db)?;
        let op = if r.status == 2 { SYNC_OP_RESUME } else { SYNC_OP_UPDATE };
        let item = record(&mut tx, r.id, false).await?.ok_or_else(|| db(sqlx::Error::RowNotFound))?;
        // Paid renewal always resets any prior pause window so queued 72h cleanups cannot delete the renewed record.
        maintain_window(&mut tx, &item, false).await?;
        let task = enqueue(&mut tx, &item, op, None, &cmd.operator).await?;
        if let Some(ledger) = ledger {
            crate::reconciliation::link(&mut tx, &item, task, ledger).await?;
        }
        log(&mut tx, &item, "RENEW", &cmd.operator, true, None, request.as_deref()).await?;
        tx.commit().await.map_err(db)?;
        Ok(item)
    }

    async fn pause_dns_record(&self, auth: &AuthContext, cmd: PauseDnsRecordCmd) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = locked(&mut tx, auth, cmd.record_id, cmd.is_admin, false).await?;
        check_edit(&mut tx, &r, cmd.is_admin).await?;
        let next_sync = if r.aggregate_record_id.is_none() && r.sync_status == RECORD_SYNC_CREATING {
            RECORD_SYNC_CREATING
        } else {
            RECORD_SYNC_QUEUED
        };
        sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`status`=1,`pause_reason`= ?,`sync_status`=?,
            `sync_error`=NULL,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(&cmd.reason).bind(next_sync).bind(r.id).execute(&mut *tx).await.map_err(db)?;
        let was_paused = r.status == RECORD_STATUS_PAUSED;
        let r = DnsRecordItem { status: RECORD_STATUS_PAUSED, record_version: r.record_version + 1, ..r };
        maintain_window(&mut tx, &r, was_paused).await?;
        enqueue(&mut tx, &r, SYNC_OP_PAUSE, None, &cmd.operator).await?;
        log(&mut tx, &r, SYNC_OP_PAUSE, &cmd.operator, true, cmd.reason.as_deref(), None).await?;
        tx.commit().await.map_err(db)?;
        Ok(1)
    }

    async fn resume_dns_record(&self, auth: &AuthContext, cmd: ResumeDnsRecordCmd) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = locked(&mut tx, auth, cmd.record_id, cmd.is_admin, false).await?;
        check_edit(&mut tx, &r, false).await?;
        let next_sync = if r.aggregate_record_id.is_none() && r.sync_status == RECORD_SYNC_CREATING {
            RECORD_SYNC_CREATING
        } else {
            RECORD_SYNC_QUEUED
        };
        sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`status`=0,`pause_reason`=NULL,`sync_status`=?,
            `sync_error`=NULL,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(next_sync).bind(r.id).execute(&mut *tx).await.map_err(db)?;
        clear_window(&mut tx, r.id).await?;
        let r = DnsRecordItem { record_version: r.record_version + 1, ..r };
        enqueue(&mut tx, &r, SYNC_OP_RESUME, None, &cmd.operator).await?;
        log(&mut tx, &r, SYNC_OP_RESUME, &cmd.operator, true, cmd.business_remark.as_deref(), None).await?;
        tx.commit().await.map_err(db)?;
        Ok(1)
    }

    async fn delete_dns_record(&self, auth: &AuthContext, record_id: i64, is_admin: bool, operator: &str) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = locked(&mut tx, auth, record_id, is_admin, false).await?;
        if r.pending_delete_task_id.is_some() { return Ok(1) }
        let r = DnsRecordItem { record_version: r.record_version + 1, ..r };
        let task = enqueue(&mut tx, &r, SYNC_OP_DELETE, None, operator).await?;
        sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`pending_delete_task_id`=?,`sync_status`='QUEUED',
            `update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(task).bind(r.id).execute(&mut *tx).await.map_err(db)?;
        clear_window(&mut tx, r.id).await?;
        log(&mut tx, &r, SYNC_OP_DELETE, operator, true, None, None).await?;
        tx.commit().await.map_err(db)?;
        Ok(1)
    }

    async fn soft_delete_dns_record(&self, auth: &AuthContext, record_id: i64, operator: &str) -> AppResult<u64> {
        if !auth.is_admin() { return Err(AppError::Forbidden("仅管理员可操作".into())) }
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = locked(&mut tx, auth, record_id, true, false).await?;
        if r.aggregate_record_id.as_deref().is_some_and(|id| !id.trim().is_empty()) {
            return Err(AppError::Conflict("记录已绑定上游解析，请先删除上游解析后再归档".into()));
        }
        if r.pending_delete_task_id.is_some() {
            return Err(AppError::Conflict("记录正在删除中，无法直接归档".into()));
        }
        let busy = sqlx::query("SELECT `id` FROM `dnsr1_dns_sync_task`
            WHERE `record_id`=? AND `status` IN ('PENDING','RUNNING','FAILED') LIMIT 1 FOR UPDATE")
            .bind(r.id).fetch_optional(&mut *tx).await.map_err(db)?;
        if busy.is_some() {
            return Err(AppError::Conflict("记录存在未完成的同步任务，无法直接归档".into()));
        }
        clear_window(&mut tx, r.id).await?;
        sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`del_flag`='2',`active_fqdn`=NULL,
            `pending_delete_task_id`=NULL,`sync_status`='LOCAL_ONLY',`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(r.id).execute(&mut *tx).await.map_err(db)?;
        log(&mut tx, &r, "SOFT_DELETE", operator, true, None, None).await?;
        tx.commit().await.map_err(db)?;
        Ok(1)
    }

    async fn enqueue_manual_sync(&self, auth: &AuthContext, record_id: i64, deleted_cleanup: bool, operator: &str) -> AppResult<u64> {
        if !auth.is_admin() { return Err(AppError::Forbidden("仅管理员可操作".into())) }
        let mut tx = self.pool.begin().await.map_err(db)?;
        let r = locked(&mut tx, auth, record_id, true, deleted_cleanup).await?;
        if let Some(task) = r.pending_delete_task_id {
            // Reconcile only a terminal task. Never release a live upstream reservation.
            let terminal = sqlx::query("SELECT `id` FROM `dnsr1_dns_sync_task` WHERE `id`=? AND `record_id`=?
                AND `status` IN ('DEAD','SUCCESS') FOR UPDATE")
                .bind(task).bind(r.id).fetch_optional(&mut *tx).await.map_err(db)?;
            if terminal.is_none() { check_pending(&r)?; }
        }
        let r = DnsRecordItem { record_version: r.record_version + 1, ..r };
        let payload = deleted_cleanup.then(|| identity(&r, None));
        let op = if deleted_cleanup { SYNC_OP_DELETED_CLEANUP } else { SYNC_OP_FORCE_REPAIR };
        let task = enqueue(&mut tx, &r, op, payload.as_deref(), operator).await?;
        // An archived cleanup retry inherits the previous reservation without releasing it.
        let pending = r.pending_delete_task_id.filter(|_| deleted_cleanup).map(|_| task);
        let next_sync = if !deleted_cleanup && r.aggregate_record_id.is_none() && r.sync_status == RECORD_SYNC_CREATING {
            RECORD_SYNC_CREATING
        } else {
            RECORD_SYNC_QUEUED
        };
        sqlx::query("UPDATE `dnsr1_dns_record` SET `record_version`=`record_version`+1,`pending_delete_task_id`=?,
            `sync_status`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(pending).bind(next_sync).bind(r.id).execute(&mut *tx).await.map_err(db)?;
        log(&mut tx, &r, op, operator, true, None, payload.as_deref()).await?;
        tx.commit().await.map_err(db)?;
        Ok(1)
    }

    async fn get_latest_pause_reason(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<String>> {
        sqlx::query_scalar::<_, Option<String>>("SELECT COALESCE(r.`pause_reason`,(SELECT l.`message`
            FROM `dnsr1_dns_operation_log` l WHERE l.`record_id`=r.`id` AND l.`record_no`=r.`record_no`
            AND l.`operation`='PAUSE' AND l.`success`=1 ORDER BY l.`id` DESC LIMIT 1))
            FROM `dnsr1_dns_record` r WHERE r.`id`=? AND r.`del_flag`='0'
            AND (? OR (`tenant_id`=? AND (? OR `user_id`=?)))")
            .bind(record_id).bind(platform(auth)).bind(auth.tenant_id).bind(auth.is_admin()).bind(auth.user_id)
            .fetch_optional(&self.pool).await.map(|v| v.flatten()).map_err(db)
    }
}

fn plans(auth: &AuthContext) -> Select {
    let mut s = Select::new("p.*,d.`domain_name`", "FROM `dnsr1_domain_plan` p JOIN `dnsr1_domain` d
        ON d.`id`=p.`domain_id` AND d.`tenant_id`=p.`tenant_id` WHERE p.`del_flag`='0' AND d.`del_flag`='0'");
    s.tenant(auth.admin_scope(), "p.`tenant_id`=?");
    s
}
