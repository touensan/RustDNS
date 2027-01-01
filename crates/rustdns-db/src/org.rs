//! Platform organization writes share the role/session lock order with user management.
use crate::{
    MySqlRepo, db,
    rows::DecodeRow,
    select::Select,
    system::{invalidate_role, lock_assignments, lock_role_users},
};
use rustdns_core::{
    AppError, AppResult, AuthContext, PageQuery,
    auth::TenantScope,
    models::{DeptRecord, PostRecord, UserRecord, UserView},
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeptInput {
    pub dept_id: Option<i64>,
    pub parent_id: i64,
    pub dept_name: String,
    pub order_num: i32,
    pub leader: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub status: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostInput {
    pub post_id: Option<i64>,
    pub post_name: String,
    pub post_code: String,
    pub post_sort: i32,
    pub status: String,
    pub remark: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleUsers {
    pub role_id: i64,
    pub user_name: Option<String>,
    pub phonenumber: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleScope {
    pub role_id: i64,
    pub data_scope: String,
    pub dept_check_strictly: bool,
    #[serde(default)]
    pub dept_ids: Vec<i64>,
}

fn invalid() -> AppError {
    AppError::BadRequest("组织管理参数无效".into())
}
fn conflict(msg: &str) -> AppError {
    AppError::Conflict(msg.into())
}
fn admin(a: &AuthContext) -> AppResult<()> {
    if a.admin_scope() != TenantScope::PlatformAdmin {
        return Err(AppError::Forbidden("仅平台管理员可管理组织".into()));
    }
    Ok(())
}
fn text_ok(v: &str, max: usize) -> bool {
    !v.trim().is_empty() && v.chars().count() <= max && !v.chars().any(char::is_control)
}
fn batch(ids: &[i64]) -> AppResult<Vec<i64>> {
    let set = ids.iter().copied().collect::<BTreeSet<_>>();
    if ids.is_empty() || ids.len() > 1000 || set.len() != ids.len() || ids.iter().any(|id| *id <= 0)
    {
        return Err(invalid());
    }
    Ok(set.into_iter().collect())
}

impl MySqlRepo {
    pub async fn org_members(
        &self,
        a: &AuthContext,
        q: &RoleUsers,
        p: &PageQuery,
        assigned: bool,
    ) -> AppResult<(Vec<UserView>, u64)> {
        admin(a)?;
        let mut s = Select::new("u.*", "FROM sys_user u WHERE u.del_flag='0'");
        s.number(if assigned {
            "EXISTS (SELECT 1 FROM sys_user_role ur WHERE ur.user_id=u.user_id AND ur.role_id=?)"
        } else {
            "NOT EXISTS (SELECT 1 FROM sys_user_role ur WHERE ur.user_id=u.user_id AND ur.role_id=?)"
        }, q.role_id);
        s.and("u.user_id<>1");
        s.text("u.user_name LIKE CONCAT('%',?,'%')", q.user_name.as_deref());
        s.text(
            "u.phonenumber LIKE CONCAT('%',?,'%')",
            q.phonenumber.as_deref(),
        );
        let (rows, total): (Vec<UserRecord>, u64) = s
            .page(
                &self.pool,
                p,
                "u.user_id",
                &[("userName", "u.user_name"), ("createTime", "u.create_time")],
            )
            .await?;
        Ok((
            rows.iter().map(|u| u.to_view(None, vec![])).collect(),
            total,
        ))
    }

    pub async fn org_assign(
        &self,
        a: &AuthContext,
        role: i64,
        ids: &[i64],
        grant: bool,
    ) -> AppResult<()> {
        admin(a)?;
        let users = batch(ids)?;
        if role <= 1 || users.contains(&1) {
            return Err(invalid());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        for id in &users {
            sqlx::query("SELECT user_id FROM sys_user WHERE user_id=? AND del_flag='0' FOR UPDATE")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
        }
        let requested = [role];
        lock_assignments(&mut tx, &users, if grant { &requested } else { &[] }).await?;
        let key: String = sqlx::query_scalar(
            "SELECT role_key FROM sys_role WHERE role_id=? AND del_flag='0' FOR UPDATE",
        )
        .bind(role)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        if key.eq_ignore_ascii_case("admin") {
            return Err(invalid());
        }
        let mut changed = Vec::new();
        for id in users {
            let present = sqlx::query(
                "SELECT role_id FROM sys_user_role WHERE user_id=? AND role_id=? FOR UPDATE",
            )
            .bind(id)
            .bind(role)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db)?
            .is_some();
            if present == grant {
                continue;
            }
            sqlx::query(if grant {
                "INSERT INTO sys_user_role(user_id,role_id) VALUES(?,?)"
            } else {
                "DELETE FROM sys_user_role WHERE user_id=? AND role_id=?"
            })
            .bind(id)
            .bind(role)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
            changed.push(id);
        }
        invalidate_role(&mut tx, &changed).await?;
        tx.commit().await.map_err(db)
    }

    pub async fn org_scope(&self, a: &AuthContext, c: RoleScope) -> AppResult<()> {
        admin(a)?;
        if c.role_id <= 1 || !matches!(c.data_scope.as_str(), "1" | "2" | "3" | "4" | "5") {
            return Err(invalid());
        }
        let depts = if c.data_scope == "2" && !c.dept_ids.is_empty() {
            batch(&c.dept_ids)?
        } else {
            vec![]
        };
        let mut tx = self.pool.begin().await.map_err(db)?;
        let users = lock_role_users(&mut tx, &[c.role_id]).await?;
        for id in &depts {
            sqlx::query("SELECT dept_id FROM sys_dept WHERE dept_id=? AND del_flag='0' FOR UPDATE")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
        }
        sqlx::query("UPDATE sys_role SET data_scope=?,dept_check_strictly=?,update_by=?,update_time=UTC_TIMESTAMP(6) WHERE role_id=?")
            .bind(&c.data_scope).bind(c.dept_check_strictly).bind(&a.user_name).bind(c.role_id).execute(&mut *tx).await.map_err(db)?;
        sqlx::query("DELETE FROM sys_role_dept WHERE role_id=?")
            .bind(c.role_id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        for id in depts {
            sqlx::query("INSERT INTO sys_role_dept(role_id,dept_id) VALUES(?,?)")
                .bind(c.role_id)
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        invalidate_role(&mut tx, &users).await?;
        tx.commit().await.map_err(db)
    }

    pub async fn org_checked(
        &self,
        a: &AuthContext,
        role: i64,
        strict: bool,
    ) -> AppResult<Vec<i64>> {
        admin(a)?;
        sqlx::query_scalar(
            "SELECT d.dept_id FROM sys_dept d JOIN sys_role_dept rd ON d.dept_id=rd.dept_id
            WHERE rd.role_id=? AND d.del_flag='0' AND (?=0 OR NOT EXISTS
            (SELECT 1 FROM sys_dept c JOIN sys_role_dept m ON m.dept_id=c.dept_id
             WHERE m.role_id=rd.role_id AND c.parent_id=d.dept_id AND c.del_flag='0'))
            ORDER BY d.parent_id,d.order_num,d.dept_id",
        )
        .bind(role)
        .bind(strict)
        .fetch_all(&self.pool)
        .await
        .map_err(db)
    }

    pub async fn org_post(&self, a: &AuthContext, id: i64) -> AppResult<Option<PostRecord>> {
        admin(a)?;
        let mut s = Select::new("*", "FROM sys_post WHERE 1=1");
        s.number("post_id=?", id);
        s.one(&self.pool).await
    }

    pub async fn org_list_posts_filtered(
        &self,
        a: &AuthContext,
        post_name: Option<&str>,
        post_code: Option<&str>,
        status: Option<&str>,
        p: &PageQuery,
    ) -> AppResult<(Vec<PostRecord>, u64)> {
        admin(a)?;
        let mut s = Select::new("*", "FROM sys_post WHERE 1=1");
        s.text("post_name LIKE CONCAT('%',?,'%')", post_name);
        s.text("post_code LIKE CONCAT('%',?,'%')", post_code);
        s.text("status=?", status);
        s.page(&self.pool, p, "post_sort,post_id", &[("postSort", "post_sort")])
            .await
    }

    pub async fn org_save_post(&self, a: &AuthContext, c: PostInput) -> AppResult<()> {
        admin(a)?;
        if !text_ok(&c.post_name, 50)
            || !text_ok(&c.post_code, 64)
            || c.post_sort < 0
            || !matches!(c.status.as_str(), "0" | "1")
            || c.remark.as_ref().is_some_and(|v| v.chars().count() > 255)
        {
            return Err(invalid());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        if let Some(id) = c.post_id {
            sqlx::query("SELECT post_id FROM sys_post WHERE post_id=? FOR UPDATE")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
        }
        if sqlx::query("SELECT post_id FROM sys_post WHERE (post_name=? OR post_code=?) AND post_id<>? FOR UPDATE")
            .bind(&c.post_name).bind(&c.post_code).bind(c.post_id.unwrap_or(0)).fetch_optional(&mut *tx).await.map_err(db)?.is_some(){
            return Err(conflict("岗位名称或编码重复"));
        }
        let mut stmt=sqlx::query(if c.post_id.is_some(){
            "UPDATE sys_post SET post_name=?,post_code=?,post_sort=?,status=?,remark=? WHERE post_id=?"
        }else{"INSERT INTO sys_post(post_name,post_code,post_sort,status,remark) VALUES(?,?,?,?,?)"})
            .bind(c.post_name).bind(c.post_code).bind(c.post_sort).bind(c.status).bind(c.remark);
        if let Some(id) = c.post_id {
            stmt = stmt.bind(id);
        }
        stmt.execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn org_delete_posts(&self, a: &AuthContext, ids: &[i64]) -> AppResult<()> {
        admin(a)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        for id in batch(ids)? {
            sqlx::query("SELECT post_id FROM sys_post WHERE post_id=? FOR UPDATE")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
            if sqlx::query("SELECT user_id FROM sys_user_post WHERE post_id=? FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?
                .is_some()
            {
                return Err(conflict("岗位已分配给用户"));
            }
            sqlx::query("DELETE FROM sys_post WHERE post_id=?")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }

    pub async fn org_save_dept(&self, a: &AuthContext, c: DeptInput) -> AppResult<()> {
        admin(a)?;
        if c.order_num < 0
            || c.parent_id < 0
            || !text_ok(&c.dept_name, 30)
            || !matches!(c.status.as_str(), "0" | "1")
            || c.email
                .as_ref()
                .is_some_and(|s| !s.is_empty() && (!s.contains('@') || !text_ok(s, 50)))
            || c.phone.as_ref().is_some_and(|s| s.chars().count() > 11)
            || c.leader.as_ref().is_some_and(|s| s.chars().count() > 20)
        {
            return Err(invalid());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        // Lock the entire small hierarchy before checking a move. Concurrent reparenting
        // must never generate a cycle or leave a stale descendant path.
        let rows =
            sqlx::query("SELECT * FROM sys_dept WHERE del_flag='0' ORDER BY dept_id FOR UPDATE")
                .fetch_all(&mut *tx)
                .await
                .map_err(db)?
                .iter()
                .map(DeptRecord::decode)
                .collect::<Result<Vec<_>, _>>()
                .map_err(db)?;
        let find = |id| {
            rows.iter()
                .find(|r| r.dept_id == id)
                .ok_or_else(|| AppError::NotFound("部门不存在".into()))
        };
        let current = c.dept_id.map(find).transpose()?;
        let path = if c.parent_id == 0 {
            if current.is_none_or(|d| d.parent_id != 0) {
                return Err(invalid());
            }
            "0".to_string()
        } else {
            let parent = find(c.parent_id)?;
            if parent.status != "0"
                && (c.status == "0" || current.is_none_or(|d| d.parent_id != parent.dept_id))
            {
                return Err(conflict("上级部门已停用"));
            }
            format!("{},{}", parent.ancestors, parent.dept_id)
        };
        if path.len() > 255
            || path.split(',').count() > 32
            || c.dept_id.is_some_and(|id| contains_id(&path, id))
        {
            return Err(invalid());
        }
        if sqlx::query("SELECT dept_id FROM sys_dept WHERE parent_id=? AND dept_name=? AND del_flag='0' AND dept_id<>? FOR UPDATE")
            .bind(c.parent_id).bind(&c.dept_name).bind(c.dept_id.unwrap_or(0)).fetch_optional(&mut *tx).await.map_err(db)?.is_some(){
            return Err(conflict("同一上级下部门名称重复"));
        }
        if let Some(old) = current {
            let prefix = format!("{},{}", old.ancestors, old.dept_id);
            for child in rows
                .iter()
                .filter(|r| contains_id(&r.ancestors, old.dept_id))
            {
                if c.status == "1" && child.status == "0" {
                    return Err(conflict("部门包含启用中的子部门"));
                }
                if old.parent_id == c.parent_id {
                    continue;
                }
                let suffix = child.ancestors.strip_prefix(&prefix).ok_or_else(invalid)?;
                let updated = format!("{},{}{}", path, old.dept_id, suffix);
                if updated.len() > 255 || updated.split(',').count() > 32 {
                    return Err(invalid());
                }
                sqlx::query("UPDATE sys_dept SET ancestors=? WHERE dept_id=?")
                    .bind(updated)
                    .bind(child.dept_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
            }
        }
        let mut stmt=sqlx::query(if current.is_some(){
            "UPDATE sys_dept SET parent_id=?,ancestors=?,dept_name=?,order_num=?,leader=?,phone=?,email=?,status=? WHERE dept_id=?"
        }else{
            "INSERT INTO sys_dept(parent_id,ancestors,dept_name,order_num,leader,phone,email,status) VALUES(?,?,?,?,?,?,?,?)"
        }).bind(c.parent_id).bind(path).bind(c.dept_name).bind(c.order_num)
            .bind(c.leader).bind(c.phone).bind(c.email).bind(c.status);
        if let Some(id) = c.dept_id {
            stmt = stmt.bind(id);
        }
        stmt.execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn org_delete_dept(&self, a: &AuthContext, id: i64) -> AppResult<()> {
        admin(a)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        let parent: i64 = sqlx::query_scalar(
            "SELECT parent_id FROM sys_dept WHERE dept_id=? AND del_flag='0' FOR UPDATE",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        if parent == 0 {
            return Err(conflict("不能删除根部门"));
        }
        for check in [
            "SELECT dept_id FROM sys_dept WHERE parent_id=? AND del_flag='0' LIMIT 1 FOR UPDATE",
            "SELECT user_id FROM sys_user WHERE dept_id=? AND del_flag='0' LIMIT 1 FOR UPDATE",
            "SELECT role_id FROM sys_role_dept WHERE dept_id=? LIMIT 1 FOR UPDATE",
        ] {
            if sqlx::query(check)
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?
                .is_some()
            {
                return Err(conflict("部门仍被子部门、用户或角色引用"));
            }
        }
        sqlx::query("UPDATE sys_dept SET del_flag='2' WHERE dept_id=?")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn org_sort(
        &self,
        a: &AuthContext,
        menu: bool,
        ids: &[i64],
        orders: &[i32],
    ) -> AppResult<()> {
        admin(a)?;
        if ids.len() != orders.len() || orders.iter().any(|v| *v < 0) {
            return Err(invalid());
        }
        batch(ids)?;
        let mut items: Vec<_> = ids.iter().copied().zip(orders.iter().copied()).collect();
        items.sort_unstable();
        let (lock, write) = if menu {
            (
                "SELECT menu_id FROM sys_menu WHERE menu_id=? FOR UPDATE",
                "UPDATE sys_menu SET order_num=? WHERE menu_id=?",
            )
        } else {
            (
                "SELECT dept_id FROM sys_dept WHERE dept_id=? AND del_flag='0' FOR UPDATE",
                "UPDATE sys_dept SET order_num=? WHERE dept_id=?",
            )
        };
        let mut tx = self.pool.begin().await.map_err(db)?;
        for (id, order) in items {
            sqlx::query(lock)
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
            sqlx::query(write)
                .bind(order)
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }
}

fn contains_id(path: &str, id: i64) -> bool {
    path.split(',').any(|part| part.parse::<i64>() == Ok(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_department_ancestry() {
        assert!(contains_id("0,100,101", 100));
        assert!(!contains_id("0,100,101", 10));
    }
    #[test]
    fn lock_order_and_invalid_batches() {
        assert_eq!(batch(&[9, 3, 7]).unwrap(), vec![3, 7, 9]);
        assert!(batch(&[9, 9]).is_err());
        assert!(batch(&[0]).is_err());
        assert!(batch(&[]).is_err());
    }
}
