use super::*;
use rustdns_db::tenant_extra::Filters;
use input::UpsertTenant;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/user-tenant/context", get(context))
        .route("/dnsr1/user-tenant/guide/dismiss", post(dismiss))
        .route("/dnsr1/user-tenant/messages/list", get(messages))
        .route("/dnsr1/user-tenant/messages/{id}/read", post(read))
        .route("/dnsr1/user-tenant/admin/tenants/list", get(tenants))
        .route("/dnsr1/user-tenant/admin/tenants", post(create).put(update))
        .route("/dnsr1/user-tenant/admin/tenants/{id}", delete(remove))
        .route("/dnsr1/user-tenant/admin/profiles/list", get(profiles))
        .route("/dnsr1/user-tenant/admin/member-groups/list", get(groups))
}

async fn context(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let profile = s.system.get_or_init_user_profile(a.user_id).await?;
    if profile.tenant_id != a.tenant_id {
        return Err(AppError::Unauthorized("租户已变更，请重新登录".into()).into());
    }
    let member = s.system.get_user_member(a.user_id, a.tenant_id).await?;
    let group = match member.as_ref().map(|m| m.group_id).or(profile.member_group_id) {
        Some(id) => s.system.get_member_group(id).await?.filter(|g| g.tenant_id == 0 || g.tenant_id == profile.tenant_id),
        None => None,
    };
    let tenant = s.system.get_tenant_by_id(a.tenant_id).await?;
    let capabilities = tenant.as_ref().map(|t| json!({
        "canEditSiteInfo":t.can_edit_site_info, "canBindOwnDomain":t.can_bind_own_domain,
        "canManageOwnDomains":t.can_manage_own_domains, "canConfigPayment":t.can_config_payment,
        "canConfigSmtp":t.can_config_smtp, "canViewOwnUsers":t.can_view_own_users,
        "canManageOwnUsers":t.can_manage_own_users, "canViewOrders":t.can_view_orders,
        "canViewRecords":t.can_view_records
    })).unwrap_or_else(|| json!({}));
    let providers = match &s.billing {
        Some(repo) => repo.identity_context(a.tenant_id).await?,
        None => Vec::new(),
    };
    data(json!({"profile":profile, "userMember":member, "memberGroup":group,
        "realnameConfig":providers.first(), "realnameConfigs":providers, "tenant":tenant, "tenantCapabilities":capabilities}))
}

async fn dismiss(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    s.system.dismiss_new_user_guide(a.user_id).await?;
    ok()
}

async fn messages(State(s): Shared, RequireAuth(a): RequireAuth, Page(p): Page) -> Api {
    table(s.system.list_site_messages(&a, &p).await?)
}

async fn read(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    if !s.system.mark_site_message_read(&a, id).await? { return Err(missing().into()); }
    ok()
}

async fn tenants(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<TenantQuery>, Page(p): Page) -> Api {
    require_perm(&a,"dnsr1:tenant:list")?;
    table(s.system.list_tenants(&a, &q, &p).await?)
}

async fn create(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(mut c): JsonBody<UpsertTenant>) -> Api {
    require_perm(&a,"dnsr1:tenant:add")?;
    platform(&a)?;
    c.id = None;
    s.system.create_tenant(&a, c.command(a.user_name.clone())).await?;
    ok()
}

async fn update(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<UpsertTenant>) -> Api {
    require_perm(&a,"dnsr1:tenant:edit")?;
    platform(&a)?;
    c.id.ok_or_else(bad)?;
    s.system.update_tenant(&a, c.command(a.user_name.clone())).await?;
    ok()
}

async fn remove(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"dnsr1:tenant:remove")?;
    platform(&a)?;
    if id <= 0 { return Err(bad().into()); }
    s.system.delete_tenant(&a, id).await?;
    ok()
}

async fn profiles(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Filters>, Page(p): Page) -> Api {
    require_perm(&a,"dnsr1:user:profile:list")?;
    table(tenant_extra::repo(&s)?.profile_page(&a,&q,&p,false).await?)
}

async fn groups(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Filters>, Page(p): Page) -> Api {
    require_perm(&a,"dnsr1:member:group:list")?;
    table(tenant_extra::repo(&s)?.group_page(&a,&q,&p).await?)
}
