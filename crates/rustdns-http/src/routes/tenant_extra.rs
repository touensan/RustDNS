use super::*;
use rustdns_auth::AuthService;
use rustdns_core::TenantScope;
use rustdns_db::{
    MySqlRepo,
    tenant_extra::{Assignment, Filters, Group, Message, Profile},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/dnsr1/user-tenant/substation/capabilities",
            get(capabilities),
        )
        .route(
            "/dnsr1/user-tenant/substation/capabilities/{capability}/check",
            get(check),
        )
        .route("/dnsr1/user-tenant/admin/users/select", get(options))
        .route(
            "/dnsr1/user-tenant/admin/profiles/quick-create",
            post(create),
        )
        .route("/dnsr1/user-tenant/admin/profiles", put(edit))
        .route(
            "/dnsr1/user-tenant/admin/profiles/reset-password",
            put(reset),
        )
        .route("/dnsr1/user-tenant/admin/profiles/{userId}", delete(remove))
        .route(
            "/dnsr1/user-tenant/admin/member-groups",
            post(add_group).put(edit_group),
        )
        .route(
            "/dnsr1/user-tenant/admin/member-groups/{id}",
            delete(remove_group),
        )
        .route("/dnsr1/user-tenant/admin/user-members/list", get(members))
        .route("/dnsr1/user-tenant/admin/user-members/assign", post(assign))
        .route("/dnsr1/user-tenant/admin/messages/list", get(messages))
        .route("/dnsr1/user-tenant/admin/messages", post(send))
}

pub(super) fn repo(s: &AppState) -> AppResult<&MySqlRepo> {
    s.billing
        .as_deref()
        .ok_or_else(|| AppError::ServiceUnavailable("用户服务不可用".into()))
}

async fn context(s: &AppState, a: &AuthContext) -> AppResult<Value> {
    let t = if a.tenant_id == 0 {
        None
    } else {
        Some(
            s.system
                .get_tenant_by_id(a.tenant_id)
                .await?
                .ok_or_else(missing)?,
        )
    };
    let flags = json!({
        "canEditSiteInfo":t.as_ref().is_some_and(|x|x.can_edit_site_info),
        "canBindOwnDomain":t.as_ref().is_some_and(|x|x.can_bind_own_domain),
        "canManageOwnDomains":t.as_ref().is_some_and(|x|x.can_manage_own_domains),
        "canConfigPayment":t.as_ref().is_some_and(|x|x.can_config_payment),
        "canConfigSmtp":t.as_ref().is_some_and(|x|x.can_config_smtp),
        "canViewOwnUsers":t.as_ref().is_none_or(|x|x.can_view_own_users),
        "canManageOwnUsers":t.as_ref().is_some_and(|x|x.can_manage_own_users),
        "canViewOrders":t.as_ref().is_none_or(|x|x.can_view_orders),
        "canViewRecords":t.as_ref().is_none_or(|x|x.can_view_records)
    });
    Ok(
        json!({"tenant":t,"capabilities":flags,"platformAdmin":a.admin_scope()==TenantScope::PlatformAdmin}),
    )
}

async fn capabilities(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(context(&s, &a).await?)
}

async fn check(State(s): Shared, RequireAuth(a): RequireAuth, Param(name): Param<String>) -> Api {
    if context(&s, &a).await?["capabilities"][&name] != true {
        return Err(AppError::Forbidden("当前账号未开通该功能，请联系管理员".into()).into());
    }
    data(json!({"capability":name,"allowed":true}))
}

async fn options(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<Filters>,
    Page(p): Page,
) -> Api {
    require_any_perm(
        &a,
        &[
            "dnsr1:domain:record:list",
            "dnsr1:domain:record:add",
            "dnsr1:domain:record:edit",
            "dnsr1:user:profile:list",
        ],
    )?;
    table(repo(&s)?.profile_page(&a, &q, &p, true).await?)
}

async fn hash(password: String) -> AppResult<String> {
    if password.trim().is_empty() || !(5..=20).contains(&password.chars().count()) {
        return Err(bad());
    }
    AuthService::hash_async(password).await
}

async fn create(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(mut v): JsonBody<Profile>,
) -> Api {
    require_any_perm(&a, &["dnsr1:user:profile:edit", "system:user:add"])?;
    if v.group_id.is_some() {
        require_perm(&a, "dnsr1:member:user:assign")?;
    }
    let password = hash(std::mem::take(&mut v.password)).await?;
    data(json!(repo(&s)?.quick_profile(&a, v, &password).await?))
}

async fn edit(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(v): JsonBody<Profile>,
) -> Api {
    require_perm(&a, "dnsr1:user:profile:edit")?;
    repo(&s)?.edit_profile(&a, v).await?;
    ok()
}

async fn reset(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(v): JsonBody<Profile>,
) -> Api {
    require_perm(&a, "dnsr1:user:profile:resetPwd")?;
    let id = v.user_id.ok_or_else(bad)?;
    let password = hash(v.password).await?;
    repo(&s)?.manage_profile(&a, id, Some(&password)).await?;
    ok()
}

async fn remove(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a, "dnsr1:user:profile:remove")?;
    repo(&s)?.manage_profile(&a, id, None).await?;
    ok()
}

async fn add_group(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(mut g): JsonBody<Group>,
) -> Api {
    require_perm(&a, "dnsr1:member:group:add")?;
    g.id = None;
    repo(&s)?.save_group(&a, g).await?;
    ok()
}

async fn edit_group(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(g): JsonBody<Group>,
) -> Api {
    require_perm(&a, "dnsr1:member:group:edit")?;
    g.id.ok_or_else(bad)?;
    repo(&s)?.save_group(&a, g).await?;
    ok()
}

async fn remove_group(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a, "dnsr1:member:group:remove")?;
    repo(&s)?.remove_group(&a, id).await?;
    ok()
}

async fn members(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<Filters>,
    Page(p): Page,
) -> Api {
    require_perm(&a, "dnsr1:member:user:list")?;
    table(repo(&s)?.admin_members(&a, &q, &p).await?)
}

async fn assign(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(v): JsonBody<Assignment>,
) -> Api {
    require_perm(&a, "dnsr1:member:user:assign")?;
    data(json!(repo(&s)?.assign_member(&a, v).await?))
}

async fn messages(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<Filters>,
    Page(p): Page,
) -> Api {
    require_perm(&a, "dnsr1:message:list")?;
    table(repo(&s)?.admin_messages(&a, &q, &p).await?)
}

async fn send(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(v): JsonBody<Message>,
) -> Api {
    require_perm(&a, "dnsr1:message:send")?;
    data(json!(repo(&s)?.send_site_message(&a, v).await?))
}
