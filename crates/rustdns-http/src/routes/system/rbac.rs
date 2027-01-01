use super::*;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/system/role/list", get(roles))
        .route("/system/role/{id}", get(role).delete(delete_roles))
        .route("/system/role", post(add_role).put(edit_role))
        .route("/system/role/changeStatus", put(role_status))
        .route("/system/role/optionselect", get(role_options))
        .route("/system/menu/list", get(menus))
        .route("/system/menu/{id}", get(menu).delete(delete_menu))
        .route("/system/menu/treeselect", get(menu_tree))
        .route("/system/menu/roleMenuTreeselect/{id}", get(role_tree))
        .route("/system/menu", post(add_menu).put(edit_menu))
        .route("/system/user/deptTree", get(dept_tree))
        .route("/system/dept/list", get(depts))
        .route("/system/dept/list/exclude/{id}", get(exclude))
        .route("/system/dept/{id}", get(dept))
        .route("/system/post/list", get(posts))
        .route("/system/post/optionselect", get(post_options))
}

async fn roles(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<RoleQuery>, Page(p): Page) -> Api {
    require_perm(&a,"system:role:list")?;
    table(s.system.list_roles(&a, &q, &p).await?)
}

async fn role(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:role:query")?;
    data(found(s.system.get_role(&a, id).await?)?)
}

async fn role_options(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    require_perm(&a,"system:role:query")?;
    data(s.system.list_roles(&a, &RoleQuery::default(), &options()).await?.0)
}

fn editable(id: i64) -> AppResult<()> {
    if id <= 1 { return Err(forbidden()); }
    Ok(())
}

async fn add_role(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(mut c): JsonBody<UpsertRole>) -> Api {
    global(&a,"system:role:add")?;
    if c.role_key.trim().eq_ignore_ascii_case("admin") { return Err(forbidden().into()); }
    c.role_id = None;
    s.system.create_role(&a, c.command(a.user_name.clone())).await?;
    ok()
}

async fn edit_role(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<UpsertRole>) -> Api {
    global(&a,"system:role:edit")?;
    editable(c.role_id.ok_or_else(bad)?)?;
    if c.role_key.trim().eq_ignore_ascii_case("admin") { return Err(forbidden().into()); }
    s.system.update_role(&a, c.command(a.user_name.clone())).await?;
    ok()
}

async fn role_status(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<Status>) -> Api {
    global(&a,"system:role:edit")?;
    editable(c.user_id)?;
    if !matches!(c.status.as_str(), "0" | "1") { return Err(bad().into()); }
    s.system.change_role_status(&a, c.user_id, &c.status).await?;
    ok()
}

async fn delete_roles(State(s): Shared, RequireAuth(a): RequireAuth, Param(raw): Param<String>) -> Api {
    global(&a,"system:role:remove")?;
    let list = ids(&raw)?;
    for &id in &list { editable(id)?; }
    s.system.delete_roles(&a, &list).await?;
    ok()
}

fn allowed(m: &MenuRecord) -> bool {
    rustdns_auth::menu_allowed(&m.path, m.component.as_deref())
}

async fn menus(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<MenuQuery>) -> Api {
    require_perm(&a,"system:menu:list")?;
    data(s.system.list_menus(&a, &q).await?.into_iter().filter(allowed).collect::<Vec<_>>())
}

async fn menu(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:menu:query")?;
    data(found(s.system.get_menu(&a, id).await?.filter(allowed))?)
}

fn validate(c: &UpsertMenu) -> AppResult<()> {
    if !rustdns_auth::menu_allowed(&c.path, c.component.as_deref())
        || c.menu_id == Some(c.parent_id) || c.path.contains("..")
        || c.path.to_lowercase().starts_with("javascript:")
        || c.perms.as_deref().is_some_and(|p| p.contains("*:*:*")) {
        return Err(bad());
    }
    Ok(())
}

async fn add_menu(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(mut c): JsonBody<UpsertMenu>) -> Api {
    global(&a,"system:menu:add")?;
    c.menu_id = None;
    validate(&c)?;
    s.system.create_menu(&a, c.command(a.user_name.clone())).await?;
    ok()
}

async fn edit_menu(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<UpsertMenu>) -> Api {
    global(&a,"system:menu:edit")?;
    c.menu_id.ok_or_else(bad)?;
    validate(&c)?;
    s.system.update_menu(&a, c.command(a.user_name.clone())).await?;
    ok()
}

async fn delete_menu(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    global(&a,"system:menu:remove")?;
    s.system.delete_menu(&a, id).await?;
    ok()
}

pub(crate) fn tree(rows: &[(i64,i64,String)], parent: i64, depth: usize) -> Vec<Value> {
    if depth >= 32 { return vec![]; }
    rows.iter().filter(|(id,p,_)| *id > 0 && *p == parent).map(|(id,_,label)| {
        let mut v = json!({"id":id,"label":label});
        let children = tree(rows, *id, depth+1);
        if !children.is_empty() { v["children"] = Value::Array(children); }
        v
    }).collect()
}

async fn menu_nodes(s: &AppState, a: &AuthContext, q: &MenuQuery) -> AppResult<Vec<Value>> {
    let rows: Vec<_> = s.system.list_menus(a, q).await?.into_iter().filter(allowed)
        .map(|m| (m.menu_id,m.parent_id,m.menu_name)).collect();
    Ok(tree(&rows, 0, 0))
}

async fn menu_tree(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<MenuQuery>) -> Api {
    data(menu_nodes(&s, &a, &q).await?)
}

async fn role_tree(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    found(s.system.get_role(&a, id).await?)?;
    let nodes = menu_nodes(&s, &a, &MenuQuery::default()).await?;
    extra(json!({"checkedKeys":s.system.get_role_menu_ids(id).await?,"menus":nodes}))
}

async fn dept_tree(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    require_perm(&a,"system:user:list")?;
    let rows: Vec<_> = s.system.list_depts(&a).await?.into_iter()
        .map(|d| (d.dept_id,d.parent_id,d.dept_name)).collect();
    data(tree(&rows, 0, 0))
}

async fn depts(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    require_perm(&a,"system:dept:list")?;
    data(s.system.list_depts(&a).await?)
}

async fn exclude(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:dept:list")?;
    data(s.system.list_depts(&a).await?.into_iter().filter(|d| d.dept_id != id
        && !d.ancestors.split(',').any(|v| v.trim().parse::<i64>() == Ok(id))).collect::<Vec<_>>())
}

async fn dept(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:dept:query")?;
    data(found(s.system.list_depts(&a).await?.into_iter().find(|d| d.dept_id == id))?)
}

async fn posts(State(s): Shared, RequireAuth(a): RequireAuth, Page(p): Page) -> Api {
    require_perm(&a,"system:post:list")?;
    table(s.system.list_posts(&a, &p).await?)
}

async fn post_options(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(s.system.list_posts(&a, &options()).await?.0)
}
