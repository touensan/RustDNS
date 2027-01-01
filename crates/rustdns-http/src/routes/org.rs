use super::system::{ids, rbac::tree};
use super::*;
use rustdns_db::{
    MySqlRepo,
    org::{DeptInput, PostInput, RoleScope, RoleUsers},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/system/dept",
            post(save_dept::<false>).put(save_dept::<true>),
        )
        .route("/system/dept/{id}", delete(remove_dept))
        .route("/system/dept/updateSort", put(sort::<false>))
        .route("/system/menu/updateSort", put(sort::<true>))
        .route(
            "/system/post",
            post(save_post::<false>).put(save_post::<true>),
        )
        .route("/system/post/{id}", get(post_by_id).delete(remove_posts))
        .route("/system/role/dataScope", put(scope))
        .route("/system/role/deptTree/{roleId}", get(dept_tree))
        .route("/system/role/authUser/allocatedList", get(members::<true>))
        .route(
            "/system/role/authUser/unallocatedList",
            get(members::<false>),
        )
        .route("/system/role/authUser/cancel", put(cancel))
        .route("/system/role/authUser/cancelAll", put(assign::<false>))
        .route("/system/role/authUser/selectAll", put(assign::<true>))
}

fn repo<'a>(s: &'a AppState, a: &AuthContext, perm: &str) -> AppResult<&'a MySqlRepo> {
    require_perm(a, perm)?;
    platform(a)?;
    s.billing.as_deref().ok_or_else(missing)
}
async fn save_dept<const EDIT: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(mut c): JsonBody<DeptInput>,
) -> Api {
    let db = repo(
        &s,
        &a,
        if EDIT {
            "system:dept:edit"
        } else {
            "system:dept:add"
        },
    )?;
    if EDIT {
        c.dept_id.ok_or_else(bad)?;
    } else {
        c.dept_id = None;
    }
    db.org_save_dept(&a, c).await?;
    ok()
}
async fn remove_dept(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    repo(&s, &a, "system:dept:remove")?
        .org_delete_dept(&a, id)
        .await?;
    ok()
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sort {
    dept_ids: Option<String>,
    menu_ids: Option<String>,
    order_nums: String,
}
async fn sort<const MENU: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(c): JsonBody<Sort>,
) -> Api {
    let db = repo(
        &s,
        &a,
        if MENU {
            "system:menu:edit"
        } else {
            "system:dept:edit"
        },
    )?;
    let raw = if MENU { c.menu_ids } else { c.dept_ids };
    let targets = ids(&raw.ok_or_else(bad)?)?;
    let orders = c
        .order_nums
        .split(',')
        .map(|v| v.trim().parse::<i32>().map_err(|_| bad()))
        .collect::<AppResult<Vec<_>>>()?;
    db.org_sort(&a, MENU, &targets, &orders).await?;
    ok()
}
async fn post_by_id(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    data(found(
        repo(&s, &a, "system:post:query")?.org_post(&a, id).await?,
    )?)
}
async fn save_post<const EDIT: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(mut c): JsonBody<PostInput>,
) -> Api {
    let db = repo(
        &s,
        &a,
        if EDIT {
            "system:post:edit"
        } else {
            "system:post:add"
        },
    )?;
    if EDIT {
        c.post_id.ok_or_else(bad)?;
    } else {
        c.post_id = None;
    }
    db.org_save_post(&a, c).await?;
    ok()
}
async fn remove_posts(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Param(raw): Param<String>,
) -> Api {
    repo(&s, &a, "system:post:remove")?
        .org_delete_posts(&a, &ids(&raw)?)
        .await?;
    ok()
}
async fn scope(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(c): JsonBody<RoleScope>,
) -> Api {
    repo(&s, &a, "system:role:edit")?.org_scope(&a, c).await?;
    ok()
}
async fn dept_tree(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    let db = repo(&s, &a, "system:role:query")?;
    let role = found(s.system.get_role(&a, id).await?)?;
    let checked = db.org_checked(&a, id, role.dept_check_strictly).await?;
    let rows: Vec<_> = s
        .system
        .list_depts(&a)
        .await?
        .into_iter()
        .map(|d| (d.dept_id, d.parent_id, d.dept_name))
        .collect();
    extra(json!({"checkedKeys":checked,"depts":tree(&rows,0,0)}))
}
async fn members<const ASSIGNED: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(q): Q<RoleUsers>,
    Page(p): Page,
) -> Api {
    let db = repo(&s, &a, "system:role:list")?;
    found(s.system.get_role(&a, q.role_id).await?)?;
    table(db.org_members(&a, &q, &p, ASSIGNED).await?)
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cancel {
    #[serde(deserialize_with = "role_number")]
    role_id: i64,
    user_id: i64,
}
// Vue passes the role from the URL as text, while API clients also use JSON numbers.
fn role_number<'de, D: serde::Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    match Value::deserialize(d)? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
    .ok_or_else(|| serde::de::Error::custom("无效角色编号"))
}
async fn cancel(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(c): JsonBody<Cancel>,
) -> Api {
    repo(&s, &a, "system:role:edit")?
        .org_assign(&a, c.role_id, &[c.user_id], false)
        .await?;
    ok()
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Assign {
    role_id: i64,
    user_ids: String,
}
async fn assign<const GRANT: bool>(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(c): Q<Assign>,
) -> Api {
    repo(&s, &a, "system:role:edit")?
        .org_assign(&a, c.role_id, &ids(&c.user_ids)?, GRANT)
        .await?;
    ok()
}
