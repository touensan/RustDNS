//! Commit one verified workbook as one unit. Never import roles or identity data.
use crate::{MySqlRepo, db, system};
use rustdns_core::{AppError, AppResult, AuthContext};
use sqlx::Row;

pub struct ImportUserRow {
    pub dept_id: Option<i64>,
    pub user_name: String,
    pub nick_name: String,
    pub email: Option<String>,
    pub phonenumber: Option<String>,
    pub sex: Option<String>,
    pub status: Option<String>,
    pub password_hash: String,
}

impl MySqlRepo {
    pub async fn import_accounts(
        &self,
        auth: &AuthContext,
        rows: Vec<ImportUserRow>,
        update: bool,
    ) -> AppResult<usize> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        system::require_install(&mut tx).await?;
        let count = rows.len();
        for c in rows {
            system::validate_login(&c.user_name, c.email.as_deref().unwrap_or(""))?;
            let existing = sqlx::query(
                "SELECT user_id FROM sys_user WHERE user_name=? AND del_flag='0' FOR UPDATE",
            )
            .bind(&c.user_name)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db)?;
            if let Some(row) = existing {
                if !update {
                    return Err(AppError::Conflict("用户已存在，导入已回滚".into()));
                }
                let id: i64 = row.try_get(0).map_err(db)?;
                let (tenant, _) = system::lock_target(&mut tx, auth, id).await?;
                if id <= 1
                    || id == auth.user_id
                    || tenant != auth.tenant_id
                    || sqlx::query(
                        "SELECT 1 FROM sys_user_role WHERE user_id=? AND role_id<>2 LIMIT 1 FOR UPDATE",
                    )
                    .bind(id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(db)?
                    .is_some()
                {
                    return Err(AppError::Forbidden(
                        "不能批量修改管理员、授权用户或其他租户".into(),
                    ));
                }
                // Preserve omitted or blank optional fields on update so a minimal
                // workbook never clears contact fields or reactivates disabled users.
                sqlx::query(
                    "UPDATE sys_user SET nick_name=?,email=COALESCE(?,email),phonenumber=COALESCE(?,phonenumber),\
                     sex=COALESCE(?,sex),status=COALESCE(?,status),update_by=?,update_time=UTC_TIMESTAMP(6) WHERE user_id=?",
                )
                .bind(&c.nick_name)
                .bind(c.email.as_deref())
                .bind(c.phonenumber.as_deref())
                .bind(c.sex.as_deref())
                .bind(c.status.as_deref())
                .bind(&auth.user_name)
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                if let Some(ref status) = c.status {
                    sqlx::query("UPDATE dnsr1_user_profile SET status=? WHERE user_id=?")
                        .bind(status)
                        .bind(id)
                        .execute(&mut *tx)
                        .await
                        .map_err(db)?;
                }
                system::invalidate(&mut tx, id).await?;
            } else {
                if let Some(dept) = c.dept_id {
                    if auth.tenant_id != 0
                        || sqlx::query(
                            "SELECT 1 FROM sys_dept WHERE dept_id=? AND del_flag='0' AND status='0' LOCK IN SHARE MODE",
                        )
                        .bind(dept)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(db)?
                        .is_none()
                    {
                        return Err(AppError::BadRequest("部门不可用".into()));
                    }
                }
                let email = c.email.as_deref().unwrap_or("");
                let phone = c.phonenumber.as_deref().unwrap_or("");
                let sex = c.sex.as_deref().unwrap_or("2");
                let status = c.status.as_deref().unwrap_or("0");
                let id = sqlx::query(
                    "INSERT INTO sys_user(dept_id,user_name,nick_name,email,phonenumber,sex,password,status,create_by,pwd_update_date) \
                     VALUES(?,?,?,NULLIF(?,''),?,?,?,?,?,UTC_TIMESTAMP(6))",
                )
                .bind(c.dept_id)
                .bind(&c.user_name)
                .bind(&c.nick_name)
                .bind(email)
                .bind(phone)
                .bind(sex)
                .bind(&c.password_hash)
                .bind(status)
                .bind(&auth.user_name)
                .execute(&mut *tx)
                .await
                .map_err(db)?
                .last_insert_id() as i64;
                system::assign_roles(&mut tx, auth, id, &[2]).await?;
                system::init_account(&mut tx, id, auth.tenant_id).await?;
                sqlx::query("UPDATE dnsr1_user_profile SET status=? WHERE user_id=?")
                    .bind(status)
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
            }
        }
        tx.commit().await.map_err(db)?;
        Ok(count)
    }
}
