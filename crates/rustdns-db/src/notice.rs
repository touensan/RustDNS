use crate::{MySqlRepo, db, rows::DecodeRow};
use rustdns_core::{AppError, AppResult, models::NoticeRecord};
use sqlx::{MySql, QueryBuilder};

impl MySqlRepo {
    pub async fn notice_detail(
        &self,
        id: i64,
        user: i64,
        published: bool,
    ) -> AppResult<Option<NoticeRecord>> {
        let row = sqlx::query("SELECT n.*,CAST(r.notice_id IS NOT NULL AS SIGNED) AS is_read
            FROM sys_notice n LEFT JOIN sys_notice_read r ON n.notice_id=r.notice_id AND r.user_id=?
            WHERE n.notice_id=? AND (?=0 OR (n.status='0' AND (n.publish_time IS NULL OR n.publish_time<=UTC_TIMESTAMP(6))))")
            .bind(user).bind(id).bind(published).fetch_optional(&self.pool).await.map_err(db)?;
        row.as_ref()
            .map(NoticeRecord::decode)
            .transpose()
            .map_err(db)
    }

    pub async fn save_notice(&self, n: &NoticeRecord) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        // Serialize popup selection even when the table has no published notices yet.
        if n.popup_flag || n.register_popup_flag {
            sqlx::query("SELECT user_id FROM sys_user WHERE user_id=1 FOR UPDATE")
                .fetch_one(&mut *tx)
                .await
                .map_err(db)?;
        }
        let time = n.publish_time.map(|t| t.naive_utc());
        if n.notice_id == 0 {
            sqlx::query(
                "INSERT INTO sys_notice (notice_title,notice_type,notice_content,status,popup_flag,
                register_popup_flag,popup_daily_flag,top_flag,publish_time,create_by,create_time)
                VALUES (?,?,?,?,?,?,?,?,COALESCE(?,UTC_TIMESTAMP(6)),?,UTC_TIMESTAMP(6))",
            )
            .bind(&n.notice_title)
            .bind(&n.notice_type)
            .bind(&n.notice_content)
            .bind(&n.status)
            .bind(n.popup_flag)
            .bind(n.register_popup_flag)
            .bind(n.popup_daily_flag)
            .bind(n.top_flag)
            .bind(time)
            .bind(&n.create_by)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        } else {
            if sqlx::query("SELECT notice_id FROM sys_notice WHERE notice_id=? FOR UPDATE")
                .bind(n.notice_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?
                .is_none()
            {
                return Err(AppError::NotFound("公告不存在".into()));
            }
            sqlx::query("UPDATE sys_notice SET notice_title=?,notice_type=?,notice_content=?,status=?,popup_flag=?,
                register_popup_flag=?,popup_daily_flag=?,top_flag=?,publish_time=COALESCE(?,UTC_TIMESTAMP(6)) WHERE notice_id=?")
                .bind(&n.notice_title).bind(&n.notice_type).bind(&n.notice_content).bind(&n.status)
                .bind(n.popup_flag).bind(n.register_popup_flag).bind(n.popup_daily_flag).bind(n.top_flag)
                .bind(time).bind(n.notice_id).execute(&mut *tx).await.map_err(db)?;
        }
        if n.popup_flag || n.register_popup_flag {
            sqlx::query("UPDATE sys_notice SET popup_flag=IF(?,0,popup_flag),
                register_popup_flag=IF(?,0,register_popup_flag)
                WHERE notice_id<>IF(?=0,LAST_INSERT_ID(),?) AND (popup_flag=1 OR register_popup_flag=1)")
                .bind(n.popup_flag).bind(n.register_popup_flag).bind(n.notice_id).bind(n.notice_id)
                .execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }

    pub async fn read_notice_batch(&self, user: i64, ids: &[i64]) -> AppResult<()> {
        let mut q = QueryBuilder::<MySql>::new(
            "INSERT INTO sys_notice_read (user_id,notice_id,read_time) SELECT ",
        );
        q.push_bind(user).push(
            ",notice_id,UTC_TIMESTAMP(6) FROM sys_notice WHERE status='0'
            AND (publish_time IS NULL OR publish_time<=UTC_TIMESTAMP(6)) AND notice_id IN (",
        );
        {
            let mut values = q.separated(",");
            for id in ids {
                values.push_bind(*id);
            }
        }
        q.push(") ON DUPLICATE KEY UPDATE read_time=UTC_TIMESTAMP(6)");
        q.build().execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    pub async fn delete_notices(&self, ids: &[i64]) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        for id in ids {
            let removed = sqlx::query("DELETE FROM sys_notice WHERE notice_id=?")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
            if removed.rows_affected() != 1 {
                return Err(AppError::NotFound("公告不存在".into()));
            }
            sqlx::query("DELETE FROM sys_notice_read WHERE notice_id=?")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        tx.commit().await.map_err(db)
    }

    pub async fn delete_monitor_entries(&self, login: bool, ids: &[i64]) -> AppResult<u64> {
        let mut q = QueryBuilder::<MySql>::new(if login {
            "DELETE FROM sys_logininfor WHERE info_id IN ("
        } else {
            "DELETE FROM sys_oper_log WHERE oper_id IN ("
        });
        {
            let mut values = q.separated(",");
            for id in ids {
                values.push_bind(*id);
            }
        }
        q.push(")");
        Ok(q.build()
            .execute(&self.pool)
            .await
            .map_err(db)?
            .rows_affected())
    }
}
