use crate::{bad, denied, missing, require, required, tenant, validator::*};
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use rustdns_core::{AppError, AppResult, AuthContext, TenantScope, PageQuery, adapters::*, dns_models::*, models::*, repos::*};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

pub struct DnsService {
    read: Arc<dyn DnsReadRepo>,
    write: Arc<dyn DnsWriteRepo>,
    system: Arc<dyn SystemRepo>,
    aggregate: Arc<dyn AggregateDnsClient>,
}

fn points(v: Decimal) -> AppResult<Decimal> {
    (v >= Decimal::ZERO).then_some(v).ok_or_else(bad)
}

fn status(s: Option<String>) -> AppResult<String> {
    let v = s.unwrap_or_else(|| "0".into());
    matches!(v.as_str(), "0" | "1").then_some(v).ok_or_else(bad)
}

fn price(base: Decimal, floor: Decimal, rate: Decimal) -> AppResult<Decimal> {
    let base = points(base)?;
    let discounted = if rate > Decimal::ZERO && rate <= Decimal::ONE {
        base.checked_mul(rate).ok_or_else(bad)?
    } else { base };
    Ok(round_points(discounted.max(floor)))
}

fn ensure_mutable(r: &DnsRecordItem, check_expiry: bool) -> AppResult<()> {
    if r.pending_delete_task_id.is_some() {
        return Err(AppError::Conflict("记录正在删除中，无法修改".into()));
    }
    if check_expiry && (r.status == RECORD_STATUS_EXPIRED || r.expire_time.is_some_and(|t| t <= Utc::now())) {
        return Err(AppError::BadRequest("记录已过期，请先续费".into()));
    }
    Ok(())
}

fn ledger(cost: Decimal) -> Option<String> {
    (cost > Decimal::ZERO).then(|| format!("LDG{}", Uuid::new_v4().simple()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordTypeInput {
    pub id: Option<i64>,
    pub type_code: String,
    pub type_name: String,
    #[serde(default)] pub status: Option<String>,
    #[serde(default)] pub sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainInput {
    pub id: Option<i64>,
    pub aggregate_domain_id: Option<String>,
    pub domain_name: String,
    pub provider_code: String,
    pub provider_type: Option<String>,
    pub filing_number: Option<String>,
    pub filing_type: Option<String>,
    #[serde(default)] pub base_points: Decimal,
    #[serde(default)] pub require_real_name: bool,
    #[serde(default)] pub shared: bool,
    pub blocked_prefixes: Option<String>,
    pub group_id: Option<i64>,
    #[serde(default)] pub hidden_status: i32,
    pub tag: Option<String>,
    pub price_mode: String,
    pub discount_template_id: Option<i64>,
    pub tenant_id: Option<i64>,
    #[serde(default)] pub status: Option<String>,
    #[serde(default)] pub sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainPlanInput {
    pub id: Option<i64>,
    pub domain_id: i64,
    pub plan_name: String,
    #[serde(default)] pub days: i32,
    #[serde(default)] pub lowest_points: Decimal,
    #[serde(default)] pub sold_points: Decimal,
    #[serde(default)] pub renewal_points: Decimal,
    #[serde(default)] pub merchant_points: Decimal,
    pub tenant_id: Option<i64>,
    #[serde(default)] pub status: Option<String>,
    #[serde(default)] pub sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainTagInput {
    pub id: Option<i64>,
    pub tag_code: String,
    pub tag_name: String,
    pub tag_type: String,
    #[serde(default)] pub status: Option<String>,
    #[serde(default)] pub sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscountTemplateInput {
    pub id: Option<i64>,
    pub template_name: String,
    pub activity_name: Option<String>,
    #[serde(default)] pub monthly_rate: Decimal,
    #[serde(default)] pub quarterly_rate: Decimal,
    #[serde(default)] pub semiannual_rate: Decimal,
    #[serde(default)] pub yearly_rate: Decimal,
    pub tenant_id: Option<i64>,
    #[serde(default)] pub status: Option<String>,
    #[serde(default)] pub sort_order: i32,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RecordInput {
    #[serde(alias = "recordId")] pub id: Option<i64>,
    #[serde(alias = "targetUserId")] pub user_id: Option<i64>,
    pub tenant_id: Option<i64>,
    #[serde(alias = "domainNameId")] pub domain_id: Option<i64>,
    #[serde(alias = "monthsId")] pub plan_id: Option<i64>,
    #[serde(alias = "name")] pub host_record: Option<String>,
    #[serde(alias = "type")] pub record_type: Option<String>,
    #[serde(alias = "line")] pub record_line: Option<String>,
    #[serde(alias = "value")] pub record_value: Option<String>,
    pub ttl: Option<i32>,
    pub tag: Option<String>,
    pub status: Option<i32>,
    #[serde(with = "rustdns_core::serde_dt::option")]
    pub expire_time: Option<DateTime<Utc>>,
    pub idempotency_key: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchInput {
    pub ids: Vec<i64>,
    pub status: Option<String>,
    pub hidden_status: Option<i32>,
    pub require_real_name: Option<bool>,
    pub shared: Option<bool>,
    #[serde(default, deserialize_with = "nullable")] pub group_id: Option<Option<i64>>,
    pub base_points: Option<Decimal>,
    pub blocked_prefixes: Option<String>,
    #[serde(default, deserialize_with = "nullable")] pub tag: Option<Option<String>>,
    pub price_mode: Option<String>,
    #[serde(default, deserialize_with = "nullable")] pub discount_template_id: Option<Option<i64>>,
}

fn nullable<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

impl DnsService {
    pub fn new(read: Arc<dyn DnsReadRepo>, write: Arc<dyn DnsWriteRepo>, system: Arc<dyn SystemRepo>,
        aggregate: Arc<dyn AggregateDnsClient>) -> Self {
        Self { read, write, system, aggregate }
    }

    async fn admin_domain(&self, a: &AuthContext, id: i64) -> AppResult<DomainRecord> {
        self.write.get_domain_by_id(a, id).await?.filter(|d| d.id == id && a.can_access_tenant(d.tenant_id)).ok_or_else(missing)
    }

    pub async fn list_record_types_admin(&self, a: &AuthContext, q: &RecordTypeQuery, p: &PageQuery) -> AppResult<(Vec<RecordTypeRecord>, u64)> {
        require(a, "dnsr1:domain:edit")?;
        self.write.list_record_types_admin(q, p).await
    }

    pub async fn save_record_type(&self, a: &AuthContext, x: RecordTypeInput, update: bool) -> AppResult<i64> {
        require(a, "dnsr1:domain:edit")?;
        let id = if update { Some(x.id.filter(|v| *v > 0).ok_or_else(bad)?) } else { None };
        let cmd = UpsertRecordTypeCmd {
            id, operator: a.user_name.clone(),
            type_code: normalize_record_type(&x.type_code)?,
            type_name: required(&x.type_name, 128)?,
            status: status(x.status)?,
            sort_order: x.sort_order,
        };
        if let Some(id) = id {
            self.write.update_record_type(a, cmd).await?;
            Ok(id)
        } else {
            self.write.create_record_type(a, cmd).await
        }
    }

    pub async fn delete_record_type(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        require(a, "dnsr1:domain:edit")?;
        self.write.delete_record_type(a, id).await
    }

    pub async fn save_domain(&self, a: &AuthContext, x: DomainInput, update: bool) -> AppResult<i64> {
        require(a, if update { "dnsr1:domain:edit" } else { "dnsr1:domain:add" })?;
        let id = if update { Some(x.id.filter(|v| *v > 0).ok_or_else(bad)?) } else { None };
        let old = match id { Some(id) => Some(self.admin_domain(a, id).await?), None => None };
        let aggregate_domain_id = x.aggregate_domain_id.filter(|v| !v.trim().is_empty());
        if a.admin_scope() != TenantScope::PlatformAdmin
            && aggregate_domain_id.as_deref() != old.as_ref().and_then(|d| d.aggregate_domain_id.as_deref()) {
            return Err(AppError::Forbidden("仅平台管理员可绑定上游域名".into()));
        }
        let existing = old.map(|d| d.tenant_id);
        let target = tenant(a, x.tenant_id.or(existing))?;
        if existing.is_some_and(|t| t != target) { return Err(denied()); }
        let cmd = UpsertDomainCmd {
            id, operator: a.user_name.clone(),
            aggregate_domain_id,
            domain_name: normalize_domain_name(&x.domain_name)?,
            provider_code: required(&x.provider_code, 128)?,
            provider_type: x.provider_type,
            filing_number: x.filing_number,
            filing_type: x.filing_type,
            base_points: points(x.base_points)?,
            require_real_name: x.require_real_name,
            shared: x.shared,
            blocked_prefixes: x.blocked_prefixes.as_deref().map(normalize_blocked_prefixes).transpose()?,
            group_id: x.group_id,
            hidden_status: x.hidden_status,
            tag: x.tag,
            price_mode: required(&x.price_mode, 128)?,
            discount_template_id: x.discount_template_id,
            tenant_id: target,
            status: status(x.status)?,
            sort_order: x.sort_order,
        };
        if let Some(id) = id {
            self.write.update_domain(a, cmd).await?;
            Ok(id)
        } else {
            self.write.create_domain(a, cmd).await
        }
    }

    pub async fn delete_domain(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        require(a, "dnsr1:domain:remove")?;
        self.write.delete_domain(a, id).await
    }

    pub async fn list_admin_plans(&self, a: &AuthContext, q: &DomainPlanQuery, p: &PageQuery) -> AppResult<(Vec<DomainPlanRecord>, u64)> {
        require(a, "dnsr1:domain:plan:list")?;
        self.write.list_admin_plans(a, q, p).await
    }

    pub async fn save_plan(&self, a: &AuthContext, x: DomainPlanInput, update: bool) -> AppResult<i64> {
        require(a, if update { "dnsr1:domain:plan:edit" } else { "dnsr1:domain:plan:add" })?;
        let id = if update { Some(x.id.filter(|v| *v > 0).ok_or_else(bad)?) } else { None };
        if x.days <= 0 { return Err(bad()); }
        let domain = self.admin_domain(a, x.domain_id).await?;
        if domain.tenant_id != tenant(a, x.tenant_id.or(Some(domain.tenant_id)))? { return Err(denied()); }
        if let Some(id) = id {
            self.write.get_plan_by_id(a, id).await?.filter(|p| p.tenant_id == domain.tenant_id && p.id == id).ok_or_else(missing)?;
        }
        let cmd = UpsertDomainPlanCmd {
            id, operator: a.user_name.clone(),
            domain_id: x.domain_id,
            plan_name: required(&x.plan_name, 128)?,
            days: x.days,
            lowest_points: points(x.lowest_points)?,
            sold_points: points(x.sold_points)?,
            renewal_points: points(x.renewal_points)?,
            merchant_points: points(x.merchant_points)?,
            tenant_id: domain.tenant_id,
            status: status(x.status)?,
            sort_order: x.sort_order,
        };
        if let Some(id) = id {
            self.write.update_plan(a, cmd).await?;
            Ok(id)
        } else {
            self.write.create_plan(a, cmd).await
        }
    }

    pub async fn delete_plan(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        require(a, "dnsr1:domain:plan:remove")?;
        self.write.delete_plan(a, id).await
    }

    pub async fn list_domain_tags(&self, a: &AuthContext, q: &DomainTagQuery, p: &PageQuery) -> AppResult<(Vec<DomainTagRecord>, u64)> {
        require(a, "dnsr1:domain:tag:list")?;
        self.write.list_domain_tags(q, p).await
    }

    pub async fn save_domain_tag(&self, a: &AuthContext, x: DomainTagInput, update: bool) -> AppResult<i64> {
        require(a, if update { "dnsr1:domain:tag:edit" } else { "dnsr1:domain:tag:add" })?;
        let id = if update { Some(x.id.filter(|v| *v > 0).ok_or_else(bad)?) } else { None };
        let cmd = UpsertDomainTagCmd {
            id, operator: a.user_name.clone(),
            tag_code: required(&x.tag_code, 128)?,
            tag_name: required(&x.tag_name, 128)?,
            tag_type: required(&x.tag_type, 128)?,
            status: status(x.status)?,
            sort_order: x.sort_order,
        };
        if let Some(id) = id {
            self.write.update_domain_tag(a, cmd).await?;
            Ok(id)
        } else {
            self.write.create_domain_tag(a, cmd).await
        }
    }

    pub async fn delete_domain_tag(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        require(a, "dnsr1:domain:tag:remove")?;
        self.write.delete_domain_tag(a, id).await
    }

    pub async fn list_discount_templates(&self, a: &AuthContext, q: &DiscountTemplateQuery, p: &PageQuery) -> AppResult<(Vec<DiscountTemplateRecord>, u64)> {
        require(a, "dnsr1:domain:list")?;
        self.write.list_discount_templates(a, q, p).await
    }

    pub async fn save_discount_template(&self, a: &AuthContext, x: DiscountTemplateInput, update: bool) -> AppResult<i64> {
        require(a, "dnsr1:domain:edit")?;
        let id = if update { Some(x.id.filter(|v| *v > 0).ok_or_else(bad)?) } else { None };
        let cmd = UpsertDiscountTemplateCmd {
            id, operator: a.user_name.clone(),
            template_name: required(&x.template_name, 128)?,
            activity_name: x.activity_name,
            monthly_rate: points(x.monthly_rate)?,
            quarterly_rate: points(x.quarterly_rate)?,
            semiannual_rate: points(x.semiannual_rate)?,
            yearly_rate: points(x.yearly_rate)?,
            tenant_id: tenant(a, x.tenant_id)?,
            status: status(x.status)?,
            sort_order: x.sort_order,
        };
        if let Some(id) = id {
            self.write.update_discount_template(a, cmd).await?;
            Ok(id)
        } else {
            self.write.create_discount_template(a, cmd).await
        }
    }

    pub async fn delete_discount_template(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        require(a, "dnsr1:domain:edit")?;
        self.write.delete_discount_template(a, id).await
    }

    pub async fn batch_update_domains(&self, a: &AuthContext, x: BatchInput) -> AppResult<u64> {
        require(a, "dnsr1:domain:edit")?;
        if x.ids.is_empty() || x.ids.iter().any(|v| *v <= 0) { return Err(bad()); }
        self.write.batch_update_domains(a, BatchUpdateDomainCmd {
            ids: x.ids, status: x.status.map(|s| status(Some(s))).transpose()?,
            hidden_status: x.hidden_status, require_real_name: x.require_real_name,
            shared: x.shared, group_id: x.group_id, base_points: x.base_points.map(points).transpose()?,
            blocked_prefixes: x.blocked_prefixes.as_deref().map(normalize_blocked_prefixes).transpose()?,
            tag: x.tag, price_mode: x.price_mode, discount_template_id: x.discount_template_id,
            operator: a.user_name.clone(),
        }).await
    }

    pub async fn list_public_domains(&self, q: &PublicDomainsQuery) -> AppResult<PublicDomainsPayload> {
        self.write.list_public_domains(q).await
    }

    async fn aggregate_page(&self, provider: &str, offset: usize, limit: usize) -> AppResult<Vec<AggregateDnsDomain>> {
        let mut extra = std::collections::BTreeMap::new();
        if provider != "dnsmgr" {
            if !(matches!(provider, "cf"|"ali"|"tx") || provider.starts_with("php:")) || limit != 20 || offset % 20 != 0 || offset > 1000000 {return Err(bad());}
            extra.insert("provider".to_string(),provider.to_owned());
        }
        let mut rows = self.aggregate.list_domains(offset, limit.clamp(1, 500), &extra).await?;
        for row in &mut rows {
            if row.id.is_empty() || row.id.len()>255 || (provider=="dnsmgr" && (row.id.starts_with("rd:") || row.id.starts_with("php:"))) {return Err(bad());}
            row.name = normalize_domain_name(&row.name)?;
            row.raw = serde_json::Value::Null;
        }
        Ok(rows)
    }

    pub async fn list_aggregate_domains(&self, a: &AuthContext, provider: &str, offset: usize, limit: usize) -> AppResult<Vec<AggregateDnsDomain>> {
        if a.impersonator_user_id.is_some() || a.admin_scope() != TenantScope::PlatformAdmin {
            return Err(AppError::Forbidden("仅平台管理员可访问上游聚合 DNS".into()));
        }
        require(a, "dnsr1:domain:list")?;
        self.aggregate_page(provider, offset, limit).await
    }

    pub async fn sync_aggregate_domains(&self, a: &AuthContext, provider: &str, offset: usize, limit: usize, ids: Option<Vec<String>>) -> AppResult<u64> {
        if a.impersonator_user_id.is_some() || a.admin_scope() != TenantScope::PlatformAdmin {
            return Err(AppError::Forbidden("仅平台管理员可访问上游聚合 DNS".into()));
        }
        require(a, "dnsr1:domain:add")?;
        let mut rows = self.aggregate_page(provider, offset, limit).await?;
        let ids = ids.filter(|v| !v.is_empty()).ok_or_else(bad)?;
        rows.retain(|d| ids.contains(&d.id));
        if rows.len()!=ids.len() || ids.iter().any(|id|rows.iter().filter(|d| &d.id==id).count()!=1) {
            return Err(AppError::Conflict("域名列表已变化，请刷新后重新选择".into()));
        }
        self.write.upsert_aggregate_domains(a, &rows).await
    }

    pub async fn user_record(&self, a: &AuthContext, id: i64) -> AppResult<DnsRecordItem> {
        self.read.get_user_record(a, id).await?.filter(|r| r.id == id && r.user_id == a.user_id
            && r.tenant_id == a.tenant_id && r.del_flag == "0").ok_or_else(missing)
    }

    pub async fn admin_record(&self, a: &AuthContext, id: i64, permission: &str) -> AppResult<DnsRecordItem> {
        require(a, permission)?;
        self.read.get_admin_record(a, id).await?.filter(|r| r.id == id && a.can_access_tenant(r.tenant_id)
            && r.del_flag == "0").ok_or_else(missing)
    }

    pub(crate) async fn visible_domain(&self, a: &AuthContext, id: i64) -> AppResult<DomainRecord> {
        self.write.get_visible_domain_for_user(a, id).await?.filter(|d| d.id == id && d.status == "0"
            && d.tenant_id == a.tenant_id).ok_or_else(missing)
    }

    async fn member_rate(&self, a: &AuthContext, domain: &DomainRecord, create: bool) -> AppResult<Decimal> {
        let now = Utc::now();
        let member = self.system.get_user_member(a.user_id, a.tenant_id).await?.filter(|m|
            m.user_id == a.user_id && m.tenant_id == a.tenant_id && m.status == "0"
            && m.start_time.is_none_or(|t| t <= now) && m.expire_time.is_none_or(|t| t > now));
        let group = match member {
            Some(m) => self.system.get_member_group(m.group_id).await?.filter(|g| g.status == "0"
                && g.id == m.group_id && (g.tenant_id == 0 || g.tenant_id == a.tenant_id)),
            None => None,
        };
        if domain.require_real_name || group.as_ref().is_some_and(|g| g.require_real_name) {
            let profile = self.system.get_or_init_user_profile(a.user_id).await?;
            if profile.user_id != a.user_id || profile.tenant_id != a.tenant_id || profile.realname_status != 1 {
                return Err(AppError::Forbidden("请先完成实名认证".into()));
            }
        }
        let Some(g) = group else { return Ok(Decimal::ONE); };
        if create && g.max_records > 0
            && self.write.count_user_active_records(a.user_id, a.tenant_id).await? >= g.max_records as u64 {
            return Err(AppError::Forbidden("解析记录数量已达上限".into()));
        }
        Ok(g.discount_rate)
    }

    async fn plan(&self, a: &AuthContext, domain: &DomainRecord, id: Option<i64>) -> AppResult<DomainPlanRecord> {
        let id = id.ok_or_else(bad)?;
        self.read.list_active_plans(a, domain.id).await?.into_iter().find(|p|
            p.id == id && p.domain_id == domain.id && p.tenant_id == domain.tenant_id
            && p.status == "0" && p.days > 0).ok_or_else(bad)
    }

    async fn fields(&self, x: &RecordInput, old: Option<&DnsRecordItem>, d: &DomainRecord, admin: bool)
        -> AppResult<RecordFields> {
        let host = normalize_host_record(x.host_record.as_deref().or_else(|| old.map(|r| r.host_record.as_str())).ok_or_else(bad)?)?;
        if !admin && is_blocked_prefix(&host, d.blocked_prefixes.as_deref()) { return Err(denied()); }
        let fqdn = normalize_domain_name(&format!("{host}.{}", d.domain_name))?;
        let kind = normalize_record_type(x.record_type.as_deref().or_else(|| old.map(|r| r.record_type.as_str())).ok_or_else(bad)?)?;
        let value = normalize_record_value(&kind, x.record_value.as_deref().or_else(|| old.map(|r| r.record_value.as_str())).ok_or_else(bad)?)?;
        let line = normalize_record_line(x.record_line.as_deref().or_else(|| old.map(|r| r.record_line.as_str())))?;
        let ttl = normalize_ttl(x.ttl.or_else(|| old.map(|r| r.ttl)))?;
        if !self.read.list_record_types().await?.iter().any(|t| t.status == "0" && t.type_code.eq_ignore_ascii_case(&kind)) {
            return Err(bad());
        }
        Ok(RecordFields { host, fqdn, kind, value, line, ttl })
    }

    pub async fn create_user_record(&self, a: &AuthContext, x: RecordInput) -> AppResult<DnsRecordItem> {
        self.create(a, x, false).await
    }

    pub async fn admin_create_record(&self, a: &AuthContext, x: RecordInput) -> AppResult<DnsRecordItem> {
        require(a, "dnsr1:domain:record:add")?;
        self.create(a, x, true).await
    }

    async fn create(&self, a: &AuthContext, x: RecordInput, admin: bool) -> AppResult<DnsRecordItem> {
        let user = x.user_id.unwrap_or(a.user_id);
        if !admin && (user != a.user_id || x.tenant_id.is_some_and(|t| t != a.tenant_id)
            || x.expire_time.is_some() || x.status.is_some_and(|s| s != 0)) { return Err(denied()); }
        let domain = x.domain_id.ok_or_else(bad)?;
        let d = if admin { self.admin_domain(a, domain).await? } else { self.visible_domain(a, domain).await? };
        if x.tenant_id.is_some_and(|t| t != d.tenant_id) { return Err(denied()); }
        let f = self.fields(&x, None, &d, admin).await?;
        let (cost, expiry) = if admin {
            let profile = self.system.get_or_init_user_profile(user).await?;
            if profile.user_id != user || profile.tenant_id != d.tenant_id { return Err(denied()); }
            if let Some(id) = x.plan_id {
                self.write.get_plan_by_id(a, id).await?.filter(|p| p.id == id && p.domain_id == d.id
                    && p.tenant_id == d.tenant_id && p.status == "0").ok_or_else(bad)?;
            }
            (Decimal::ZERO, x.expire_time)
        } else {
            let p = self.plan(a, &d, x.plan_id).await?;
            let rate = self.member_rate(a, &d, true).await?;
            let days = Duration::try_days(i64::from(p.days)).ok_or_else(bad)?;
            let expiry = Utc::now().checked_add_signed(days).ok_or_else(bad)?;
            (price(p.sold_points, p.lowest_points, rate)?, Some(expiry))
        };
        self.write.create_dns_record(a, CreateDnsRecordCmd {
            target_user_id: user, tenant_id: d.tenant_id, domain_id: d.id, plan_id: x.plan_id,
            record_no: format!("DNS{}", Uuid::new_v4().simple()), host_record: f.host, fqdn: f.fqdn,
            main_domain: d.domain_name, provider_type: d.provider_type, record_type: f.kind,
            record_line: f.line, record_value: f.value, ttl: f.ttl, expire_time: expiry, tag: x.tag,
            charge_points: cost, ledger_no: ledger(cost), idempotency_key: x.idempotency_key,
            check_member_limits: !admin, enqueue_sync: true, operator: a.user_name.clone(),
        }).await
    }

    pub async fn update_user_record(&self, a: &AuthContext, id: i64, x: RecordInput) -> AppResult<DnsRecordItem> {
        let r = self.user_record(a, id).await?;
        self.update(a, r, x, false).await
    }

    pub async fn admin_update_record(&self, a: &AuthContext, x: RecordInput) -> AppResult<DnsRecordItem> {
        let r = self.admin_record(a, x.id.ok_or_else(bad)?, "dnsr1:domain:record:edit").await?;
        self.update(a, r, x, true).await
    }

    async fn update(&self, a: &AuthContext, r: DnsRecordItem, x: RecordInput, admin: bool) -> AppResult<DnsRecordItem> {
        ensure_mutable(&r, !admin)?;
        if x.user_id.is_some_and(|u| u != r.user_id) || x.tenant_id.is_some_and(|t| t != r.tenant_id)
            || x.domain_id.is_some_and(|d| d != r.domain_id) || x.id.is_some_and(|i| i != r.id)
            || (!admin && (x.expire_time.is_some() || x.status.is_some_and(|s| s != r.status))) {
            return Err(denied());
        }
        if x.status.is_some_and(|s| !(0..=2).contains(&s)) { return Err(bad()); }
        let d = if admin { self.admin_domain(a, r.domain_id).await? } else {
            let d = self.visible_domain(a, r.domain_id).await?;
            self.member_rate(a, &d, false).await?;
            d
        };
        if d.tenant_id != r.tenant_id { return Err(denied()); }
        let f = self.fields(&x, Some(&r), &d, admin).await?;
        self.write.update_dns_record(a, UpdateDnsRecordCmd {
            record_id: r.id, host_record: f.host, fqdn: f.fqdn, record_type: f.kind,
            record_line: f.line, record_value: f.value, ttl: f.ttl, tag: x.tag.or(r.tag),
            status: if admin { x.status } else { None }, expire_time: x.expire_time.map(Some),
            // Only the repository can compare against the locked record and read
            // the effective edit fee. This command carries no authoritative price.
            charge_points: Decimal::ZERO, ledger_no: None, idempotency_key: x.idempotency_key,
            is_admin_override: admin, operator: a.user_name.clone(),
        }).await
    }

    pub async fn renew_user_record(&self, a: &AuthContext, id: i64, x: RecordInput) -> AppResult<DnsRecordItem> {
        let r = self.user_record(a, id).await?;
        ensure_mutable(&r, false)?;
        let d = self.visible_domain(a, r.domain_id).await?;
        let p = self.plan(a, &d, x.plan_id.or(r.plan_id)).await?;
        let cost = price(p.renewal_points, p.lowest_points, self.member_rate(a, &d, false).await?)?;
        self.write.renew_dns_record(a, RenewDnsRecordCmd {
            record_id: id, plan_id: p.id, days: p.days, charge_points: cost, ledger_no: ledger(cost),
            idempotency_key: x.idempotency_key, operator: a.user_name.clone(),
        }).await
    }

    pub async fn pause_user_record(&self, a: &AuthContext, id: i64, reason: Option<String>) -> AppResult<u64> {
        ensure_mutable(&self.user_record(a, id).await?, true)?;
        self.write.pause_dns_record(a, PauseDnsRecordCmd {
            record_id: id, reason, is_admin: false, operator: a.user_name.clone(),
        }).await
    }

    pub async fn resume_user_record(&self, a: &AuthContext, id: i64, business_remark: Option<String>) -> AppResult<u64> {
        ensure_mutable(&self.user_record(a, id).await?, true)?;
        self.write.resume_dns_record(a, ResumeDnsRecordCmd {
            record_id: id, business_remark, is_admin: false, operator: a.user_name.clone(),
        }).await
    }

    pub async fn delete_user_record(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        self.user_record(a, id).await?;
        self.write.delete_dns_record(a, id, false, &a.user_name).await
    }

    pub async fn admin_pause_record(&self, a: &AuthContext, id: i64, reason: Option<String>) -> AppResult<u64> {
        ensure_mutable(&self.admin_record(a, id, "dnsr1:domain:record:pause").await?, false)?;
        self.write.pause_dns_record(a, PauseDnsRecordCmd {
            record_id: id, reason, is_admin: true, operator: a.user_name.clone(),
        }).await
    }

    pub async fn admin_resume_record(&self, a: &AuthContext, id: i64, business_remark: Option<String>) -> AppResult<u64> {
        ensure_mutable(&self.admin_record(a, id, "dnsr1:domain:record:pause").await?, true)?;
        self.write.resume_dns_record(a, ResumeDnsRecordCmd {
            record_id: id, business_remark, is_admin: true, operator: a.user_name.clone(),
        }).await
    }

    pub async fn admin_delete_record(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        self.admin_record(a, id, "dnsr1:domain:record:remove").await?;
        self.write.delete_dns_record(a, id, true, &a.user_name).await
    }

    pub async fn admin_soft_delete_record(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        self.admin_record(a, id, "dnsr1:domain:record:remove").await?;
        self.write.soft_delete_dns_record(a, id, &a.user_name).await
    }

    pub async fn admin_sync_state(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        self.admin_record(a, id, "dnsr1:domain:record:edit").await?;
        self.write.enqueue_manual_sync(a, id, false, &a.user_name).await
    }

    pub async fn admin_deleted_sync(&self, a: &AuthContext, id: i64) -> AppResult<u64> {
        // Deleted rows are intentionally invisible to get_admin_record. The write
        // repository locks the deleted row under the authenticated admin scope.
        require(a, "dnsr1:domain:record:edit")?;
        self.write.enqueue_manual_sync(a, id, true, &a.user_name).await
    }
}

struct RecordFields {
    host: String, fqdn: String, kind: String, value: String, line: String, ttl: i32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discounted_quotes_use_ledger_precision() {
        let quote = price(Decimal::new(1234500, 6), Decimal::ZERO, Decimal::new(5, 1)).unwrap();
        assert_eq!(quote, Decimal::new(6173, 4));
        assert_eq!(quote.scale(), 4);
        assert_eq!(price(Decimal::new(1, 6), Decimal::ZERO, Decimal::ONE).unwrap(), Decimal::new(1, 4));
    }

    #[test]
    fn exact_discount_then_floor() {
        let base = Decimal::new(125, 1);
        assert_eq!(price(base, Decimal::ONE, Decimal::new(5,1)).unwrap(), Decimal::new(625,2));
        assert_eq!(price(base, Decimal::from(10), Decimal::new(5,1)).unwrap(), Decimal::from(10));
        for rate in [Decimal::ZERO, -Decimal::ONE, Decimal::from(10)] {
            assert_eq!(price(base, Decimal::ZERO, rate).unwrap(), base);
        }
    }
}
