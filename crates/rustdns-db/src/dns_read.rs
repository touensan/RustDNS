use async_trait::async_trait;
use rustdns_core::{auth::{AuthContext, TenantScope}, error::AppResult, models::*, repos::DnsReadRepo, response::PageQuery};
use crate::{MySqlRepo, select::Select};

fn domains(query: &DomainQuery) -> Select {
    let mut s = Select::new("d.*", "FROM `dnsr1_domain` d WHERE d.`del_flag`='0'");
    if let Some(id) = query.domain_id {
        s.number("d.`id`=?", id);
    }
    s.text("d.`domain_name` LIKE CONCAT('%',?,'%')", query.domain_name.as_deref());
    s.text("d.`domain_name` LIKE CONCAT('%',?,'%')", query.keyword.as_deref());
    s.text("d.`status`=?", query.status.as_deref());
    s
}

pub(crate) fn available(s: &mut Select, auth: &AuthContext) {
    s.number("d.`tenant_id`=?", auth.tenant_id);
    s.and("d.`status`='0'");
    s.number("((d.`hidden_status`=0 AND COALESCE(d.`group_id`,0)=0) OR EXISTS (
        SELECT 1 FROM `dnsr1_user_member` m JOIN `dnsr1_member_group` g ON g.`id`=m.`group_id`
        AND g.`tenant_id` IN (0,m.`tenant_id`) WHERE m.`user_id`=? AND m.`tenant_id`=d.`tenant_id`
        AND m.`status`='0' AND g.`status`='0' AND (m.`expire_time` IS NULL OR m.`expire_time`>UTC_TIMESTAMP(6))
        AND (m.`start_time` IS NULL OR m.`start_time`<=UTC_TIMESTAMP(6))
        AND (COALESCE(d.`group_id`,0)=0 OR d.`group_id`=m.`group_id`)
        AND (d.`hidden_status`=0 OR g.`allow_hidden_domain`=1)))", auth.user_id);
}

fn records(scope: TenantScope, deleted: bool) -> Select {
    let mut s = Select::new("r.*,u.`user_name`,d.`domain_name`,p.`plan_name`",
        "FROM `dnsr1_dns_record` r
        LEFT JOIN `dnsr1_user_profile` f ON f.`user_id`=r.`user_id` AND f.`tenant_id`=r.`tenant_id`
        LEFT JOIN `sys_user` u ON u.`user_id`=f.`user_id`
        LEFT JOIN `dnsr1_domain` d ON d.`id`=r.`domain_id` AND d.`tenant_id`=r.`tenant_id`
        LEFT JOIN `dnsr1_domain_plan` p ON p.`id`=r.`plan_id` AND p.`domain_id`=r.`domain_id` AND p.`tenant_id`=r.`tenant_id`
        WHERE 1=1");
    s.scope(scope, "r.`tenant_id`=?", "r.`user_id`=?");
    s.and(if deleted { "r.`del_flag`<>'0'" } else { "r.`del_flag`='0'" });
    s
}

async fn filtered(repo: &MySqlRepo, mut s: Select, query: &DnsRecordQuery, page: &PageQuery)
    -> AppResult<(Vec<DnsRecordItem>, u64)> {
    if let Some(id) = query.domain_id {
        s.number("r.`domain_id`=?", id);
    }
    if let Some(status) = query.status {
        s.number("r.`status`=?", status.into());
    }
    s.text("r.`fqdn` LIKE CONCAT('%',?,'%')", query.fqdn.as_deref());
    s.text("r.`host_record` LIKE CONCAT('%',?,'%')", query.host_record.as_deref());
    s.text("r.`record_type`=?", query.record_type.as_deref());
    s.text("r.`record_value` LIKE CONCAT('%',?,'%')", query.record_value.as_deref());
    s.text("r.`sync_status`=?", query.sync_status.as_deref());
    s.page(&repo.pool, page, "r.`id` DESC", &[("id","r.`id`"),("fqdn","r.`fqdn`"),
        ("createTime","r.`create_time`"),("expireTime","r.`expire_time`"),("status","r.`status`")]).await
}

#[async_trait]
impl DnsReadRepo for MySqlRepo {
    async fn list_available_domains(
        &self,
        auth: &AuthContext,
        query: &DomainQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DomainRecord>, u64)> {
        let mut s = domains(query);
        available(&mut s, auth);
        s.page(&self.pool, page, "d.`sort_order`,d.`id`", &[("domainName","d.`domain_name`"),("id","d.`id`")]).await
    }

    async fn list_active_plans(&self, auth: &AuthContext, domain_id: i64) -> AppResult<Vec<DomainPlanRecord>> {
        let mut s = Select::new("p.*,d.`domain_name`", "FROM `dnsr1_domain_plan` p JOIN `dnsr1_domain` d
            ON d.`id`=p.`domain_id` AND d.`tenant_id`=p.`tenant_id`
            WHERE p.`status`='0' AND p.`del_flag`='0' AND d.`del_flag`='0'");
        s.number("p.`domain_id`=?", domain_id);
        available(&mut s, auth);
        s.all(&self.pool, "p.`sort_order`,p.`id`").await
    }

    async fn list_record_types(&self) -> AppResult<Vec<RecordTypeRecord>> {
        Select::new("*", "FROM `dnsr1_record_type` WHERE `status`='0'").all(&self.pool, "`sort_order`,`id`").await
    }

    async fn list_user_records(
        &self,
        auth: &AuthContext,
        query: &DnsRecordQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DnsRecordItem>, u64)> {
        filtered(self, records(auth.self_scope(), false), query, page).await
    }

    async fn get_user_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<DnsRecordItem>> {
        let mut s = records(auth.self_scope(), false);
        s.number("r.`id`=?", record_id);
        s.one(&self.pool).await
    }

    async fn list_admin_domains(
        &self,
        auth: &AuthContext,
        query: &DomainQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DomainRecord>, u64)> {
        let mut s = domains(query);
        s.tenant(auth.admin_scope(), "d.`tenant_id`=?");
        s.page(&self.pool, page, "d.`sort_order`,d.`id`", &[("domainName","d.`domain_name`"),("createTime","d.`create_time`")]).await
    }

    async fn list_admin_records(
        &self,
        auth: &AuthContext,
        query: &DnsRecordQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DnsRecordItem>, u64)> {
        let mut s = records(auth.admin_scope(), query.deleted_only);
        if let Some(id) = query.user_id {
            s.number("r.`user_id`=?", id);
        }
        filtered(self, s, query, page).await
    }

    async fn get_admin_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<DnsRecordItem>> {
        let mut s = records(auth.admin_scope(), false);
        s.number("r.`id`=?", record_id);
        s.one(&self.pool).await
    }
}
