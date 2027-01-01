use super::*;
use input::*;
use rustdns_auth::AuthService;
mod dictionary;
pub(super) mod rbac;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(dictionary::router())
        .merge(rbac::router())
        .route("/system/user/list", get(users))
        .route("/system/user/", get(new_user))
        .route("/system/user/{id}", get(detail).delete(remove))
        .route("/system/user", post(create).put(update))
        .route("/system/user/resetPwd", put(reset))
        .route("/system/user/changeStatus", put(status))
        .route("/system/user/authRole/{id}", get(auth_role))
        .route("/system/user/authRole", put(assign))
        .route("/system/user/impersonate/{id}", post(impersonate))
        .route("/system/user/profile", get(profile).put(update_profile))
        .route("/system/user/profile/updatePwd", put(password))
        .route("/system/notice/list", get(notices))
        .route("/system/notice/listTop", get(top))
        .route("/system/notice/user/list", get(user_notices))
        .route("/system/notice/user/popup", get(popup))
        .route("/system/notice/public/register-popup", get(public_popup))
        .route("/system/notice/markRead", post(mark))
}

pub(super) fn ids(value: &str) -> AppResult<Vec<i64>> {
    value.split(',').map(|s| s.trim().parse::<i64>().ok().filter(|v| *v > 0).ok_or_else(bad)).collect()
}

fn forbidden() -> AppError { AppError::Forbidden("不允许该操作".into()) }

fn global(a: &AuthContext, permission: &str) -> AppResult<()> {
    require_perm(a, permission)?;
    if a.tenant_id != 0 { return Err(forbidden()); }
    Ok(())
}

async fn target(s: &AppState, a: &AuthContext, id: i64, write: bool, perm: &str) -> AppResult<UserView> {
    if id == 1 && (write || a.user_id != 1) { return Err(forbidden()); }
    let user = auth::user_view(s, id).await?;
    if !a.can_access_tenant(s.system.get_or_init_user_profile(id).await?.tenant_id) {
        return Err(missing());
    }
    if let Some(repo) = s.billing.as_deref()
        && !repo.can_access_user_in_data_scope(a, id, perm).await?
    {
        return Err(missing());
    }
    if write && (user.admin || id == a.user_id ||
        s.system.get_user_permissions(id, false).await?.iter().any(|p| p == "*:*:*")) {
        return Err(forbidden());
    }
    Ok(user)
}

async fn check_roles(s: &AppState, a: &AuthContext, roles: &[i64]) -> AppResult<()> {
    for &id in roles {
        let r = found(s.system.get_role(a, id).await?)?;
        if id == 1 || r.role_key == "admin" || r.del_flag != "0" || r.status != "0" {
            return Err(forbidden());
        }
        if !a.is_admin() && !a.roles.contains(&r.role_key) {
            require_perm(a, "system:role:edit")?;
        }
    }
    Ok(())
}

async fn users(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<UserQuery>, Page(p): Page) -> Api {
    require_perm(&a,"system:user:list")?;
    table(s.system.list_users(&a, &q, &p).await?)
}

async fn form(s: &AppState, a: &AuthContext, user: Option<UserView>, assignment: bool) -> Api {
    let (roles,_) = s.system.list_roles(a, &RoleQuery::default(), &options()).await?;
    let selected: Vec<_> = user.iter().flat_map(|u| u.roles.iter().map(|r| r.role_id)).collect();
    let mut list = Vec::new();
    for r in roles.into_iter().filter(|r| r.role_id != 1 && r.role_key != "admin") {
        let mut v = json!(r);
        v["flag"] = json!(selected.contains(&r.role_id));
        list.push(v);
    }
    if assignment { return extra(json!({"roles":list,"user":user})); }
    let (posts,_) = s.system.list_posts(a, &options()).await?;
    let mut v = json!({"roles":list,"posts":posts,"roleIds":selected,"postIds":[]});
    if let Some(user) = user { v["data"] = json!(user); }
    extra(v)
}

async fn new_user(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    require_perm(&a,"system:user:query")?;
    form(&s, &a, None, false).await
}

async fn detail(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:user:query")?;
    form(&s, &a, Some(target(&s, &a, id, false, "system:user:query").await?), false).await
}

async fn auth_role(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:user:query")?;
    form(&s, &a, Some(target(&s, &a, id, false, "system:user:query").await?), true).await
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Assignment { user_id: i64, role_ids: String }

async fn assign(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Assignment>) -> Api {
    require_perm(&a,"system:user:edit")?;
    target(&s, &a, q.user_id, true, "system:user:edit").await?;
    let roles = if q.role_ids.is_empty() { vec![] } else { ids(&q.role_ids)? };
    check_roles(&s, &a, &roles).await?;
    s.system.set_user_roles(&a, q.user_id, &roles).await?;
    ok()
}

async fn create(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(mut c): JsonBody<CreateUser>) -> Api {
    require_perm(&a,"system:user:add")?;
    c.user_name = c.user_name.trim().to_owned();
    AuthService::validate_username(&c.user_name)?;
    AuthService::validate_email(&c.email)?;
    if c.tenant_id == 0 { c.tenant_id = a.tenant_id; }
    if !a.can_access_tenant(c.tenant_id) { return Err(forbidden().into()); }
    check_roles(&s, &a, &c.role_ids).await?;
    let hash = AuthService::hash_async(std::mem::take(&mut c.password)).await?;
    s.system.create_user(&a, c.command(a.user_name.clone(), hash)).await?;
    ok()
}

async fn update(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<UpdateUser>) -> Api {
    require_perm(&a,"system:user:edit")?;
    if let Some(name) = &c.user_name { AuthService::validate_username(name)?; }
    AuthService::validate_email(&c.email)?;
    if !matches!(c.status.as_deref(), None | Some("0" | "1")) { return Err(bad().into()); }
    target(&s, &a, c.user_id, true, "system:user:edit").await?;
    if let Some(ids) = &c.role_ids { check_roles(&s, &a, ids).await?; }
    s.system.update_user(&a, c.command(a.user_name.clone())).await?;
    ok()
}

async fn remove(State(s): Shared, RequireAuth(a): RequireAuth, Param(raw): Param<String>) -> Api {
    require_perm(&a,"system:user:remove")?;
    let list = ids(&raw)?;
    for &id in &list { target(&s, &a, id, true, "system:user:remove").await?; }
    s.system.delete_users(&a, &list).await?;
    ok()
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Reset { user_id: i64, password: String }

async fn reset(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<Reset>) -> Api {
    require_perm(&a,"system:user:resetPwd")?;
    target(&s, &a, c.user_id, true, "system:user:resetPwd").await?;
    let hash = AuthService::hash_async(c.password).await?;
    s.system.reset_user_password(&a, c.user_id, &hash).await?;
    ok()
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Status { #[serde(alias="roleId")] user_id: i64, status: String }

async fn status(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<Status>) -> Api {
    require_perm(&a,"system:user:edit")?;
    target(&s, &a, c.user_id, true, "system:user:edit").await?;
    if !matches!(c.status.as_str(), "0" | "1") { return Err(bad().into()); }
    s.system.change_user_status(&a, c.user_id, &c.status).await?;
    ok()
}

async fn impersonate(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>, Peer(ip,ua): Peer) -> Api {
    require_perm(&a,"dnsr1:user:profile:edit")?;
    let user = target(&s, &a, id, true, "dnsr1:user:profile:edit").await?;
    let token = s.auth.impersonate(&a, id, &ip, &ua).await?;
    extra(json!({"token":token,"userId":id,"userName":user.user_name,"nickName":user.nick_name}))
}

async fn profile(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let user = auth::user_view(&s, a.user_id).await?;
    let roles = user.roles.iter().map(|r| r.role_name.as_str()).collect::<Vec<_>>().join(",");
    let cfg=mail::settings(&s).await?;
    extra(json!({"data":user,"roleGroup":roles,"postGroup":"","mailEnabled":cfg.send(),"emailCodeEnabled":cfg.enabled("mail.emailCodeEnabled"),
        "emailVerifyRequired":cfg.verify(),"mailAllowedEmailSuffixes":cfg.suffixes().join(","),"mailEmailSuffixTip":cfg.tip()}))
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Profile { #[serde(default)] email_code:String, user_name: Option<String>, nick_name: String, email: String, phonenumber: String, sex: String }

async fn update_profile(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<Profile>) -> Api {
    if let Some(name) = &c.user_name { AuthService::validate_username(name)?; }
    AuthService::validate_email(&c.email)?;
    if let Some(db)=&s.billing{
        let email=c.email.trim().to_ascii_lowercase();
        let (target,proof)=mail::profile_proof(&s,&a,Some(&email),&c.email_code).await?;
        let change=rustdns_db::mail::ProfileChange{nickname:&c.nick_name,email:&email,phone:&c.phonenumber,sex:&c.sex};
        db.profile_with_mail(&a,change,&target,proof).await?;
    }else{
        s.system.update_user_profile_self(a.user_id, &c.nick_name, &c.email, &c.phonenumber, &c.sex).await?;
    }
    ok()
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Password { #[serde(default)] email_code:String, old_password: String, new_password: String }

async fn password(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<Password>) -> Api {
    s.auth.unlock_screen(&a, &c.old_password).await?;
    if c.old_password == c.new_password { return Err(AppError::BadRequest("新旧密码不能相同".into()).into()); }
    let hash = AuthService::hash_async(c.new_password).await?;
    if let Some(db)=&s.billing{
        let (target,proof)=mail::profile_proof(&s,&a,None,&c.email_code).await?;
        db.password_with_mail(&a,&hash,&target,proof).await?;
    }else{
        s.system.update_user_password(a.user_id, &hash, &a.user_name).await?;
    }
    ok()
}

async fn notices(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<NoticeQuery>, Page(p): Page) -> Api {
    global(&a,"system:notice:list")?;
    table(s.system.list_notices(&q, &p).await?)
}

async fn top(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let (rows,_,unread) = s.system.list_user_notices(a.user_id, &PageQuery::default()).await?;
    extra(json!({"data":rows,"unreadCount":unread}))
}

async fn user_notices(State(s): Shared, RequireAuth(a): RequireAuth, Page(p): Page) -> Api {
    let (rows,total,_) = s.system.list_user_notices(a.user_id, &p).await?;
    table((rows,total))
}

async fn popup(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(s.system.get_popup_notice(a.user_id, false).await?)
}

async fn public_popup(State(s): Shared) -> Api {
    data(s.system.get_popup_notice(0, true).await?)
}

#[derive(Deserialize)]
struct Notice { #[serde(rename="noticeId")] id: i64 }

async fn mark(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<Notice>) -> Api {
    s.system.mark_notice_read(a.user_id, q.id).await?;
    ok()
}
