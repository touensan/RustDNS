use async_trait::async_trait;
use rustdns_core::{
    auth::{AuthContext, TenantScope},
    error::{AppError, AppResult},
    models::*,
    repos::SystemRepo,
    response::PageQuery,
};
use sqlx::{MySqlConnection, Row};
use crate::{MySqlRepo, db, rows::DecodeRow, select::Select};

fn forbidden() -> AppError {
    AppError::Forbidden("无权操作该资源".into())
}

fn platform(auth: &AuthContext) -> AppResult<()> {
    if auth.admin_scope() != TenantScope::PlatformAdmin {
        return Err(forbidden());
    }
    Ok(())
}

fn required(id: Option<i64>) -> AppResult<i64> {
    id.filter(|v| *v > 0).ok_or_else(|| AppError::BadRequest("缺少有效编号".into()))
}

fn inserted(id: u64) -> AppResult<i64> {
    i64::try_from(id).map_err(|_| AppError::Database("invalid insert id".into()))
}

pub(crate) fn validate_login(name: &str, email: &str) -> AppResult<()> {
    if !(2..=30).contains(&name.chars().count()) || name.contains('@') || name.trim() != name {
        return Err(AppError::BadRequest("用户名须为 2–30 个字符且不能包含 @".into()));
    }
    validate_email(email)
}

fn validate_email(email: &str) -> AppResult<()> {
    if email.is_empty() {
        return Ok(());
    }
    let valid = email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !local.starts_with('.') && !local.ends_with('.') && !local.contains("..")
            && domain.contains('.') && domain.split('.').all(|label| {
                !label.is_empty() && !label.starts_with('-') && !label.ends_with('-')
                    && label.chars().all(|c| c.is_alphanumeric() || c == '-')
            })
    });
    if !valid || email.chars().count() > 255 || email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(AppError::BadRequest("邮箱格式无效".into()));
    }
    Ok(())
}

fn validate_status(status: &str) -> AppResult<()> {
    if !matches!(status, "0" | "1") {
        return Err(AppError::BadRequest("状态无效".into()));
    }
    Ok(())
}

pub(crate) async fn init_account(conn: &mut MySqlConnection, id: i64, tenant: i64) -> AppResult<()> {
    let group: i64 = sqlx::query("SELECT `id` FROM `dnsr1_member_group`
        WHERE `tenant_id` IN (0,?) AND `status`='0' AND `default_flag`=1
        ORDER BY `tenant_id` DESC,`id` LIMIT 1 LOCK IN SHARE MODE")
        .bind(tenant).fetch_one(&mut *conn).await.map_err(db)?.try_get(0).map_err(db)?;
    sqlx::query("INSERT INTO `dnsr1_user_profile` (`user_id`,`tenant_id`) VALUES (?,?)")
        .bind(id).bind(tenant).execute(&mut *conn).await.map_err(db)?;
    sqlx::query("INSERT INTO `dnsr1_user_member` (`user_id`,`group_id`,`tenant_id`,`start_time`) VALUES (?,?,?,UTC_TIMESTAMP(6))")
        .bind(id).bind(group).bind(tenant).execute(&mut *conn).await.map_err(db)?;
    sqlx::query("INSERT INTO `dnsr1_point_account` (`user_id`) VALUES (?)")
        .bind(id).execute(&mut *conn).await.map_err(db)?;
    Ok(())
}

pub(crate) async fn require_install(conn: &mut MySqlConnection) -> AppResult<()> {
    sqlx::query("SELECT `version` FROM `rustdns_schema_migration` WHERE `version`=? AND `state`='applied' LOCK IN SHARE MODE")
        .bind(crate::migrations::INSTALL).fetch_one(&mut *conn).await.map_err(db)?;
    Ok(())
}

async fn lock_user(conn: &mut MySqlConnection, auth: &AuthContext, id: i64) -> AppResult<String> {
    if id == 1 {
        return Err(forbidden());
    }
    lock_target(conn, auth, id).await.map(|(_, status)| status)
}

pub(crate) async fn lock_target(conn: &mut MySqlConnection, auth: &AuthContext, id: i64) -> AppResult<(i64, String)> {
    let row = sqlx::query("SELECT p.`tenant_id`,u.`status` FROM `sys_user` u
        JOIN `dnsr1_user_profile` p ON p.`user_id`=u.`user_id`
        WHERE u.`user_id`=? AND u.`del_flag`='0' FOR UPDATE")
        .bind(id).fetch_one(&mut *conn).await.map_err(db)?;
    let tenant: i64 = row.try_get(0).map_err(db)?;
    if !auth.can_access_tenant(tenant) {
        return Err(forbidden());
    }
    Ok((tenant, row.try_get(1).map_err(db)?))
}

pub(crate) async fn write_password(conn: &mut MySqlConnection, user_id: i64, new_hash: &str, operator: &str) -> AppResult<()> {
    sqlx::query("UPDATE `sys_user` SET `password`= ?,`pwd_update_date`=UTC_TIMESTAMP(6),`update_by`= ?,`update_time`=UTC_TIMESTAMP(6)
        WHERE `user_id`=? AND `del_flag`='0'")
        .bind(new_hash).bind(operator).bind(user_id).execute(&mut *conn).await.map_err(db)?;
    invalidate(conn, user_id).await
}

pub(crate) async fn invalidate(conn: &mut MySqlConnection, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE `sys_user` SET `auth_version`=`auth_version`+1 WHERE `user_id`=?")
        .bind(id).execute(&mut *conn).await.map_err(db)?;
    sqlx::query("UPDATE `rustdns_session` SET `revoked_at`=UTC_TIMESTAMP(6)
        WHERE (`user_id`=? OR `impersonator_user_id`=?) AND `revoked_at` IS NULL")
        .bind(id).bind(id).execute(&mut *conn).await.map_err(db)?;
    Ok(())
}

fn sorted_ids(ids: &[i64]) -> Vec<i64> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    ids
}

async fn role_users(conn: &mut MySqlConnection, roles: &[i64], current: bool) -> AppResult<Vec<i64>> {
    let sql = if current {
        "SELECT `user_id` FROM `sys_user_role` WHERE `role_id`=? ORDER BY `user_id` FOR UPDATE"
    } else {
        "SELECT `user_id` FROM `sys_user_role` WHERE `role_id`=? ORDER BY `user_id`"
    };
    let mut users = Vec::new();
    for &role in roles {
        for row in sqlx::query(sql).bind(role).fetch_all(&mut *conn).await.map_err(db)? {
            users.push(row.try_get(0).map_err(db)?);
        }
    }
    Ok(sorted_ids(&users))
}

// Discover members without locking mappings first. Once users and roles are locked,
// a current read must confirm that no newly assigned user escaped the lock set.
pub(crate) async fn lock_role_users(conn: &mut MySqlConnection, roles: &[i64]) -> AppResult<Vec<i64>> {
    let users = role_users(conn, roles, false).await?;
    for &user in &users {
        sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? FOR UPDATE")
            .bind(user).fetch_one(&mut *conn).await.map_err(db)?;
    }
    for &role in roles {
        sqlx::query("SELECT `role_id` FROM `sys_role` WHERE `role_id`=? AND `del_flag`='0' FOR UPDATE")
            .bind(role).fetch_one(&mut *conn).await.map_err(db)?;
    }
    if users != role_users(conn, roles, true).await? {
        return Err(AppError::Conflict("角色成员已变化，请重试".into()));
    }
    Ok(users)
}

pub(crate) async fn invalidate_role(conn: &mut MySqlConnection, users: &[i64]) -> AppResult<()> {
    for &user in users {
        invalidate(conn, user).await?;
    }
    Ok(())
}

// All affected users are already locked. Include removed roles in the lock order.
pub(crate) async fn lock_assignments(conn: &mut MySqlConnection, users: &[i64], requested: &[i64]) -> AppResult<()> {
    let mut roles = requested.to_vec();
    for &user in users {
        let rows = sqlx::query("SELECT `role_id` FROM `sys_user_role` WHERE `user_id`=?")
            .bind(user).fetch_all(&mut *conn).await.map_err(db)?;
        for row in rows {
            roles.push(row.try_get(0).map_err(db)?);
        }
    }
    for role in sorted_ids(&roles) {
        let row = sqlx::query("SELECT `status`,`del_flag` FROM `sys_role` WHERE `role_id`=? FOR UPDATE")
            .bind(role).fetch_one(&mut *conn).await.map_err(db)?;
        if requested.binary_search(&role).is_ok()
            && (row.try_get::<String, _>(0).map_err(db)? != "0" || row.try_get::<String, _>(1).map_err(db)? != "0") {
            return Err(forbidden());
        }
    }
    Ok(())
}

// Canonical lock hierarchy to avoid deadlocks across User/Role/Menu mutations:
//   sys_user (user_id ASC) -> sys_role (role_id ASC) -> sys_menu (menu_id ASC) -> join tables -> rustdns_session
async fn lock_menu_scope(conn: &mut MySqlConnection, menu_id: i64) -> AppResult<Vec<i64>> {
    let roles: Vec<i64> = sqlx::query("SELECT `role_id` FROM `sys_role_menu` WHERE `menu_id`=? ORDER BY `role_id`")
        .bind(menu_id).fetch_all(&mut *conn).await.map_err(db)?.into_iter()
        .map(|r| r.try_get(0).map_err(db)).collect::<AppResult<_>>()?;
    let roles = sorted_ids(&roles);
    let users = if roles.is_empty() { Vec::new() } else { lock_role_users(conn, &roles).await? };
    sqlx::query("SELECT `menu_id` FROM `sys_menu` WHERE `menu_id`=? FOR UPDATE")
        .bind(menu_id).fetch_optional(&mut *conn).await.map_err(db)?;
    let roles_now: Vec<i64> = sqlx::query("SELECT `role_id` FROM `sys_role_menu` WHERE `menu_id`=? ORDER BY `role_id` FOR UPDATE")
        .bind(menu_id).fetch_all(&mut *conn).await.map_err(db)?.into_iter()
        .map(|r| r.try_get(0).map_err(db)).collect::<AppResult<_>>()?;
    if roles != sorted_ids(&roles_now) {
        return Err(AppError::Conflict("菜单授权已变化，请重试".into()));
    }
    Ok(users)
}

pub(crate) async fn assign_roles(conn: &mut MySqlConnection, auth: &AuthContext, id: i64, roles: &[i64]) -> AppResult<()> {
    let roles = sorted_ids(roles);
    if roles.iter().any(|&role| role == 1 || (role != 2 && auth.admin_scope() != TenantScope::PlatformAdmin)) {
        return Err(forbidden());
    }
    lock_assignments(conn, &[id], &roles).await?;
    sqlx::query("DELETE FROM `sys_user_role` WHERE `user_id`=?")
        .bind(id).execute(&mut *conn).await.map_err(db)?;
    for role in roles {
        sqlx::query("INSERT INTO `sys_user_role` (`user_id`,`role_id`) VALUES (?,?)")
            .bind(id).bind(role).execute(&mut *conn).await.map_err(db)?;
    }
    Ok(())
}

async fn assign_menus(conn: &mut MySqlConnection, id: i64, menus: &[i64]) -> AppResult<()> {
    let menus = sorted_ids(menus);
    // Lock sys_menu rows before mutating sys_role_menu to honor sys_user -> sys_role -> sys_menu -> join order.
    for &menu in &menus {
        sqlx::query("SELECT `menu_id` FROM `sys_menu` WHERE `menu_id`=? FOR UPDATE")
            .bind(menu).fetch_one(&mut *conn).await.map_err(db)?;
    }
    sqlx::query("DELETE FROM `sys_role_menu` WHERE `role_id`=?")
        .bind(id).execute(&mut *conn).await.map_err(db)?;
    for menu in menus {
        sqlx::query("INSERT INTO `sys_role_menu` (`role_id`,`menu_id`) VALUES (?,?)")
            .bind(id).bind(menu).execute(&mut *conn).await.map_err(db)?;
    }
    Ok(())
}

fn accessible_menus(user_id: i64, admin: bool) -> Select {
    let mut s = Select::new("m.*", "FROM `sys_menu` m WHERE m.`status`='0'");
    if !admin {
        s.number("EXISTS (SELECT 1 FROM `sys_role_menu` rm
            JOIN `sys_role` r ON r.`role_id`=rm.`role_id`
            JOIN `sys_user_role` ur ON ur.`role_id`=r.`role_id`
            WHERE rm.`menu_id`=m.`menu_id` AND r.`status`='0' AND r.`del_flag`='0' AND ur.`user_id`=?)", user_id);
    }
    s
}

async fn lock_tenant_state(conn: &mut MySqlConnection, id: i64) -> AppResult<bool> {
    let active: i64 = sqlx::query("SELECT CAST(`status`='0' AND (`expire_time` IS NULL OR `expire_time`>UTC_TIMESTAMP(6)) AS SIGNED)
        FROM `dnsr1_tenant` WHERE `id`=? AND `del_flag`='0' FOR UPDATE")
        .bind(id).fetch_one(&mut *conn).await.map_err(db)?.try_get(0).map_err(db)?;
    Ok(active == 1)
}

async fn invalidate_tenant(conn: &mut MySqlConnection, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE `sys_user` SET `auth_version`=`auth_version`+1 WHERE `user_id` IN
        (SELECT `user_id` FROM `dnsr1_user_profile` WHERE `tenant_id`=?) ORDER BY `user_id`")
        .bind(id).execute(&mut *conn).await.map_err(db)?;
    sqlx::query("UPDATE `rustdns_session` SET `revoked_at`=UTC_TIMESTAMP(6)
        WHERE `tenant_id`=? AND `revoked_at` IS NULL")
        .bind(id).execute(&mut *conn).await.map_err(db)?;
    Ok(())
}

pub(crate) fn profiles() -> Select {
    Select::new("p.*,u.`user_name`,u.`nick_name`,u.`email`,a.`balance` AS `point_balance`,
        m.`group_id` AS `member_group_id`,g.`group_name` AS `member_group_name`,t.`tenant_name`",
        "FROM `dnsr1_user_profile` p JOIN `sys_user` u ON u.`user_id`=p.`user_id`
        LEFT JOIN `dnsr1_point_account` a ON a.`user_id`=p.`user_id`
        LEFT JOIN `dnsr1_user_member` m ON m.`user_id`=p.`user_id` AND m.`tenant_id`=p.`tenant_id` AND m.`status`='0'
        AND (m.`expire_time` IS NULL OR m.`expire_time`>UTC_TIMESTAMP(6))
        LEFT JOIN `dnsr1_member_group` g ON g.`id`=m.`group_id` AND g.`tenant_id` IN (0,p.`tenant_id`)
        LEFT JOIN `dnsr1_tenant` t ON t.`id`=p.`tenant_id` AND t.`del_flag`='0'
        WHERE u.`del_flag`='0'")
}

fn notices(user_id: i64) -> Select {
    let mut s = Select::new("n.*,CAST(nr.`notice_id` IS NOT NULL AS SIGNED) AS `is_read`",
        "FROM `sys_notice` n LEFT JOIN `sys_notice_read` nr ON nr.`notice_id`=n.`notice_id`
        AND nr.`user_id`=? WHERE n.`status`='0' AND (n.`publish_time` IS NULL OR n.`publish_time`<=UTC_TIMESTAMP(6))");
    s.bind_number(user_id);
    s
}

enum UserDataScope {
    All,
    Restricted {
        depts: Vec<i64>,
        include_self: bool,
    },
}

impl MySqlRepo {
    async fn resolve_user_data_scope_conn(
        conn: &mut MySqlConnection,
        auth: &AuthContext,
        perm: &str,
        current_read: bool,
    ) -> AppResult<UserDataScope> {
        if auth.is_admin() {
            return Ok(UserDataScope::All);
        }
        // Only roles that actually grant the requested permission contribute to
        // effective data scope, preventing an unrelated dataScope='1' role from
        // widening visibility or write authority on user-management endpoints.
        // Write transactions pass current_read=true to avoid Repeatable-Read stale scope.
        let rows = sqlx::query(if current_read {
            "SELECT r.`role_id`,r.`data_scope`,COALESCE(m.`perms`,'') \
             FROM `sys_role` r \
             JOIN `sys_user_role` ur ON ur.`role_id`=r.`role_id` \
             JOIN `sys_role_menu` rm ON rm.`role_id`=r.`role_id` \
             JOIN `sys_menu` m ON m.`menu_id`=rm.`menu_id` \
             WHERE ur.`user_id`=? AND r.`del_flag`='0' AND r.`status`='0' AND m.`status`='0' \
             LOCK IN SHARE MODE"
        } else {
            "SELECT r.`role_id`,r.`data_scope`,COALESCE(m.`perms`,'') \
             FROM `sys_role` r \
             JOIN `sys_user_role` ur ON ur.`role_id`=r.`role_id` \
             JOIN `sys_role_menu` rm ON rm.`role_id`=r.`role_id` \
             JOIN `sys_menu` m ON m.`menu_id`=rm.`menu_id` \
             WHERE ur.`user_id`=? AND r.`del_flag`='0' AND r.`status`='0' AND m.`status`='0'"
        })
        .bind(auth.user_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(db)?;

        let mut custom_roles = std::collections::BTreeSet::new();
        let mut need_own_dept = false;
        let mut need_dept_tree = false;
        let mut include_self = false;
        for row in rows {
            let role_id: i64 = row.try_get(0).map_err(db)?;
            let scope: String = row.try_get(1).map_err(db)?;
            let perms: String = row.try_get(2).map_err(db)?;
            if !perms
                .split(',')
                .map(str::trim)
                .any(|p| p == perm || p == "*:*:*")
            {
                continue;
            }
            match scope.as_str() {
                "1" => return Ok(UserDataScope::All),
                "2" => {
                    custom_roles.insert(role_id);
                }
                "3" => need_own_dept = true,
                "4" => need_dept_tree = true,
                "5" => include_self = true,
                _ => {}
            }
        }
        let mut depts = std::collections::BTreeSet::new();
        for rid in custom_roles {
            let rows: Vec<i64> = sqlx::query_scalar(if current_read {
                "SELECT rd.`dept_id` FROM `sys_role_dept` rd \
                 JOIN `sys_dept` d ON d.`dept_id`=rd.`dept_id` \
                 WHERE rd.`role_id`=? AND d.`del_flag`='0' LOCK IN SHARE MODE"
            } else {
                "SELECT rd.`dept_id` FROM `sys_role_dept` rd \
                 JOIN `sys_dept` d ON d.`dept_id`=rd.`dept_id` \
                 WHERE rd.`role_id`=? AND d.`del_flag`='0'"
            })
            .bind(rid)
            .fetch_all(&mut *conn)
            .await
            .map_err(db)?;
            depts.extend(rows);
        }
        if need_own_dept || need_dept_tree {
            let caller_dept: Option<i64> = sqlx::query_scalar(if current_read {
                "SELECT `dept_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' LOCK IN SHARE MODE"
            } else {
                "SELECT `dept_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0'"
            })
            .bind(auth.user_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(db)?
            .flatten();
            if let Some(dept_id) = caller_dept {
                depts.insert(dept_id);
                if need_dept_tree {
                    let tree: Vec<i64> = sqlx::query_scalar(if current_read {
                        "SELECT `dept_id` FROM `sys_dept` WHERE `del_flag`='0' \
                         AND (`dept_id`=? OR FIND_IN_SET(?, `ancestors`)>0) LOCK IN SHARE MODE"
                    } else {
                        "SELECT `dept_id` FROM `sys_dept` WHERE `del_flag`='0' \
                         AND (`dept_id`=? OR FIND_IN_SET(?, `ancestors`)>0)"
                    })
                    .bind(dept_id)
                    .bind(dept_id)
                    .fetch_all(&mut *conn)
                    .await
                    .map_err(db)?;
                    depts.extend(tree);
                }
            }
        }
        Ok(UserDataScope::Restricted {
            depts: depts.into_iter().collect(),
            include_self,
        })
    }

    async fn resolve_user_data_scope(
        &self,
        auth: &AuthContext,
        perm: &str,
    ) -> AppResult<UserDataScope> {
        let mut conn = self.pool.acquire().await.map_err(db)?;
        Self::resolve_user_data_scope_conn(&mut conn, auth, perm, false).await
    }

    async fn check_dept_in_scope(
        conn: &mut MySqlConnection,
        auth: &AuthContext,
        perm: &str,
        dept_id: Option<i64>,
    ) -> AppResult<()> {
        match Self::resolve_user_data_scope_conn(conn, auth, perm, true).await? {
            UserDataScope::All => Ok(()),
            UserDataScope::Restricted { depts, .. } => {
                if dept_id.is_some_and(|d| depts.contains(&d)) {
                    Ok(())
                } else {
                    Err(forbidden())
                }
            }
        }
    }

    async fn check_target_in_scope(
        conn: &mut MySqlConnection,
        auth: &AuthContext,
        perm: &str,
        target_user_id: i64,
    ) -> AppResult<()> {
        match Self::resolve_user_data_scope_conn(conn, auth, perm, true).await? {
            UserDataScope::All => Ok(()),
            UserDataScope::Restricted {
                depts,
                include_self,
            } => {
                if include_self && target_user_id == auth.user_id {
                    return Ok(());
                }
                if depts.is_empty() {
                    return Err(forbidden());
                }
                let dept: Option<i64> = sqlx::query_scalar(
                    "SELECT `dept_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' LOCK IN SHARE MODE",
                )
                .bind(target_user_id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(db)?
                .flatten();
                if dept.is_some_and(|d| depts.contains(&d)) {
                    Ok(())
                } else {
                    Err(forbidden())
                }
            }
        }
    }

    pub async fn list_users_for_perm(
        &self,
        auth: &AuthContext,
        perm: &str,
        query: &UserQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<UserView>, u64)> {
        let mut s = Select::new(
            "u.*",
            "FROM `sys_user` u JOIN `dnsr1_user_profile` p ON p.`user_id`=u.`user_id` WHERE u.`del_flag`='0'",
        );
        s.scope(auth.admin_scope(), "p.`tenant_id`=?", "u.`user_id`=?");
        if let UserDataScope::Restricted {
            depts,
            include_self,
        } = self.resolve_user_data_scope(auth, perm).await?
        {
            s.in_numbers(
                "u.`dept_id`",
                &depts,
                include_self.then_some(("u.`user_id`", auth.user_id)),
            );
        }
        s.text("u.`user_name` LIKE CONCAT('%',?,'%')", query.user_name.as_deref());
        s.text(
            "u.`phonenumber` LIKE CONCAT('%',?,'%')",
            query.phonenumber.as_deref(),
        );
        s.text("u.`status`=?", query.status.as_deref());
        if let Some(id) = query.dept_id {
            s.number("u.`dept_id`=?", id);
        }
        s.days("u.`create_time`>=?", "u.`create_time`<?", query.begin_time.as_deref(), query.end_time.as_deref())?;
        let (users, total) = s
            .page::<UserRecord>(
                &self.pool,
                page,
                "u.`user_id`",
                &[
                    ("userId", "u.`user_id`"),
                    ("userName", "u.`user_name`"),
                    ("createTime", "u.`create_time`"),
                    ("status", "u.`status`"),
                ],
            )
            .await?;
        let mut views = Vec::with_capacity(users.len());
        for user in users {
            let dept = match user.dept_id {
                Some(id) => self.get_dept(id).await?,
                None => None,
            };
            views.push(user.to_view(dept, self.get_user_roles(user.user_id).await?));
        }
        Ok((views, total))
    }

    pub async fn can_access_user_in_data_scope(
        &self,
        auth: &AuthContext,
        target_user_id: i64,
        perm: &str,
    ) -> AppResult<bool> {
        match self.resolve_user_data_scope(auth, perm).await? {
            UserDataScope::All => Ok(true),
            UserDataScope::Restricted {
                depts,
                include_self,
            } => {
                if include_self && target_user_id == auth.user_id {
                    return Ok(true);
                }
                if depts.is_empty() {
                    return Ok(false);
                }
                let dept: Option<i64> = sqlx::query_scalar(
                    "SELECT `dept_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0'",
                )
                .bind(target_user_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(db)?
                .flatten();
                Ok(dept.is_some_and(|d| depts.contains(&d)))
            }
        }
    }
}

#[async_trait]
impl SystemRepo for MySqlRepo {
    async fn find_user_by_login(&self, login: &str) -> AppResult<Option<UserRecord>> {
        let sql = if login.contains('@') {
            "SELECT * FROM `sys_user` WHERE `del_flag`='0' AND `email`=? LIMIT 2"
        } else {
            "SELECT * FROM `sys_user` WHERE `del_flag`='0' AND `user_name`=? LIMIT 2"
        };
        let rows = sqlx::query(sql).bind(login).fetch_all(&self.pool).await.map_err(db)?;
        if rows.len() != 1 {
            return Ok(None);
        }
        UserRecord::decode(&rows[0]).map(Some).map_err(db)
    }

    async fn find_user_by_id(&self, user_id: i64) -> AppResult<Option<UserRecord>> {
        let mut s = Select::new("*", "FROM `sys_user` WHERE `del_flag`='0'");
        s.number("`user_id`=?", user_id);
        s.one(&self.pool).await
    }

    async fn get_user_roles(&self, user_id: i64) -> AppResult<Vec<RoleRecord>> {
        let mut s = Select::new("r.*", "FROM `sys_role` r JOIN `sys_user_role` ur ON ur.`role_id`=r.`role_id`
            WHERE r.`status`='0' AND r.`del_flag`='0'");
        s.number("ur.`user_id`=?", user_id);
        s.all(&self.pool, "r.`role_sort`,r.`role_id`").await
    }

    async fn get_user_permissions(&self, user_id: i64, is_admin: bool) -> AppResult<Vec<String>> {
        if is_admin {
            return Ok(vec!["*:*:*".into()]);
        }
        let menus: Vec<MenuRecord> = accessible_menus(user_id, false).all(&self.pool, "m.`menu_id`").await?;
        let mut permissions = Vec::new();
        for value in menus.into_iter().filter_map(|m| m.perms) {
            permissions.extend(value.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned));
        }
        permissions.sort();
        permissions.dedup();
        Ok(permissions)
    }

    async fn get_user_menus(&self, user_id: i64, is_admin: bool) -> AppResult<Vec<MenuRecord>> {
        let mut s = accessible_menus(user_id, is_admin);
        s.and("m.`menu_type` IN ('M','C')");
        s.all(&self.pool, "m.`parent_id`,m.`order_num`,m.`menu_id`").await
    }

    async fn update_user_login_meta(&self, user_id: i64, ip: &str) -> AppResult<()> {
        sqlx::query("UPDATE `sys_user` SET `login_ip`=?,`login_date`=UTC_TIMESTAMP(6) WHERE `user_id`=? AND `del_flag`='0'")
            .bind(ip).bind(user_id).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn update_user_password(&self, user_id: i64, new_hash: &str, operator: &str) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        write_password(&mut tx, user_id, new_hash, operator).await?;
        tx.commit().await.map_err(db)
    }

    async fn reset_user_password(
        &self,
        auth: &AuthContext,
        target_user_id: i64,
        new_hash: &str,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        // Lock operator and target in ascending user_id order and re-verify live operator session & auth_version.
        let lock_order = sorted_ids(&[auth.user_id, target_user_id]);
        for uid in lock_order {
            sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' FOR UPDATE")
                .bind(uid).fetch_one(&mut *tx).await.map_err(db)?;
        }
        let op_ok = sqlx::query("SELECT 1 FROM `sys_user` u
            JOIN `rustdns_session` s ON s.`user_id`=u.`user_id` AND s.`sid_hash`=?
            WHERE u.`user_id`=? AND u.`status`='0' AND u.`del_flag`='0' AND u.`auth_version`=?
              AND s.`revoked_at` IS NULL AND s.`expires_at`>UTC_TIMESTAMP(6) FOR UPDATE")
            .bind(auth.sid_hash.as_slice()).bind(auth.user_id).bind(auth.auth_version)
            .fetch_optional(&mut *tx).await.map_err(db)?.is_some();
        if !op_ok {
            return Err(AppError::Unauthorized("认证已失效，请重新登录".into()));
        }
        let (tenant, _) = lock_target(&mut tx, auth, target_user_id).await?;
        let target_is_admin = target_user_id == 1 || sqlx::query(
            "SELECT 1 FROM `sys_user_role` ur JOIN `sys_role` r ON r.`role_id`=ur.`role_id`
             WHERE ur.`user_id`=? AND r.`role_key`='admin' AND r.`status`='0' AND r.`del_flag`='0' LIMIT 1"
        ).bind(target_user_id).fetch_optional(&mut *tx).await.map_err(db)?.is_some();
        let op_is_platform = auth.is_platform_admin && auth.tenant_id == 0;
        if !op_is_platform && (target_is_admin || tenant != auth.tenant_id) {
            return Err(forbidden());
        }
        Self::check_target_in_scope(&mut tx, auth, "system:user:resetPwd", target_user_id).await?;
        write_password(&mut tx, target_user_id, new_hash, &auth.user_name).await?;
        tx.commit().await.map_err(db)
    }

    async fn update_user_profile_self(
        &self,
        user_id: i64,
        nick_name: &str,
        email: &str,
        phonenumber: &str,
        sex: &str,
    ) -> AppResult<()> {
        validate_email(email)?;
        sqlx::query("UPDATE `sys_user` SET `nick_name`=?,`email`=NULLIF(?,''),`phonenumber`=?,`sex`=?,`update_time`=UTC_TIMESTAMP(6)
            WHERE `user_id`=? AND `del_flag`='0'")
            .bind(nick_name).bind(email).bind(phonenumber).bind(sex).bind(user_id).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn update_user_avatar(&self, user_id: i64, avatar_url: &str) -> AppResult<()> {
        sqlx::query("UPDATE `sys_user` SET `avatar`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `user_id`=? AND `del_flag`='0'")
            .bind(avatar_url).bind(user_id).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn register_user(
        &self,
        user_name: &str,
        email: &str,
        password_hash: &str,
    ) -> AppResult<i64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let id=insert_registered_user(&mut tx,user_name,email,password_hash).await?;
        tx.commit().await.map_err(db)?;
        Ok(id)
    }

    async fn list_users(
        &self,
        auth: &AuthContext,
        query: &UserQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<UserView>, u64)> {
        self.list_users_for_perm(auth, "system:user:list", query, page)
            .await
    }

    async fn create_user(&self, auth: &AuthContext, cmd: CreateUserCmd) -> AppResult<i64> {
        if !auth.can_access_tenant(cmd.tenant_id) {
            return Err(forbidden());
        }
        validate_login(&cmd.user_name, &cmd.email)?;
        validate_status(&cmd.status)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        require_install(&mut tx).await?;
        sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' FOR UPDATE")
            .bind(auth.user_id).fetch_one(&mut *tx).await.map_err(db)?;
        let requested_roles = sorted_ids(&cmd.role_ids);
        lock_assignments(&mut tx, &[auth.user_id], &requested_roles).await?;
        Self::check_dept_in_scope(&mut tx, auth, "system:user:add", cmd.dept_id).await?;
        let status = cmd.status.clone();
        let result = sqlx::query("INSERT INTO `sys_user` (`dept_id`,`user_name`,`nick_name`,`email`,`phonenumber`,`sex`,`password`,
            `status`,`remark`,`create_by`,`pwd_update_date`) VALUES (?,?,?,NULLIF(?,''),?,?,?,?,?,?,UTC_TIMESTAMP(6))")
            .bind(cmd.dept_id).bind(cmd.user_name).bind(cmd.nick_name).bind(cmd.email).bind(cmd.phonenumber)
            .bind(cmd.sex).bind(cmd.password_hash).bind(&status).bind(cmd.remark).bind(cmd.operator)
            .execute(&mut *tx).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        if id <= 1 {
            return Err(forbidden());
        }
        assign_roles(&mut tx, auth, id, &cmd.role_ids).await?;
        init_account(&mut tx, id, cmd.tenant_id).await?;
        sqlx::query("UPDATE `dnsr1_user_profile` SET `status`=? WHERE `user_id`=?")
            .bind(&status).bind(id).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(id)
    }

    async fn update_user(&self, auth: &AuthContext, cmd: UpdateUserCmd) -> AppResult<()> {
        validate_email(&cmd.email)?;
        if let Some(status) = cmd.status.as_deref() {
            validate_status(status)?;
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        let lock_users = sorted_ids(&[auth.user_id, cmd.user_id]);
        for &uid in &lock_users {
            sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' FOR UPDATE")
                .bind(uid).fetch_one(&mut *tx).await.map_err(db)?;
        }
        let previous = lock_user(&mut tx, auth, cmd.user_id).await?;
        if let Some(roles) = &cmd.role_ids {
            let requested = sorted_ids(roles);
            lock_assignments(&mut tx, &lock_users, &requested).await?;
        }
        Self::check_target_in_scope(&mut tx, auth, "system:user:edit", cmd.user_id).await?;
        Self::check_dept_in_scope(&mut tx, auth, "system:user:edit", cmd.dept_id).await?;
        let status = cmd.status.as_deref().unwrap_or(&previous);
        sqlx::query("UPDATE `sys_user` SET `dept_id`=?,`nick_name`=?,`email`=NULLIF(?,''),`phonenumber`=?,`sex`=?,`status`=?,
            `remark`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `user_id`=?")
            .bind(cmd.dept_id).bind(cmd.nick_name).bind(cmd.email).bind(cmd.phonenumber).bind(cmd.sex)
            .bind(status).bind(cmd.remark).bind(cmd.operator).bind(cmd.user_id).execute(&mut *tx).await.map_err(db)?;
        sqlx::query("UPDATE `dnsr1_user_profile` SET `status`=? WHERE `user_id`=?")
            .bind(status).bind(cmd.user_id).execute(&mut *tx).await.map_err(db)?;
        if let Some(roles) = &cmd.role_ids {
            assign_roles(&mut tx, auth, cmd.user_id, roles).await?;
        }
        if status != previous.as_str() || cmd.role_ids.is_some() {
            invalidate(&mut tx, cmd.user_id).await?;
        }
        tx.commit().await.map_err(db)
    }

    async fn delete_users(&self, auth: &AuthContext, user_ids: &[i64]) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let mut count = 0;
        let users = sorted_ids(user_ids);
        let mut all_lock = users.clone();
        all_lock.push(auth.user_id);
        let all_lock = sorted_ids(&all_lock);
        for &uid in &all_lock {
            sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' FOR UPDATE")
                .bind(uid).fetch_one(&mut *tx).await.map_err(db)?;
        }
        for &id in &users {
            lock_user(&mut tx, auth, id).await?;
        }
        lock_assignments(&mut tx, &all_lock, &[]).await?;
        for &id in &users {
            Self::check_target_in_scope(&mut tx, auth, "system:user:remove", id).await?;
        }
        for id in users {
            count += sqlx::query("UPDATE `sys_user` SET `del_flag`='2',`status`='1',`update_time`=UTC_TIMESTAMP(6) WHERE `user_id`=?")
                .bind(id).execute(&mut *tx).await.map_err(db)?.rows_affected();
            sqlx::query("UPDATE `dnsr1_user_profile` SET `status`='1' WHERE `user_id`=?")
                .bind(id).execute(&mut *tx).await.map_err(db)?;
            invalidate(&mut tx, id).await?;
            sqlx::query("DELETE FROM `sys_user_role` WHERE `user_id`=?").bind(id).execute(&mut *tx).await.map_err(db)?;
            sqlx::query("DELETE FROM `sys_user_post` WHERE `user_id`=?").bind(id).execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        Ok(count)
    }

    async fn change_user_status(
        &self,
        auth: &AuthContext,
        user_id: i64,
        status: &str,
    ) -> AppResult<()> {
        validate_status(status)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        for uid in sorted_ids(&[auth.user_id, user_id]) {
            sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' FOR UPDATE")
                .bind(uid).fetch_one(&mut *tx).await.map_err(db)?;
        }
        let previous = lock_user(&mut tx, auth, user_id).await?;
        Self::check_target_in_scope(&mut tx, auth, "system:user:edit", user_id).await?;
        sqlx::query("UPDATE `sys_user` SET `status`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `user_id`=?")
            .bind(status).bind(user_id).execute(&mut *tx).await.map_err(db)?;
        sqlx::query("UPDATE `dnsr1_user_profile` SET `status`=? WHERE `user_id`=?")
            .bind(status).bind(user_id).execute(&mut *tx).await.map_err(db)?;
        if status != previous.as_str() {
            invalidate(&mut tx, user_id).await?;
        }
        tx.commit().await.map_err(db)
    }

    async fn set_user_roles(
        &self,
        auth: &AuthContext,
        user_id: i64,
        role_ids: &[i64],
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let lock_users = sorted_ids(&[auth.user_id, user_id]);
        for &uid in &lock_users {
            sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' FOR UPDATE")
                .bind(uid).fetch_one(&mut *tx).await.map_err(db)?;
        }
        lock_user(&mut tx, auth, user_id).await?;
        let requested = sorted_ids(role_ids);
        lock_assignments(&mut tx, &lock_users, &requested).await?;
        Self::check_target_in_scope(&mut tx, auth, "system:user:edit", user_id).await?;
        assign_roles(&mut tx, auth, user_id, role_ids).await?;
        invalidate(&mut tx, user_id).await?;
        tx.commit().await.map_err(db)
    }

    async fn list_roles(
        &self,
        auth: &AuthContext,
        query: &RoleQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<RoleRecord>, u64)> {
        let mut s = Select::new("*", "FROM `sys_role` WHERE `del_flag`='0'");
        if auth.admin_scope() != TenantScope::PlatformAdmin {
            s.and("`role_id`=2");
        }
        s.text("`role_name` LIKE CONCAT('%',?,'%')", query.role_name.as_deref());
        s.text("`role_key` LIKE CONCAT('%',?,'%')", query.role_key.as_deref());
        s.text("`status`=?", query.status.as_deref());
        s.days("`create_time`>=?", "`create_time`<?", query.begin_time.as_deref(), query.end_time.as_deref())?;
        s.page(&self.pool, page, "`role_sort`,`role_id`", &[("roleSort","`role_sort`"),("roleId","`role_id`"),("createTime","`create_time`")]).await
    }

    async fn get_role(&self, auth: &AuthContext, role_id: i64) -> AppResult<Option<RoleRecord>> {
        if role_id != 2 {
            platform(auth)?;
        }
        let mut s = Select::new("*", "FROM `sys_role` WHERE `del_flag`='0'");
        s.number("`role_id`=?", role_id);
        s.one(&self.pool).await
    }

    async fn get_role_menu_ids(&self, role_id: i64) -> AppResult<Vec<i64>> {
        sqlx::query("SELECT `menu_id` FROM `sys_role_menu` WHERE `role_id`=? ORDER BY `menu_id`")
            .bind(role_id).fetch_all(&self.pool).await.map_err(db)?.iter()
            .map(|r| r.try_get(0).map_err(db)).collect()
    }

    async fn create_role(&self, auth: &AuthContext, cmd: UpsertRoleCmd) -> AppResult<i64> {
        platform(auth)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let result = sqlx::query("INSERT INTO `sys_role` (`role_name`,`role_key`,`role_sort`,`data_scope`,`menu_check_strictly`,
            `dept_check_strictly`,`status`,`remark`,`create_by`) VALUES (?,?,?,?,?,?,?,?,?)")
            .bind(&cmd.role_name).bind(&cmd.role_key).bind(&cmd.role_sort).bind(&cmd.data_scope)
            .bind(&cmd.menu_check_strictly).bind(&cmd.dept_check_strictly).bind(&cmd.status).bind(&cmd.remark)
            .bind(&cmd.operator)
            .execute(&mut *tx).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        assign_menus(&mut tx, id, &cmd.menu_ids).await?;
        tx.commit().await.map_err(db)?;
        Ok(id)
    }

    async fn update_role(&self, auth: &AuthContext, cmd: UpsertRoleCmd) -> AppResult<()> {
        platform(auth)?;
        let id = required(cmd.role_id)?;
        if id == 1 || (id == 2 && cmd.role_key != "common") {
            return Err(forbidden());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        let users = lock_role_users(&mut tx, &[id]).await?;
        sqlx::query("UPDATE `sys_role` SET `role_name`=?,`role_key`=?,`role_sort`=?,`data_scope`=?,`menu_check_strictly`=?,
            `dept_check_strictly`=?,`status`=?,`remark`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `role_id`=?")
            .bind(&cmd.role_name).bind(&cmd.role_key).bind(&cmd.role_sort).bind(&cmd.data_scope)
            .bind(&cmd.menu_check_strictly).bind(&cmd.dept_check_strictly).bind(&cmd.status).bind(&cmd.remark)
            .bind(&cmd.operator).bind(id)
            .execute(&mut *tx).await.map_err(db)?;
        assign_menus(&mut tx, id, &cmd.menu_ids).await?;
        invalidate_role(&mut tx, &users).await?;
        tx.commit().await.map_err(db)
    }

    async fn delete_roles(&self, auth: &AuthContext, role_ids: &[i64]) -> AppResult<u64> {
        platform(auth)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let mut count = 0;
        let roles = sorted_ids(role_ids);
        if roles.iter().any(|&id| id <= 2) {
            return Err(forbidden());
        }
        let users = lock_role_users(&mut tx, &roles).await?;
        for id in roles {
            count += sqlx::query("UPDATE `sys_role` SET `del_flag`='2' WHERE `role_id`=? AND `del_flag`='0'")
                .bind(id).execute(&mut *tx).await.map_err(db)?.rows_affected();
            sqlx::query("DELETE FROM `sys_user_role` WHERE `role_id`=?").bind(id).execute(&mut *tx).await.map_err(db)?;
            sqlx::query("DELETE FROM `sys_role_menu` WHERE `role_id`=?").bind(id).execute(&mut *tx).await.map_err(db)?;
            sqlx::query("DELETE FROM `sys_role_dept` WHERE `role_id`=?").bind(id).execute(&mut *tx).await.map_err(db)?;
        }
        invalidate_role(&mut tx, &users).await?;
        tx.commit().await.map_err(db)?;
        Ok(count)
    }

    async fn change_role_status(
        &self,
        auth: &AuthContext,
        role_id: i64,
        status: &str,
    ) -> AppResult<()> {
        platform(auth)?;
        if role_id == 1 {
            return Err(forbidden());
        }
        validate_status(status)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let users = lock_role_users(&mut tx, &[role_id]).await?;
        let changed = sqlx::query("UPDATE `sys_role` SET `status`=?,`update_time`=UTC_TIMESTAMP(6)
            WHERE `role_id`=? AND `del_flag`='0' AND `status`<>?")
            .bind(status).bind(role_id).bind(status).execute(&mut *tx).await.map_err(db)?;
        if changed.rows_affected() == 1 {
            invalidate_role(&mut tx, &users).await?;
        }
        tx.commit().await.map_err(db)
    }

    async fn list_menus(&self, auth: &AuthContext, query: &MenuQuery) -> AppResult<Vec<MenuRecord>> {
        let mut s = if auth.admin_scope() == TenantScope::PlatformAdmin {
            Select::new("m.*", "FROM `sys_menu` m WHERE 1=1")
        } else {
            accessible_menus(auth.user_id, false)
        };
        s.and("m.menu_id NOT IN (3300,3301)");
        s.text("m.`menu_name` LIKE CONCAT('%',?,'%')", query.menu_name.as_deref());
        s.text("m.`status`=?", query.status.as_deref());
        s.all(&self.pool, "m.`parent_id`,m.`order_num`,m.`menu_id`").await
    }

    async fn get_menu(&self, auth: &AuthContext, menu_id: i64) -> AppResult<Option<MenuRecord>> {
        let mut s = if auth.admin_scope() == TenantScope::PlatformAdmin {
            Select::new("m.*", "FROM `sys_menu` m WHERE 1=1")
        } else {
            accessible_menus(auth.user_id, false)
        };
        s.number("m.`menu_id`=?", menu_id);
        s.one(&self.pool).await
    }

    async fn create_menu(&self, auth: &AuthContext, cmd: UpsertMenuCmd) -> AppResult<i64> {
        platform(auth)?;
        let result = sqlx::query("INSERT INTO `sys_menu` (`parent_id`,`menu_name`,`order_num`,`path`,`component`,`query`,
            `route_name`,`is_frame`,`is_cache`,`menu_type`,`visible`,`status`,`perms`,`icon`,`remark`,
            `create_by`) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(&cmd.parent_id).bind(&cmd.menu_name).bind(&cmd.order_num).bind(&cmd.path)
            .bind(&cmd.component).bind(&cmd.query).bind(&cmd.route_name).bind(&cmd.is_frame)
            .bind(&cmd.is_cache).bind(&cmd.menu_type).bind(&cmd.visible).bind(&cmd.status)
            .bind(&cmd.perms).bind(&cmd.icon).bind(&cmd.remark).bind(&cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        Ok(id)
    }

    async fn update_menu(&self, auth: &AuthContext, cmd: UpsertMenuCmd) -> AppResult<()> {
        platform(auth)?;
        let id = required(cmd.menu_id)?;
        if id == cmd.parent_id {
            return Err(AppError::BadRequest("菜单不能以自身为父级".into()));
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        let users = lock_menu_scope(&mut tx, id).await?;
        sqlx::query("UPDATE `sys_menu` SET `parent_id`=?,`menu_name`=?,`order_num`=?,`path`=?,`component`=?,
            `query`=?,`route_name`=?,`is_frame`=?,`is_cache`=?,`menu_type`=?,`visible`=?,`status`=?,
            `perms`=?,`icon`=?,`remark`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `menu_id`=?")
            .bind(&cmd.parent_id).bind(&cmd.menu_name).bind(&cmd.order_num).bind(&cmd.path)
            .bind(&cmd.component).bind(&cmd.query).bind(&cmd.route_name).bind(&cmd.is_frame)
            .bind(&cmd.is_cache).bind(&cmd.menu_type).bind(&cmd.visible).bind(&cmd.status)
            .bind(&cmd.perms).bind(&cmd.icon).bind(&cmd.remark).bind(&cmd.operator)
            .bind(id)
            .execute(&mut *tx).await.map_err(db)?;
        invalidate_role(&mut tx, &users).await?;
        tx.commit().await.map_err(db)
    }

    async fn delete_menu(&self, auth: &AuthContext, menu_id: i64) -> AppResult<()> {
        platform(auth)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let users = lock_menu_scope(&mut tx, menu_id).await?;
        if sqlx::query("SELECT `menu_id` FROM `sys_menu` WHERE `parent_id`=? LIMIT 1 FOR UPDATE")
            .bind(menu_id).fetch_optional(&mut *tx).await.map_err(db)?.is_some() {
            return Err(AppError::Conflict("存在子菜单".into()));
        }
        sqlx::query("DELETE FROM `sys_role_menu` WHERE `menu_id`=?").bind(menu_id).execute(&mut *tx).await.map_err(db)?;
        sqlx::query("DELETE FROM `sys_menu` WHERE `menu_id`=?").bind(menu_id).execute(&mut *tx).await.map_err(db)?;
        invalidate_role(&mut tx, &users).await?;
        tx.commit().await.map_err(db)
    }

    async fn list_depts(&self, auth: &AuthContext) -> AppResult<Vec<DeptRecord>> {
        let _ = auth;
        Select::new("*", "FROM `sys_dept` WHERE `del_flag`='0'").all(&self.pool, "`parent_id`,`order_num`,`dept_id`").await
    }

    async fn get_dept(&self, dept_id: i64) -> AppResult<Option<DeptRecord>> {
        let mut s = Select::new("*", "FROM `sys_dept` WHERE `del_flag`='0'");
        s.number("`dept_id`=?", dept_id);
        s.one(&self.pool).await
    }

    async fn list_posts(&self, auth: &AuthContext, page: &PageQuery) -> AppResult<(Vec<PostRecord>, u64)> {
        let _ = auth;
        Select::new("*", "FROM `sys_post` WHERE 1=1").page(&self.pool, page, "`post_sort`,`post_id`", &[("postSort","`post_sort`")]).await
    }

    async fn list_dict_types(
        &self,
        query: &DictTypeQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DictTypeRecord>, u64)> {
        let mut s = Select::new("*", "FROM `sys_dict_type` WHERE 1=1");
        s.text("`dict_name` LIKE CONCAT('%',?,'%')", query.dict_name.as_deref());
        s.text("`dict_type` LIKE CONCAT('%',?,'%')", query.dict_type.as_deref());
        s.text("`status`=?", query.status.as_deref());
        s.days("`create_time`>=?", "`create_time`<?", query.begin_time.as_deref(), query.end_time.as_deref())?;
        s.page(&self.pool, page, "`dict_id`", &[("createTime","`create_time`"),("dictId","`dict_id`")]).await
    }

    async fn get_dict_type(&self, dict_id: i64) -> AppResult<Option<DictTypeRecord>> {
        let mut s = Select::new("*", "FROM `sys_dict_type` WHERE 1=1");
        s.number("`dict_id`=?", dict_id);
        s.one(&self.pool).await
    }

    async fn create_dict_type(&self, cmd: UpsertDictTypeCmd) -> AppResult<i64> {
        let result = sqlx::query("INSERT INTO `sys_dict_type` (`dict_name`,`dict_type`,`status`,`remark`,`create_by`) VALUES (?,
            ?,?,?,?)")
            .bind(&cmd.dict_name).bind(&cmd.dict_type).bind(&cmd.status).bind(&cmd.remark)
            .bind(&cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        Ok(id)
    }

    async fn update_dict_type(&self, cmd: UpsertDictTypeCmd) -> AppResult<()> {
        let id = required(cmd.dict_id)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let old: String = sqlx::query("SELECT `dict_type` FROM `sys_dict_type` WHERE `dict_id`=? FOR UPDATE")
            .bind(id).fetch_one(&mut *tx).await.map_err(db)?.try_get(0).map_err(db)?;
        sqlx::query("UPDATE `sys_dict_type` SET `dict_name`=?,`dict_type`=?,`status`=?,`remark`=?,`update_by`=?,
            `update_time`=UTC_TIMESTAMP(6) WHERE `dict_id`=?")
            .bind(&cmd.dict_name).bind(&cmd.dict_type).bind(&cmd.status).bind(&cmd.remark)
            .bind(&cmd.operator).bind(id)
            .execute(&mut *tx).await.map_err(db)?;
        sqlx::query("UPDATE `sys_dict_data` SET `dict_type`=? WHERE `dict_type`=?")
            .bind(cmd.dict_type).bind(old).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)
    }

    async fn delete_dict_types(&self, dict_ids: &[i64]) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let mut count = 0;
        for &id in dict_ids {
            if sqlx::query("SELECT d.`dict_code` FROM `sys_dict_data` d JOIN `sys_dict_type` t ON t.`dict_type`=d.`dict_type`
                WHERE t.`dict_id`=? LIMIT 1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await.map_err(db)?.is_some() {
                return Err(AppError::Conflict("字典仍有数据".into()));
            }
            count += sqlx::query("DELETE FROM `sys_dict_type` WHERE `dict_id`=?")
                .bind(id).execute(&mut *tx).await.map_err(db)?.rows_affected();
        }
        tx.commit().await.map_err(db)?;
        Ok(count)
    }

    async fn list_dict_data(
        &self,
        query: &DictDataQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<DictDataRecord>, u64)> {
        let mut s = Select::new("*", "FROM `sys_dict_data` WHERE 1=1");
        s.text("`dict_type`=?", query.dict_type.as_deref());
        s.text("`dict_label` LIKE CONCAT('%',?,'%')", query.dict_label.as_deref());
        s.text("`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "`dict_sort`,`dict_code`", &[("createTime","`create_time`"),("dictCode","`dict_code`")]).await
    }

    async fn create_dict_data(&self, cmd: UpsertDictDataCmd) -> AppResult<i64> {
        let result = sqlx::query("INSERT INTO `sys_dict_data` (`dict_sort`,`dict_label`,`dict_value`,`dict_type`,`css_class`,
            `list_class`,`is_default`,`status`,`remark`,`create_by`) VALUES (?,?,?,?,?,?,?,?,?,?)")
            .bind(&cmd.dict_sort).bind(&cmd.dict_label).bind(&cmd.dict_value).bind(&cmd.dict_type)
            .bind(&cmd.css_class).bind(&cmd.list_class).bind(&cmd.is_default).bind(&cmd.status)
            .bind(&cmd.remark).bind(&cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        Ok(id)
    }

    async fn update_dict_data(&self, cmd: UpsertDictDataCmd) -> AppResult<()> {
        let id = required(cmd.dict_code)?;
        sqlx::query("UPDATE `sys_dict_data` SET `dict_sort`=?,`dict_label`=?,`dict_value`=?,`dict_type`=?,`css_class`=?,
            `list_class`=?,`is_default`=?,`status`=?,`remark`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `dict_code`=?")
            .bind(&cmd.dict_sort).bind(&cmd.dict_label).bind(&cmd.dict_value).bind(&cmd.dict_type)
            .bind(&cmd.css_class).bind(&cmd.list_class).bind(&cmd.is_default).bind(&cmd.status)
            .bind(&cmd.remark).bind(&cmd.operator).bind(id)
            .execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn delete_dict_data(&self, dict_codes: &[i64]) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let mut count = 0;
        for &id in dict_codes {
            count += sqlx::query("DELETE FROM `sys_dict_data` WHERE `dict_code`=?")
                .bind(id).execute(&mut *tx).await.map_err(db)?.rows_affected();
        }
        tx.commit().await.map_err(db)?;
        Ok(count)
    }

    async fn list_configs(
        &self,
        query: &ConfigQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<SysConfigRecord>, u64)> {
        let mut s = Select::new("*", "FROM `sys_config` WHERE 1=1");
        s.text("`config_name` LIKE CONCAT('%',?,'%')", query.config_name.as_deref());
        s.text("`config_key` LIKE CONCAT('%',?,'%')", query.config_key.as_deref());
        s.text("`config_type`=?", query.config_type.as_deref());
        s.days("`create_time`>=?", "`create_time`<?", query.begin_time.as_deref(), query.end_time.as_deref())?;
        s.page(&self.pool, page, "`config_id`", &[("createTime","`create_time`"),("configId","`config_id`")]).await
    }

    async fn get_config_by_id(&self, config_id: i64) -> AppResult<Option<SysConfigRecord>> {
        let mut s = Select::new("*", "FROM `sys_config` WHERE 1=1");
        s.number("`config_id`=?", config_id);
        s.one(&self.pool).await
    }

    async fn create_config(&self, cmd: UpsertConfigCmd) -> AppResult<i64> {
        let result = sqlx::query("INSERT INTO `sys_config` (`config_name`,`config_key`,`config_value`,`config_type`,`remark`,
            `create_by`) VALUES (?,?,?,?,?,?)")
            .bind(&cmd.config_name).bind(&cmd.config_key).bind(&cmd.config_value).bind(&cmd.config_type)
            .bind(&cmd.remark).bind(&cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        Ok(id)
    }

    async fn update_config(&self, cmd: UpsertConfigCmd) -> AppResult<()> {
        let id = required(cmd.config_id)?;
        sqlx::query("UPDATE `sys_config` SET `config_name`=?,`config_key`=?,`config_value`=?,`config_type`=?,
            `remark`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `config_id`=?")
            .bind(&cmd.config_name).bind(&cmd.config_key).bind(&cmd.config_value).bind(&cmd.config_type)
            .bind(&cmd.remark).bind(&cmd.operator).bind(id)
            .execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn delete_configs(&self, config_ids: &[i64]) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let mut count = 0;
        for &id in config_ids {
            count += sqlx::query("DELETE FROM `sys_config` WHERE `config_id`=? AND `config_type`<>'Y'")
                .bind(id).execute(&mut *tx).await.map_err(db)?.rows_affected();
        }
        tx.commit().await.map_err(db)?;
        Ok(count)
    }

    async fn get_dict_data_by_type(&self, dict_type: &str) -> AppResult<Vec<DictDataRecord>> {
        let rows = sqlx::query("SELECT * FROM `sys_dict_data` WHERE `dict_type`=? AND `status`='0' ORDER BY `dict_sort`,`dict_code`")
            .bind(dict_type).fetch_all(&self.pool).await.map_err(db)?;
        rows.iter().map(DictDataRecord::decode).collect::<Result<_, _>>().map_err(db)
    }

    async fn get_config_value_by_key(&self, config_key: &str) -> AppResult<Option<String>> {
        sqlx::query("SELECT `config_value` FROM `sys_config` WHERE `config_key`=?").bind(config_key)
            .fetch_optional(&self.pool).await.map_err(db)?.map(|r| r.try_get(0)).transpose().map_err(db)
    }

    async fn list_notices(
        &self,
        query: &NoticeQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<NoticeRecord>, u64)> {
        let mut s = Select::new("n.*,CAST(0 AS SIGNED) AS `is_read`", "FROM `sys_notice` n WHERE 1=1");
        s.text("n.`notice_title` LIKE CONCAT('%',?,'%')", query.notice_title.as_deref());
        s.text("n.`notice_type`=?", query.notice_type.as_deref());
        s.text("n.`create_by` LIKE CONCAT('%',?,'%')", query.create_by.as_deref());
        s.page(&self.pool, page, "n.`top_flag` DESC,n.`notice_id` DESC", &[("createTime","n.`create_time`")]).await
    }

    async fn list_user_notices(
        &self,
        user_id: i64,
        page: &PageQuery,
    ) -> AppResult<(Vec<NoticeRecord>, u64, u64)> {
        let (rows, total) = notices(user_id).page(&self.pool, page, "n.`top_flag` DESC,n.`notice_id` DESC", &[]).await?;
        let unread = sqlx::query("SELECT CAST(COUNT(*) AS UNSIGNED) FROM `sys_notice` n WHERE n.`status`='0'
            AND (n.`publish_time` IS NULL OR n.`publish_time`<=UTC_TIMESTAMP(6))
            AND NOT EXISTS (SELECT 1 FROM `sys_notice_read` nr WHERE nr.`notice_id`=n.`notice_id` AND nr.`user_id`=?)")
            .bind(user_id).fetch_one(&self.pool).await.map_err(db)?.try_get(0).map_err(db)?;
        Ok((rows, total, unread))
    }

    async fn get_popup_notice(&self, user_id: i64, register_only: bool) -> AppResult<Option<NoticeRecord>> {
        let mut s = notices(user_id);
        s.and(if register_only { "n.`register_popup_flag`=1" } else { "n.`popup_flag`=1" });
        s.and("(nr.`notice_id` IS NULL OR (n.`popup_daily_flag`=1 AND DATE(nr.`read_time` + INTERVAL 8 HOUR)<DATE(UTC_TIMESTAMP() + INTERVAL 8 HOUR)))");
        let mut rows = s.all(&self.pool, "n.`top_flag` DESC,n.`notice_id` DESC LIMIT 1").await?;
        Ok(rows.pop())
    }

    async fn mark_notice_read(&self, user_id: i64, notice_id: i64) -> AppResult<()> {
        sqlx::query("INSERT INTO `sys_notice_read` (`user_id`,`notice_id`,`read_time`)
            SELECT ?,`notice_id`,UTC_TIMESTAMP(6) FROM `sys_notice` WHERE `notice_id`=? AND `status`='0' AND (`publish_time` IS NULL OR `publish_time`<=UTC_TIMESTAMP(6))
            ON DUPLICATE KEY UPDATE `read_time`=UTC_TIMESTAMP(6)")
            .bind(user_id).bind(notice_id).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn list_oper_logs(
        &self,
        query: &OperLogQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<OperLogRecord>, u64)> {
        let mut s = Select::new("*", "FROM `sys_oper_log` WHERE 1=1");
        s.text("`title` LIKE CONCAT('%',?,'%')", query.title.as_deref());
        s.text("`oper_name` LIKE CONCAT('%',?,'%')", query.oper_name.as_deref());
        if let Some(value) = query.business_type {
            s.number("`business_type`=?", value.into());
        }
        if let Some(value) = query.status {
            s.number("`status`=?", value.into());
        }
        s.days("`oper_time`>=?", "`oper_time`<?", query.begin_time.as_deref(), query.end_time.as_deref())?;
        s.page(&self.pool, page, "`oper_id` DESC", &[("operTime","`oper_time`"),("costTime","`cost_time`")]).await
    }

    async fn insert_oper_log(&self, log: OperLogRecord) -> AppResult<()> {
        sqlx::query("INSERT INTO `sys_oper_log` (`title`,`business_type`,`method`,`request_method`,`operator_type`,`oper_name`,
            `dept_name`,`oper_url`,`oper_ip`,`oper_location`,`oper_param`,`json_result`,`status`,`error_msg`,`oper_time`,`cost_time`)
            VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,COALESCE(?,UTC_TIMESTAMP(6)),?)")
            .bind(log.title).bind(log.business_type).bind(log.method).bind(log.request_method).bind(log.operator_type)
            .bind(log.oper_name).bind(log.dept_name).bind(log.oper_url).bind(log.oper_ip).bind(log.oper_location)
            .bind(log.oper_param).bind(log.json_result).bind(log.status).bind(log.error_msg)
            .bind(log.oper_time.map(|t| t.naive_utc())).bind(log.cost_time).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn clean_oper_logs(&self) -> AppResult<()> {
        sqlx::query("DELETE FROM `sys_oper_log`").execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn list_login_infos(
        &self,
        query: &LoginInfoQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<LoginInfoRecord>, u64)> {
        let mut s = Select::new("*", "FROM `sys_logininfor` WHERE 1=1");
        s.text("`ipaddr` LIKE CONCAT('%',?,'%')", query.ipaddr.as_deref());
        s.text("`user_name` LIKE CONCAT('%',?,'%')", query.user_name.as_deref());
        s.text("`status`=?", query.status.as_deref());
        s.days("`login_time`>=?", "`login_time`<?", query.begin_time.as_deref(), query.end_time.as_deref())?;
        s.page(&self.pool, page, "`info_id` DESC", &[("loginTime","`login_time`"),("userName","`user_name`")]).await
    }

    async fn insert_login_info(&self, info: LoginInfoRecord) -> AppResult<()> {
        sqlx::query("INSERT INTO `sys_logininfor` (`user_name`,`ipaddr`,`login_location`,`browser`,`os`,`status`,`msg`,`login_time`)
            VALUES (?,?,?,?,?,?,?,COALESCE(?,UTC_TIMESTAMP(6)))")
            .bind(info.user_name).bind(info.ipaddr).bind(info.login_location).bind(info.browser).bind(info.os)
            .bind(info.status).bind(info.msg).bind(info.login_time.map(|t| t.naive_utc())).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn clean_login_infos(&self) -> AppResult<()> {
        sqlx::query("DELETE FROM `sys_logininfor`").execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn get_or_init_user_profile(&self, user_id: i64) -> AppResult<UserProfileRecord> {
        let mut complete = profiles();
        complete.number("p.`user_id`=?", user_id);
        complete.and("a.`user_id` IS NOT NULL");
        if let Some(profile) = complete.one(&self.pool).await? {
            return Ok(profile);
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("SELECT `user_id` FROM `sys_user` WHERE `user_id`=? AND `del_flag`='0' FOR UPDATE")
            .bind(user_id).fetch_one(&mut *tx).await.map_err(db)?;
        sqlx::query("INSERT INTO `dnsr1_user_profile` (`user_id`,`tenant_id`) VALUES (?,0)
            ON DUPLICATE KEY UPDATE `tenant_id`=`tenant_id`")
            .bind(user_id).execute(&mut *tx).await.map_err(db)?;
        sqlx::query("INSERT INTO `dnsr1_point_account` (`user_id`) VALUES (?)
            ON DUPLICATE KEY UPDATE `user_id`=`user_id`")
            .bind(user_id).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        complete.one(&self.pool).await?.ok_or_else(|| AppError::NotFound("用户不存在".into()))
    }

    async fn get_user_member(&self, user_id: i64, tenant_id: i64) -> AppResult<Option<UserMemberRecord>> {
        let mut s = Select::new("m.*,g.`group_name`", "FROM `dnsr1_user_member` m
            JOIN `dnsr1_member_group` g ON g.`id`=m.`group_id` AND g.`tenant_id` IN (0,m.`tenant_id`)
            WHERE m.`status`='0' AND g.`status`='0' AND (m.`expire_time` IS NULL OR m.`expire_time`>UTC_TIMESTAMP(6))
            AND (m.`start_time` IS NULL OR m.`start_time`<=UTC_TIMESTAMP(6))");
        s.number("m.`user_id`=?", user_id);
        s.number("m.`tenant_id`=?", tenant_id);
        s.one(&self.pool).await
    }

    async fn get_member_group(&self, group_id: i64) -> AppResult<Option<MemberGroupRecord>> {
        let mut s = Select::new("*", "FROM `dnsr1_member_group` WHERE 1=1");
        s.number("`id`=?", group_id);
        s.one(&self.pool).await
    }

    async fn list_member_groups(&self, auth: &AuthContext, page: &PageQuery) -> AppResult<(Vec<MemberGroupRecord>, u64)> {
        let mut s = Select::new("*", "FROM `dnsr1_member_group` WHERE 1=1");
        s.tenant(auth.admin_scope(), "`tenant_id`=?");
        s.page(&self.pool, page, "`sort_order`,`id`", &[("groupName","`group_name`"),("sortOrder","`sort_order`")]).await
    }

    async fn get_tenant_by_id(&self, tenant_id: i64) -> AppResult<Option<TenantRecord>> {
        let mut s = Select::new("*", "FROM `dnsr1_tenant` WHERE `del_flag`='0'");
        s.number("`id`=?", tenant_id);
        s.one(&self.pool).await
    }

    async fn list_tenants(
        &self,
        auth: &AuthContext,
        query: &TenantQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<TenantRecord>, u64)> {
        let mut s = Select::new("*", "FROM `dnsr1_tenant` WHERE `del_flag`='0'");
        s.tenant(auth.admin_scope(), "`id`=?");
        s.text("`tenant_code` LIKE CONCAT('%',?,'%')", query.tenant_code.as_deref());
        s.text("`tenant_name` LIKE CONCAT('%',?,'%')", query.tenant_name.as_deref());
        s.text("`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "`id` DESC", &[("tenantName","`tenant_name`"),("createTime","`create_time`")]).await
    }

    async fn create_tenant(&self, auth: &AuthContext, cmd: UpsertTenantCmd) -> AppResult<i64> {
        platform(auth)?;
        let result = sqlx::query("INSERT INTO `dnsr1_tenant` (`owner_user_id`,`tenant_code`,`tenant_name`,`tenant_type`,
            `contact_name`,`contact_phone`,`bind_domain`,`expire_time`,`commission_rate`,`status`,
            `can_edit_site_info`,`can_bind_own_domain`,`can_manage_own_domains`,`can_config_payment`,
            `can_config_smtp`,`can_view_own_users`,`can_manage_own_users`,`can_view_orders`,`can_view_records`,
            `create_by`) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(&cmd.owner_user_id).bind(&cmd.tenant_code).bind(&cmd.tenant_name).bind(&cmd.tenant_type)
            .bind(&cmd.contact_name).bind(&cmd.contact_phone).bind(&cmd.bind_domain).bind(cmd.expire_time.map(|t| t.naive_utc()))
            .bind(&cmd.commission_rate).bind(&cmd.status).bind(&cmd.can_edit_site_info).bind(&cmd.can_bind_own_domain)
            .bind(&cmd.can_manage_own_domains).bind(&cmd.can_config_payment).bind(&cmd.can_config_smtp).bind(&cmd.can_view_own_users)
            .bind(&cmd.can_manage_own_users).bind(&cmd.can_view_orders).bind(&cmd.can_view_records).bind(&cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        Ok(id)
    }

    async fn update_tenant(&self, auth: &AuthContext, cmd: UpsertTenantCmd) -> AppResult<()> {
        platform(auth)?;
        let id = required(cmd.id)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let was_active = lock_tenant_state(&mut tx, id).await?;
        sqlx::query("UPDATE `dnsr1_tenant` SET `owner_user_id`=?,`tenant_code`=?,`tenant_name`=?,`tenant_type`=?,
            `contact_name`=?,`contact_phone`=?,`bind_domain`=?,`expire_time`=?,`commission_rate`=?,
            `status`=?,`can_edit_site_info`=?,`can_bind_own_domain`=?,`can_manage_own_domains`=?,`can_config_payment`=?,
            `can_config_smtp`=?,`can_view_own_users`=?,`can_manage_own_users`=?,`can_view_orders`=?,
            `can_view_records`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `del_flag`='0'")
            .bind(&cmd.owner_user_id).bind(&cmd.tenant_code).bind(&cmd.tenant_name).bind(&cmd.tenant_type)
            .bind(&cmd.contact_name).bind(&cmd.contact_phone).bind(&cmd.bind_domain).bind(cmd.expire_time.map(|t| t.naive_utc()))
            .bind(&cmd.commission_rate).bind(&cmd.status).bind(&cmd.can_edit_site_info).bind(&cmd.can_bind_own_domain)
            .bind(&cmd.can_manage_own_domains).bind(&cmd.can_config_payment).bind(&cmd.can_config_smtp).bind(&cmd.can_view_own_users)
            .bind(&cmd.can_manage_own_users).bind(&cmd.can_view_orders).bind(&cmd.can_view_records).bind(&cmd.operator)
            .bind(id)
            .execute(&mut *tx).await.map_err(db)?;
        // A renewal must not bring sessions from an already expired tenant back to life.
        if !was_active || !lock_tenant_state(&mut tx, id).await? {
            invalidate_tenant(&mut tx, id).await?;
        }
        tx.commit().await.map_err(db)
    }

    async fn delete_tenant(&self, auth: &AuthContext, tenant_id: i64) -> AppResult<()> {
        platform(auth)?;
        let tenant_id = required(Some(tenant_id))?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let changed = sqlx::query("UPDATE `dnsr1_tenant` SET `del_flag`='2',`update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `del_flag`='0'")
            .bind(tenant_id).execute(&mut *tx).await.map_err(db)?;
        if changed.rows_affected() == 1 {
            invalidate_tenant(&mut tx, tenant_id).await?;
        }
        tx.commit().await.map_err(db)
    }

    async fn list_user_profiles(
        &self,
        auth: &AuthContext,
        query: &UserProfileQuery,
        page: &PageQuery,
    ) -> AppResult<(Vec<UserProfileRecord>, u64)> {
        let mut s = profiles();
        s.scope(auth.admin_scope(), "p.`tenant_id`=?", "p.`user_id`=?");
        s.text("u.`user_name` LIKE CONCAT('%',?,'%')", query.user_name.as_deref());
        s.text("u.`email` LIKE CONCAT('%',?,'%')", query.email.as_deref());
        s.text("p.`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "p.`user_id` DESC", &[("userName","u.`user_name`"),("userId","p.`user_id`")]).await
    }

    async fn dismiss_new_user_guide(&self, user_id: i64) -> AppResult<()> {
        sqlx::query("UPDATE `dnsr1_user_profile` SET `new_user_guide_dismissed`=1 WHERE `user_id`=?")
            .bind(user_id).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn list_site_messages(
        &self,
        auth: &AuthContext,
        page: &PageQuery,
    ) -> AppResult<(Vec<SiteMessageRecord>, u64)> {
        let mut s = Select::new("*", "FROM `dnsr1_site_message` WHERE 1=1");
        s.scope(auth.self_scope(), "`tenant_id`=?", "`user_id`=?");
        s.page(&self.pool, page, "`id` DESC", &[("createTime","`create_time`")]).await
    }

    async fn mark_site_message_read(&self, auth: &AuthContext, message_id: i64) -> AppResult<bool> {
        Ok(sqlx::query("UPDATE `dnsr1_site_message` SET `read_status`=1,`read_time`=UTC_TIMESTAMP(6)
            WHERE `id`=? AND `user_id`=? AND `tenant_id`=? AND `read_status`=0")
            .bind(message_id).bind(auth.user_id).bind(auth.tenant_id).execute(&self.pool).await.map_err(db)?.rows_affected() == 1)
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_names_and_email_addresses_are_disjoint() {
        assert!(validate_login("用户", "").is_ok());
        assert!(validate_login(&"名".repeat(30), "a+b@example.org").is_ok());
        for name in ["x", "a@b", " user", "1234567890123456789012345678901"] {
            assert!(validate_login(name, "").is_err());
        }
        for email in ["user", "@example.org", "a@b@c.org", "a@b..org", "a @b.org", "a@"] {
            assert!(validate_email(email).is_err());
        }
    }
}


pub(crate) async fn insert_registered_user(conn:&mut MySqlConnection,user_name:&str,email:&str,password_hash:&str)->AppResult<i64>{
        validate_login(user_name, email)?;
        require_install(conn).await?;
        let result = sqlx::query("INSERT INTO `sys_user` (`dept_id`,`user_name`,`nick_name`,`email`,`password`,`pwd_update_date`)
            VALUES (100,?,?,NULLIF(?,''),?,UTC_TIMESTAMP(6))")
            .bind(user_name).bind(user_name).bind(email).bind(password_hash).execute(&mut *conn).await.map_err(db)?;
        let id = inserted(result.last_insert_id())?;
        if id <= 1 {
            return Err(forbidden());
        }
        sqlx::query("SELECT `role_id` FROM `sys_role` WHERE `role_id`=2 AND `role_key`='common'
            AND `status`='0' AND `del_flag`='0' LOCK IN SHARE MODE").fetch_one(&mut *conn).await.map_err(db)?;
        sqlx::query("INSERT INTO `sys_user_role` (`user_id`,`role_id`) VALUES (?,2)")
            .bind(id).execute(&mut *conn).await.map_err(db)?;
        init_account(conn, id, 0).await?;
        crate::billing::register_bonus(conn, id).await?;
    Ok(id)
}
