use super::*;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/monitor/online/list", get(online))
        .route("/monitor/online/{tokenId}", delete(force_logout))
        .route("/monitor/logininfor/list", get(logins))
        .route("/monitor/logininfor/clean", delete(clean_logins))
        .route("/monitor/operlog/list", get(operations))
        .route("/monitor/operlog/clean", delete(clean_operations))
        .route("/monitor/logininfor/{infoIds}", delete(remove_logins))
        .route("/monitor/logininfor/unlock/{userName}", get(unlock))
        .route("/monitor/operlog/{operIds}", delete(remove_operations))
        .route("/monitor/server", get(server))
}

async fn online(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<OnlineSessionQuery>, Page(p): Page) -> Api {
    require_perm(&a, "monitor:online:list")?;
    table(s.sessions.list_online_sessions(&q, &p, a.admin_scope()).await?)
}

async fn force_logout(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<String>) -> Api {
    require_perm(&a, "monitor:online:forceLogout")?;
    if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) { return Err(bad().into()); }
    if !s.sessions.revoke_by_public_id(&id, a.admin_scope()).await? { return Err(missing().into()); }
    ok()
}

// Log repositories have no tenant predicate.
fn log_access(a: &AuthContext, perm: &str) -> AppResult<()> {
    require_perm(a, perm)?;
    if a.tenant_id != 0 { return Err(AppError::Forbidden("仅平台可管理全局日志".into())); }
    Ok(())
}

async fn logins(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<LoginInfoQuery>, Page(p): Page) -> Api {
    log_access(&a, "monitor:logininfor:list")?;
    table(s.system.list_login_infos(&q, &p).await?)
}

async fn operations(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<OperLogQuery>, Page(p): Page) -> Api {
    log_access(&a, "monitor:operlog:list")?;
    table(s.system.list_oper_logs(&q, &p).await?)
}

async fn clean_logins(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    log_access(&a, "monitor:logininfor:remove")?;
    s.system.clean_login_infos().await?;
    ok()
}

async fn clean_operations(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    log_access(&a, "monitor:operlog:remove")?;
    s.system.clean_oper_logs().await?;
    ok()
}

async fn server(RequireAuth(a): RequireAuth) -> Api {
    require_perm(&a, "monitor:server:list")?;
    data(json!({"runtime":{"name":"Rust","version":env!("CARGO_PKG_VERSION")},
        "sys":{"osName":std::env::consts::OS,"osArch":std::env::consts::ARCH},
        "cpu":{"cpuNum":std::thread::available_parallelism().map(|n| n.get()).ok()},
        "history":crate::resources::history()}))
}

async fn remove_logins(State(s): Shared, RequireAuth(a): RequireAuth, Param(ids): Param<String>) -> Api {
    log_access(&a, "monitor:logininfor:remove")?;
    if notice::repo(&s)?.delete_monitor_entries(true, &notice::batch_ids(&ids)?).await? == 0 {
        return Err(missing().into());
    }
    ok()
}

async fn remove_operations(State(s): Shared, RequireAuth(a): RequireAuth, Param(ids): Param<String>) -> Api {
    log_access(&a, "monitor:operlog:remove")?;
    if notice::repo(&s)?.delete_monitor_entries(false, &notice::batch_ids(&ids)?).await? == 0 {
        return Err(missing().into());
    }
    ok()
}

async fn unlock(State(s): Shared, RequireAuth(a): RequireAuth, Param(name): Param<String>) -> Api {
    use sha2::{Digest, Sha256};
    log_access(&a, "monitor:logininfor:unlock")?;
    if name.trim().is_empty() || name.len() > 255 { return Err(bad().into()); }
    let canonical = s.system.find_user_by_login(name.trim()).await?
        .map(|u| u.user_name).unwrap_or_else(|| name.trim().to_owned());
    // Match AuthService::login's canonical account bucket. Do not clear the
    // independent address failures or burst limit shared by unrelated users.
    let key: [u8;32] = Sha256::digest(format!("login:{}", canonical.to_lowercase())).into();
    s.rate_limits.reset_scope(&key).await?;
    ok()
}
