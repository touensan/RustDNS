use async_trait::async_trait;
use rustdns_core::{auth::AuthContext, dns_models::*, error::{AppError, AppResult}, repos::ProxyRepo, response::PageQuery};
use sqlx::MySqlConnection;
use crate::{MySqlRepo, db, dns_write::{platform, scope}, select::Select};

fn nodes(auth: &AuthContext) -> Select {
    let mut s = Select::new("n.*", "FROM `dnsr1_proxy_node` n WHERE n.`del_flag`='0'");
    s.tenant(auth.admin_scope(), "n.`tenant_id`=?");
    s
}

fn sites(auth: &AuthContext) -> Select {
    let mut s = Select::new("s.*,n.`node_name`,r.`record_no`,r.`fqdn`,u.`user_name`",
        "FROM `dnsr1_proxy_site` s
        LEFT JOIN `dnsr1_proxy_node` n ON n.`id`=s.`node_id` AND n.`tenant_id`=s.`tenant_id`
        LEFT JOIN `dnsr1_dns_record` r ON r.`id`=s.`record_id` AND r.`tenant_id`=s.`tenant_id` AND r.`user_id`=s.`user_id`
        LEFT JOIN `dnsr1_user_profile` p ON p.`user_id`=s.`user_id` AND p.`tenant_id`=s.`tenant_id`
        LEFT JOIN `sys_user` u ON u.`user_id`=p.`user_id` WHERE s.`del_flag`='0'");
    s.tenant(auth.admin_scope(), "s.`tenant_id`=?");
    s
}

async fn refresh(conn: &mut MySqlConnection, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE `dnsr1_proxy_node` n SET `used_capacity`=(SELECT COUNT(*) FROM `dnsr1_proxy_site` s
        WHERE s.`node_id`=n.`id` AND s.`tenant_id`=n.`tenant_id` AND s.`del_flag`='0')
        WHERE n.`id`=? AND n.`del_flag`='0'").bind(id).execute(conn).await.map_err(db)?;
    Ok(())
}

#[async_trait]
impl ProxyRepo for MySqlRepo {

    async fn list_proxy_nodes(&self, auth: &AuthContext, query: &ProxyNodeQuery, page: &PageQuery) -> AppResult<(Vec<ProxyNodeRecord>, u64)> {
        let mut s = nodes(auth);
        s.text("n.`node_code` LIKE CONCAT('%',?,'%')", query.node_code.as_deref());
        s.text("n.`node_name` LIKE CONCAT('%',?,'%')", query.node_name.as_deref());
        s.text("n.`status`=?", query.status.as_deref());
        s.text("n.`health_status`=?", query.health_status.as_deref());
        s.page(&self.pool, page, "n.`id` DESC", &[]).await
    }

    async fn get_proxy_node(&self, auth: &AuthContext, id: i64) -> AppResult<Option<ProxyNodeRecord>> {
        let mut s = nodes(auth);
        s.number("n.`id`=?", id);
        s.one(&self.pool).await
    }

    async fn create_proxy_node(&self, auth: &AuthContext, cmd: UpsertProxyNodeCmd) -> AppResult<i64> {
        if !platform(auth) { return Err(AppError::Forbidden("仅平台管理员可管理代理节点".into())) }
        scope(auth, cmd.tenant_id)?;
        let result = sqlx::query("INSERT INTO `dnsr1_proxy_node` (`node_code`,`node_name`,`node_url`,`entry_host`,`bt_config_ref`,`capacity_limit`,`status`,`config_json`,`tenant_id`,`create_by`) VALUES (?,?,?,?,?,?,?,?,?,?)")
            .bind(cmd.node_code).bind(cmd.node_name).bind(cmd.node_url).bind(cmd.entry_host)
            .bind(cmd.bt_config_ref).bind(cmd.capacity_limit).bind(cmd.status).bind(cmd.config_json)
            .bind(cmd.tenant_id).bind(cmd.operator)
            .execute(&self.pool).await.map_err(db)?;
        Ok(result.last_insert_id() as i64)
    }

    async fn update_proxy_node(&self, auth: &AuthContext, cmd: UpsertProxyNodeCmd) -> AppResult<()> {
        if !platform(auth) { return Err(AppError::Forbidden("仅平台管理员可管理代理节点".into())) }
        scope(auth, cmd.tenant_id)?;
        let result = sqlx::query("UPDATE `dnsr1_proxy_node` SET `node_code`=?,`node_name`=?,`node_url`=?,`entry_host`=?,`bt_config_ref`=?,`capacity_limit`=?,`status`=?,`config_json`=?,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `tenant_id`=? AND `del_flag`='0'")
            .bind(cmd.node_code).bind(cmd.node_name).bind(cmd.node_url).bind(cmd.entry_host)
            .bind(cmd.bt_config_ref).bind(cmd.capacity_limit).bind(cmd.status).bind(cmd.config_json)
            .bind(cmd.operator).bind(cmd.id.ok_or_else(|| AppError::BadRequest("缺少节点编号".into()))?).bind(cmd.tenant_id)
            .execute(&self.pool).await.map_err(db)?;
        if result.rows_affected() == 0 { return Err(db(sqlx::Error::RowNotFound)) }
        Ok(())
    }

    async fn delete_proxy_node(&self, auth: &AuthContext, id: i64) -> AppResult<u64> {
        if !platform(auth) { return Err(AppError::Forbidden("仅平台管理员可管理代理节点".into())) }
        Ok(sqlx::query("UPDATE `dnsr1_proxy_node` n SET `del_flag`='2',`update_by`=?,`update_time`=UTC_TIMESTAMP(6)
            WHERE n.`id`=? AND n.`del_flag`='0' AND (? OR n.`tenant_id`=?) AND NOT EXISTS
            (SELECT 1 FROM `dnsr1_proxy_site` s WHERE s.`node_id`=n.`id` AND s.`del_flag`='0')")
            .bind(&auth.user_name).bind(id).bind(platform(auth)).bind(auth.tenant_id)
            .execute(&self.pool).await.map_err(db)?.rows_affected())
    }

    async fn update_proxy_node_health(&self, node_id: i64, health_status: &str, last_bt_status: &str, message: &str, operator: &str) -> AppResult<()> {
        sqlx::query("UPDATE `dnsr1_proxy_node` SET `health_status`=?,`last_bt_status`=?,`last_check_message`=LEFT(?,500),
            `last_check_time`=UTC_TIMESTAMP(6),`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=? AND `del_flag`='0'")
            .bind(health_status).bind(last_bt_status).bind(crate::audit_text(&message)).bind(operator).bind(node_id)
            .execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn list_proxy_sites(&self, auth: &AuthContext, query: &ProxySiteQuery, page: &PageQuery) -> AppResult<(Vec<ProxySiteRecord>, u64)> {
        let mut s = sites(auth);
        if let Some(id) = query.node_id { s.number("s.`node_id`=?", id); }
        if let Some(id) = query.record_id { s.number("s.`record_id`=?", id); }
        s.text("s.`access_domain` LIKE CONCAT('%',?,'%')", query.access_domain.as_deref());
        s.text("s.`status`=?", query.status.as_deref());
        s.page(&self.pool, page, "s.`id` DESC", &[]).await
    }

    async fn get_proxy_site(&self, auth: &AuthContext, id: i64) -> AppResult<Option<ProxySiteRecord>> {
        let mut s = sites(auth);
        s.number("s.`id`=?", id);
        s.one(&self.pool).await
    }

    async fn get_proxy_site_by_record(&self, auth: &AuthContext, record_id: i64) -> AppResult<Option<ProxySiteRecord>> {
        let mut s = sites(auth);
        s.number("s.`record_id`=?", record_id);
        s.one(&self.pool).await
    }

    async fn create_proxy_site(&self, auth: &AuthContext, cmd: CreateProxySiteCmd) -> AppResult<i64> {
        scope(auth, cmd.tenant_id)?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        sqlx::query("SELECT `id` FROM `dnsr1_dns_record` WHERE `id`=? AND `tenant_id`=? AND `user_id`=? AND `del_flag`='0' FOR UPDATE")
            .bind(cmd.record_id).bind(cmd.tenant_id).bind(cmd.user_id).fetch_one(&mut *tx).await.map_err(db)?;
        let cap: i32 = sqlx::query_scalar("SELECT `capacity_limit` FROM `dnsr1_proxy_node`
            WHERE `id`=? AND `tenant_id`=? AND `status`='0' AND `del_flag`='0' FOR UPDATE")
            .bind(cmd.node_id).bind(cmd.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
        let used: u64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS UNSIGNED) FROM `dnsr1_proxy_site`
            WHERE `node_id`=? AND `del_flag`='0'").bind(cmd.node_id).fetch_one(&mut *tx).await.map_err(db)?;
        if cap > 0 && used >= cap as u64 { return Err(AppError::Conflict("节点容量已满".into())) }
        // Carry forward a previously verified BT site ID only for the exact same record/tenant/node/site.
        let carried_bt_site_id: Option<i64> = sqlx::query_scalar("SELECT `bt_site_id` FROM `dnsr1_proxy_site`
            WHERE `record_id`=? AND `tenant_id`=? AND `node_id`=? AND `site_name`=?
              AND `del_flag`='2' AND `bt_site_id` IS NOT NULL ORDER BY `id` DESC LIMIT 1 FOR UPDATE")
            .bind(cmd.record_id).bind(cmd.tenant_id).bind(cmd.node_id).bind(&cmd.site_name)
            .fetch_optional(&mut *tx).await.map_err(db)?;
        let id = sqlx::query("INSERT INTO `dnsr1_proxy_site` (`mapping_no`,`record_id`,`active_record_id`,`user_id`,`tenant_id`,`node_id`,
            `bt_site_id`,`site_name`,`access_domain`,`origin_url`,`proxy_path`,`proxy_host_header`,`proxy_timeout_seconds`,`cache_enabled`,
            `ssl_enabled`,`force_https`,`rewrite_config_path`,`proxy_config`,`remark`,`create_by`)
            VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(cmd.mapping_no).bind(cmd.record_id).bind(cmd.record_id).bind(cmd.user_id).bind(cmd.tenant_id).bind(cmd.node_id)
            .bind(carried_bt_site_id).bind(cmd.site_name).bind(cmd.access_domain).bind(cmd.origin_url).bind(cmd.proxy_path).bind(cmd.proxy_host_header)
            .bind(cmd.proxy_timeout_seconds).bind(cmd.cache_enabled).bind(cmd.ssl_enabled).bind(cmd.force_https)
            .bind(cmd.rewrite_config_path).bind(cmd.proxy_config).bind(cmd.remark).bind(cmd.operator)
            .execute(&mut *tx).await.map_err(db)?.last_insert_id();
        refresh(&mut tx, cmd.node_id).await?;
        tx.commit().await.map_err(db)?;
        Ok(id as i64)
    }

    async fn update_proxy_site_state(&self, cmd: UpdateProxySiteStateCmd) -> AppResult<()> {
        sqlx::query("UPDATE `dnsr1_proxy_site` s SET `bt_site_id`=COALESCE(?,`bt_site_id`),`status`=?,`bind_status`=?,
            `proxy_status`=?,`last_action`=?,`last_success`=?,`last_message`=LEFT(?,500),`last_operation_id`=?,
            `last_action_time`=UTC_TIMESTAMP(6),`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE s.`id`=? AND s.`del_flag`='0'
            AND (? IS NULL OR EXISTS (SELECT 1 FROM `dnsr1_proxy_operation_log` l
                WHERE l.`id`=? AND l.`tenant_id`=s.`tenant_id` AND l.`proxy_site_id`=s.`id`))")
            .bind(cmd.bt_site_id).bind(cmd.status).bind(cmd.bind_status).bind(cmd.proxy_status).bind(cmd.last_action)
            .bind(cmd.last_success).bind(crate::audit_text(&cmd.last_message)).bind(cmd.last_operation_id).bind(cmd.operator).bind(cmd.site_id)
            .bind(cmd.last_operation_id).bind(cmd.last_operation_id).execute(&self.pool).await.map_err(db)?;
        Ok(())
    }

    async fn delete_proxy_site(&self, auth: &AuthContext, id: i64) -> AppResult<u64> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        let node: Option<i64> = sqlx::query_scalar("SELECT `node_id` FROM `dnsr1_proxy_site`
            WHERE `id`=? AND `del_flag`='0' AND (? OR `tenant_id`=?) FOR UPDATE")
            .bind(id).bind(platform(auth)).bind(auth.tenant_id).fetch_optional(&mut *tx).await.map_err(db)?;
        let Some(node) = node else { return Ok(0) };
        sqlx::query("UPDATE `dnsr1_proxy_site` SET `del_flag`='2',`active_record_id`=NULL,`update_by`=?,`update_time`=UTC_TIMESTAMP(6) WHERE `id`=?")
            .bind(&auth.user_name).bind(id).execute(&mut *tx).await.map_err(db)?;
        refresh(&mut tx, node).await?;
        tx.commit().await.map_err(db)?;
        Ok(1)
    }

    async fn refresh_node_used_capacity(&self, node_id: i64) -> AppResult<()> {
        let mut conn = self.pool.acquire().await.map_err(db)?;
        refresh(&mut conn, node_id).await
    }

    async fn insert_proxy_operation_log(&self, cmd: InsertProxyLogCmd) -> AppResult<i64> {
        let result = sqlx::query("INSERT INTO `dnsr1_proxy_operation_log`
            (`node_id`,`proxy_site_id`,`record_id`,`mapping_no`,`operation`,`request_payload`,`response_status`,`response_body`,
            `success`,`message`,`tenant_id`,`create_by`) SELECT ?,?,?,?,?,?,?,?,?,LEFT(?,500),?,? FROM DUAL
            WHERE (? IS NULL OR EXISTS (SELECT 1 FROM `dnsr1_proxy_node` WHERE `id`=? AND `tenant_id`=?))
            AND (? IS NULL OR EXISTS (SELECT 1 FROM `dnsr1_proxy_site` WHERE `id`=? AND `tenant_id`=?))
            AND (? IS NULL OR EXISTS (SELECT 1 FROM `dnsr1_dns_record` WHERE `id`=? AND `tenant_id`=?))")
            .bind(cmd.node_id).bind(cmd.proxy_site_id).bind(cmd.record_id).bind(cmd.mapping_no).bind(cmd.operation)
            .bind(cmd.request_payload.as_deref().map(crate::audit_text)).bind(cmd.response_status).bind(cmd.response_body.as_deref().map(crate::audit_text)).bind(cmd.success).bind(crate::audit_text(&cmd.message))
            .bind(cmd.tenant_id).bind(cmd.operator)
            .bind(cmd.node_id).bind(cmd.node_id).bind(cmd.tenant_id)
            .bind(cmd.proxy_site_id).bind(cmd.proxy_site_id).bind(cmd.tenant_id)
            .bind(cmd.record_id).bind(cmd.record_id).bind(cmd.tenant_id).execute(&self.pool).await.map_err(db)?;
        if result.rows_affected() != 1 { return Err(AppError::Forbidden("日志租户不匹配".into())) }
        Ok(result.last_insert_id() as i64)
    }

    async fn list_proxy_operation_logs(&self, auth: &AuthContext, query: &ProxyLogQuery, page: &PageQuery) -> AppResult<(Vec<ProxyOperationLogRecord>, u64)> {
        let mut s = Select::new("l.*,n.`node_name`,s.`site_name`,s.`access_domain`,r.`record_no`",
            "FROM `dnsr1_proxy_operation_log` l
            LEFT JOIN `dnsr1_proxy_node` n ON n.`id`=l.`node_id` AND n.`tenant_id`=l.`tenant_id`
            LEFT JOIN `dnsr1_proxy_site` s ON s.`id`=l.`proxy_site_id` AND s.`tenant_id`=l.`tenant_id`
            LEFT JOIN `dnsr1_dns_record` r ON r.`id`=l.`record_id` AND r.`tenant_id`=l.`tenant_id` WHERE 1=1");
        s.tenant(auth.admin_scope(), "l.`tenant_id`=?");
        if let Some(id) = query.node_id { s.number("l.`node_id`=?", id); }
        if let Some(id) = query.proxy_site_id { s.number("l.`proxy_site_id`=?", id); }
        if let Some(id) = query.record_id { s.number("l.`record_id`=?", id); }
        s.text("l.`operation`=?", query.operation.as_deref());
        s.page(&self.pool, page, "l.`id` DESC", &[]).await
    }
}
