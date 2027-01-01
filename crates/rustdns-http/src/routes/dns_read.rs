use super::*;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/domain/available", get(available))
        .route("/dnsr1/domain/plans/active/{id}", get(plans))
        .route("/dnsr1/domain/record-types", get(types))
        .route("/dnsr1/domain/records/list", get(records))
        .route("/dnsr1/domain/admin/domains/list", get(domains))
        .route("/dnsr1/domain/admin/records/list", get(admin_records))
        .route("/dnsr1/domain/admin/records/deleted/list", get(deleted))
}

async fn available(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<DomainQuery>, Page(p): Page) -> Api {
    table(s.dns_read.list_available_domains(&a, &q, &p).await?)
}

async fn plans(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(s.dns_read.list_active_plans(&a, id).await?)
}

async fn types(State(s): Shared, _: RequireAuth) -> Api {
    data(s.dns_read.list_record_types().await?)
}

async fn domains(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<DomainQuery>, Page(p): Page) -> Api {
    require_perm(&a, "dnsr1:domain:list")?;
    let result = s.dns_read.list_admin_domains(&a, &q, &p).await?;
    if !result.0.iter().all(|d| a.can_access_tenant(d.tenant_id)) { return Err(missing().into()); }
    table(result)
}

// Visibility is a property of the endpoint. Never deserialize deletedOnly from the client.
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Filter {
    domain_id: Option<i64>, user_id: Option<i64>, fqdn: Option<String>, host_record: Option<String>,
    record_type: Option<String>, record_value: Option<String>, status: Option<i32>, sync_status: Option<String>,
}

impl Filter {
    fn query(self, deleted_only: bool) -> DnsRecordQuery {
        DnsRecordQuery {
            domain_id: self.domain_id, user_id: self.user_id, fqdn: self.fqdn, host_record: self.host_record,
            record_type: self.record_type, record_value: self.record_value, status: self.status,
            sync_status: self.sync_status, deleted_only,
        }
    }
}

fn owned(a: &AuthContext, r: &DnsRecordItem) -> bool {
    r.user_id == a.user_id && r.tenant_id == a.tenant_id && r.del_flag == "0"
}

async fn records(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Filter>, Page(p): Page) -> Api {
    let mut query = q.query(false);
    query.user_id = Some(a.user_id);
    let result = s.dns_read.list_user_records(&a, &query, &p).await?;
    if !result.0.iter().all(|r| owned(&a, r)) { return Err(missing().into()); }
    table(result)
}

pub(super) async fn record(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(found(s.dns_read.get_user_record(&a, id).await?.filter(|r| r.id == id && owned(&a, r)))?)
}

async fn admin_list(s: AppState, a: AuthContext, q: Filter, p: PageQuery, deleted: bool) -> Api {
    require_perm(&a, if deleted { "dnsr1:domain:record:deleted" } else { "dnsr1:domain:record:list" })?;
    let result = s.dns_read.list_admin_records(&a, &q.query(deleted), &p).await?;
    if !result.0.iter().all(|r| a.can_access_tenant(r.tenant_id)
        && r.del_flag == if deleted { "2" } else { "0" }) {
        return Err(missing().into());
    }
    table(result)
}

async fn admin_records(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Filter>, Page(p): Page) -> Api {
    admin_list(s, a, q, p, false).await
}

async fn deleted(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Filter>, Page(p): Page) -> Api {
    admin_list(s, a, q, p, true).await
}

pub(super) async fn admin_record(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a, "dnsr1:domain:record:list")?;
    data(found(s.dns_read.get_admin_record(&a, id).await?
        .filter(|r| r.id == id && a.can_access_tenant(r.tenant_id) && r.del_flag == "0"))?)
}
