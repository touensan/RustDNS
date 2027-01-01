use async_trait::async_trait;
use rustdns_core::{error::{AppError, AppResult}, models::{FirstBootResult, ReadyStatus}, repos::BootstrapRepo};
use sha2::{Digest, Sha256};
use sqlx::{Connection, MySqlConnection, Row};
use crate::{MySqlRepo, db};

const SCHEMA: &str = include_str!("../migrations/0001_wave1_schema.sql");
const SEED: &str = include_str!("../migrations/0002_wave1_seed.sql");
const WAVE2_SCHEMA: &str = include_str!("../migrations/0003_wave2_schema.sql");
const WAVE2_SEED: &str = include_str!("../migrations/0004_wave2_seed.sql");
const VERSIONS: &[(u64, &str)] = &[(1, SCHEMA), (2, SEED), (3, WAVE2_SCHEMA), (4, WAVE2_SEED),
    (5, include_str!("../migrations/0005_billing.sql")),
    (6, include_str!("../migrations/0006_payment.sql")),
    (7, include_str!("../migrations/0007_identity.sql")),
    (8, include_str!("../migrations/0008_wave3_seed.sql")),
    (9, include_str!("../migrations/0009_seo.sql")),
    (10, include_str!("../migrations/0010_mail.sql")),
    (11, include_str!("../migrations/0011_spi.sql")),
    (12, include_str!("../migrations/0012_wave4_seed.sql")),
    (13, include_str!("../migrations/0013_jobs.sql")),
];
pub(crate) const INSTALL: u64 = 999_000_001;

fn newer_migration(version: u64) -> bool {
    version != INSTALL && version > VERSIONS.last().unwrap().0
}

// Embedded scripts use whole-line comments and no semicolons in literals.
fn statements(script: &str) -> Vec<String> {
    script.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with("--") && !s.starts_with('#'))
        .collect::<Vec<_>>().join("\n").split(';').map(str::trim)
        .filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

fn conflict(message: &str) -> AppError {
    AppError::Conflict(message.into())
}

impl MySqlRepo {
    async fn locked(&self) -> AppResult<(MySqlConnection, String)> {
        // Detach so cancellation or a failed release cannot return a named lock to the pool.
        let mut conn = self.pool.acquire().await.map_err(db)?.detach();
        let name: String = sqlx::query("SELECT DATABASE() AS `db`")
            .fetch_one(&mut conn).await.map_err(db)?.try_get("db").map_err(db)?;
        let key = format!("rustdns_mig_{}", &hex::encode(Sha256::digest(name.as_bytes()))[..48]);
        let acquired: Option<i64> = sqlx::query("SELECT CAST(GET_LOCK(?,30) AS SIGNED) AS `ok`")
            .bind(&key).fetch_one(&mut conn).await.map_err(db)?.try_get("ok").map_err(db)?;
        if acquired != Some(1) {
            return Err(conflict("无法获取数据库安装锁"));
        }
        Ok((conn, key))
    }
}

async fn release<T>(mut conn: MySqlConnection, key: String, result: AppResult<T>) -> AppResult<T> {
    let released: Option<i64> = sqlx::query("SELECT CAST(RELEASE_LOCK(?) AS SIGNED) AS `ok`")
        .bind(key).fetch_one(&mut conn).await.map_err(db)?.try_get("ok").map_err(db)?;
    if released != Some(1) {
        return Err(conflict("数据库安装锁已丢失"));
    }
    result
}

// MySQL 5.7 adds display widths to integer COLUMN_TYPE, even when omitted in DDL.
// Preserve explicit widths, precision and scale, and check signedness independently.
fn matches_type(line: &str, data_type: &str, column_type: &str) -> bool {
    let declaration = line.split_whitespace().nth(1).unwrap_or_default();
    let base = declaration.split('(').next().unwrap_or_default();
    base.eq_ignore_ascii_case(data_type)
        && line.contains(" UNSIGNED") == column_type.contains("unsigned")
        && (!declaration.contains('(')
            || declaration.eq_ignore_ascii_case(column_type.trim_end_matches(" unsigned")))
}

// A crash can leave a committed DDL statement ahead of the durable cursor.
// IF NOT EXISTS is safe only when the existing structure matches the step.
async fn verify_table(conn: &mut MySqlConnection, sql: &str) -> AppResult<()> {
    let name = sql.split('`').nth(1).ok_or_else(|| conflict("迁移表名无效"))?;
    let columns = sqlx::query("SELECT CAST(c.`COLUMN_NAME` AS CHAR CHARACTER SET utf8mb4), CAST(c.`DATA_TYPE` AS CHAR CHARACTER SET utf8mb4), CAST(c.`IS_NULLABLE` AS CHAR CHARACTER SET utf8mb4), CAST(c.`COLUMN_TYPE` AS CHAR CHARACTER SET utf8mb4)
        FROM `information_schema`.`COLUMNS` c JOIN `information_schema`.`TABLES` t
        ON t.`TABLE_SCHEMA`=c.`TABLE_SCHEMA` AND t.`TABLE_NAME`=c.`TABLE_NAME`
        WHERE c.`TABLE_SCHEMA`=DATABASE() AND c.`TABLE_NAME`=? AND t.`ENGINE`='InnoDB'
        AND t.`ROW_FORMAT`='Dynamic' AND t.`TABLE_COLLATION`='utf8mb4_unicode_ci' ORDER BY c.`ORDINAL_POSITION`")
        .bind(name).fetch_all(&mut *conn).await.map_err(db)?;
    let mut expected = sql.lines().map(str::trim).filter(|line| line.starts_with('`'));
    for column in &columns {
        let line = expected.next().ok_or_else(|| conflict("迁移表存在额外列"))?;
        let actual: String = column.try_get(0).map_err(db)?;
        let data_type: String = column.try_get(1).map_err(db)?;
        let nullable: String = column.try_get(2).map_err(db)?;
        let column_type: String = column.try_get(3).map_err(db)?;
        if line.split('`').nth(1) != Some(actual.as_str())
            || (nullable == "NO") != line.contains("NOT NULL")
            || !matches_type(line, &data_type, &column_type) {
            return Err(conflict("迁移表列定义不一致"));
        }
    }
    if expected.next().is_some() || columns.is_empty() {
        return Err(conflict("迁移表结构或存储选项不一致"));
    }
    Ok(())
}

fn mysql_version(version: &str) -> AppResult<(u32, u32, u32)> {
    let mut parts = version.split(['-', '+']).next().unwrap_or_default().split('.');
    let mut number = || parts.next().and_then(|v| v.parse::<u32>().ok())
        .ok_or_else(|| conflict("无法解析 MySQL 版本"));
    let parsed = (number()?, number()?, number()?);
    if parsed < (5, 7, 43) {
        return Err(conflict("需要 MySQL 5.7.43 或更高版本"));
    }
    Ok(parsed)
}

async fn migrate(conn: &mut MySqlConnection, key: &str) -> AppResult<u64> {
    let tables = sqlx::query("SELECT CAST(`TABLE_NAME` AS CHAR CHARACTER SET utf8mb4) AS `TABLE_NAME` FROM `information_schema`.`TABLES` WHERE `TABLE_SCHEMA`=DATABASE()")
        .fetch_all(&mut *conn).await.map_err(db)?;
    let names = tables.iter().map(|r| r.try_get::<String, _>(0)).collect::<Result<Vec<_>, _>>().map_err(db)?;
    if !names.is_empty() && !names.iter().any(|name| name == "rustdns_schema_migration") {
        return Err(conflict("检测到非空旧库且缺少 rustdns_schema_migration，请使用独立迁移工具"));
    }
    let settings = sqlx::query("SELECT VERSION() AS `server_version`, CAST(@@innodb_page_size AS UNSIGNED) AS `page_size`")
        .fetch_one(&mut *conn).await.map_err(db)?;
    let version: String = settings.try_get("server_version").map_err(db)?;
    let page_size: u64 = settings.try_get("page_size").map_err(db)?;
    if page_size < 8192 {
        return Err(conflict("InnoDB 页大小不支持当前索引"));
    }
    if let (5, 7, _) = mysql_version(&version)? {
        let prefix: u64 = sqlx::query("SELECT CAST(@@innodb_large_prefix AS UNSIGNED)")
            .fetch_one(&mut *conn).await.map_err(db)?.try_get(0).map_err(db)?;
        if prefix == 0 {
            return Err(conflict("请启用 innodb_large_prefix"));
        }
    }
    let mut ddl = statements(SCHEMA);
    ddl.extend(statements(WAVE2_SCHEMA));
    for &(_, script) in VERSIONS[4..7].iter().chain(&VERSIONS[8..11]).chain(&VERSIONS[12..13]) { ddl.extend(statements(script)); }
    sqlx::query(&ddl[0]).execute(&mut *conn).await.map_err(db)?;
    verify_table(conn, &ddl[0]).await?;
    let history = sqlx::query("SELECT `version`,`state` FROM `rustdns_schema_migration`")
        .fetch_all(&mut *conn).await.map_err(db)?;
    let has_schema = history.iter().any(|r| r.try_get::<u64, _>(0).ok() == Some(1));
    if !has_schema && names.iter().any(|name| name != "rustdns_schema_migration") {
        return Err(conflict("已有数据表但缺少迁移记录"));
    }
    let mut newer = false;
    let mut known_applied = 0;
    for row in history {
        let v: u64 = row.try_get(0).map_err(db)?;
        if newer_migration(v) && row.try_get::<String, _>(1).map_err(db)? == "applied" {
            newer = true;
            continue;
        }
        if v != INSTALL && !VERSIONS.iter().any(|(id, _)| *id == v) {
            return Err(conflict("未知迁移版本"));
        }
        if v != INSTALL && row.try_get::<String, _>(1).map_err(db)? == "applied" {
            known_applied += 1;
        }
    }
    if newer && known_applied != VERSIONS.len() {
        return Err(conflict("较新数据库缺少已完成的基础迁移"));
    }
    if !newer && names.iter().any(|name| !ddl.iter().any(|stmt| stmt.split('`').nth(1) == Some(name.as_str()))) {
        return Err(conflict("检测到未知数据表，请使用独立迁移工具"));
    }
    let mut latest = 0;
    for &(version, script) in VERSIONS {
        let checksum = Sha256::digest(script.as_bytes()).to_vec();
        let existing = sqlx::query("SELECT `checksum`,`state`,`step_no` FROM `rustdns_schema_migration` WHERE `version`=?")
            .bind(version).fetch_optional(&mut *conn).await.map_err(db)?;
        let steps = statements(script);
        let mut cursor = 0u32;
        if let Some(row) = existing {
            if row.try_get::<Vec<u8>, _>("checksum").map_err(db)? != checksum {
                return Err(conflict("迁移文件摘要不一致"));
            }
            let state: String = row.try_get("state").map_err(db)?;
            cursor = row.try_get("step_no").map_err(db)?;
            if state == "applied" {
                latest = version;
                continue;
            }
            if !matches!(state.as_str(), "running" | "failed") || cursor as usize > steps.len() {
                return Err(conflict("迁移状态异常"));
            }
            sqlx::query("UPDATE `rustdns_schema_migration` SET `state`='running',`error_code`=NULL,`finished_at`=NULL
                WHERE `version`=? AND `checksum`=? AND `step_no`=? AND `state`=?")
                .bind(version).bind(&checksum).bind(cursor).bind(state).execute(&mut *conn).await.map_err(db)?;
        } else {
            sqlx::query("INSERT INTO `rustdns_schema_migration` (`version`,`checksum`,`state`,`started_at`)
                VALUES (?,?,'running',UTC_TIMESTAMP(6))")
                .bind(version).bind(&checksum).execute(&mut *conn).await.map_err(db)?;
        }
        let result = async {
            if matches!(version, 1 | 3 | 5..=7 | 9..=11 | 13) {
                for sql in steps.iter().take(cursor as usize) {
                    verify_table(conn, sql).await?;
                }
            }
            for sql in steps.iter().skip(cursor as usize) {
                let held: Option<i64> = sqlx::query("SELECT CAST(IS_USED_LOCK(?)=CONNECTION_ID() AS SIGNED)")
                    .bind(key).fetch_one(&mut *conn).await.map_err(db)?.try_get(0).map_err(db)?;
                if held != Some(1) {
                    return Err(conflict("迁移锁已丢失"));
                }
                sqlx::query(sql).execute(&mut *conn).await.map_err(db)?;
                if matches!(version, 1 | 3 | 5..=7 | 9..=11 | 13) {
                    verify_table(conn, sql).await?;
                }
                let changed = sqlx::query("UPDATE `rustdns_schema_migration` SET `step_no`=`step_no`+1
                    WHERE `version`=? AND `checksum`=? AND `step_no`=? AND `state`='running'")
                    .bind(version).bind(&checksum).bind(cursor).execute(&mut *conn).await.map_err(db)?;
                if changed.rows_affected() != 1 {
                    return Err(conflict("迁移游标冲突"));
                }
                cursor += 1;
            }
            let changed = sqlx::query("UPDATE `rustdns_schema_migration` SET `state`='applied',`finished_at`=UTC_TIMESTAMP(6)
                WHERE `version`=? AND `checksum`=? AND `step_no`=? AND `state`='running'")
                .bind(version).bind(&checksum).bind(cursor).execute(&mut *conn).await.map_err(db)?;
            if changed.rows_affected() != 1 {
                return Err(conflict("迁移提交冲突"));
            }
            Ok(())
        }.await;
        if let Err(error) = result {
            sqlx::query("UPDATE `rustdns_schema_migration` SET `state`='failed',`finished_at`=UTC_TIMESTAMP(6),`error_code`='STEP_FAILED'
                WHERE `version`=? AND `checksum`=? AND `state`='running' AND IS_USED_LOCK(?)=CONNECTION_ID()")
                .bind(version).bind(&checksum).bind(key).execute(&mut *conn).await.map_err(db)?;
            return Err(error);
        }
        latest = version;
    }
    Ok(latest)
}

async fn install(conn: &mut MySqlConnection, username: &str, email: &str, hash: &str) -> AppResult<FirstBootResult> {
    let mut tx = conn.begin().await.map_err(db)?;
    if let Some(row) = sqlx::query("SELECT `state` FROM `rustdns_schema_migration` WHERE `version`=? FOR UPDATE")
        .bind(INSTALL).fetch_optional(&mut *tx).await.map_err(db)? {
        if row.try_get::<String, _>(0).map_err(db)? != "applied" {
            return Err(conflict("安装标记异常"));
        }
        tx.commit().await.map_err(db)?;
        return Ok(FirstBootResult::AlreadyInstalled);
    }
    crate::system::validate_login(username.trim(), email.trim())?;
    if hash.is_empty() {
        return Err(AppError::BadRequest("安装凭据不完整".into()));
    }
    for &(version, script) in VERSIONS {
        sqlx::query("SELECT `version` FROM `rustdns_schema_migration` WHERE `version`=? AND `state`='applied' AND `checksum`=? FOR UPDATE")
            .bind(version).bind(Sha256::digest(script.as_bytes()).to_vec())
            .fetch_one(&mut *tx).await.map_err(db)?;
    }
    if sqlx::query("SELECT `user_id` FROM `sys_user` LIMIT 1 FOR UPDATE")
        .fetch_optional(&mut *tx).await.map_err(db)?.is_some() {
        return Err(conflict("已有用户，拒绝覆盖管理员"));
    }
    for sql in [
        "SELECT 1 FROM `sys_user_role` LIMIT 1 FOR UPDATE",
        "SELECT 1 FROM `dnsr1_user_profile` LIMIT 1 FOR UPDATE",
        "SELECT 1 FROM `dnsr1_user_member` LIMIT 1 FOR UPDATE",
        "SELECT 1 FROM `dnsr1_point_account` LIMIT 1 FOR UPDATE",
        "SELECT 1 FROM `dnsr1_tenant` LIMIT 1 FOR UPDATE",
        "SELECT 1 FROM `dnsr1_domain` LIMIT 1 FOR UPDATE",
        "SELECT 1 FROM `dnsr1_dns_record` LIMIT 1 FOR UPDATE",
    ] {
        if sqlx::query(sql).fetch_optional(&mut *tx).await.map_err(db)?.is_some() {
            return Err(conflict("检测到已有关联或业务数据，拒绝初始化"));
        }
    }
    sqlx::query("SELECT `id` FROM `dnsr1_member_group` WHERE `id`=1 AND `tenant_id`=0 AND `group_code`='DEFAULT'
        AND `default_flag`=1 AND `status`='0' FOR UPDATE").fetch_one(&mut *tx).await.map_err(db)?;
    sqlx::query("SELECT `role_id` FROM `sys_role` WHERE `role_id`=1 AND `role_key`='admin' AND `status`='0' AND `del_flag`='0' FOR UPDATE")
        .fetch_one(&mut *tx).await.map_err(db)?;
    sqlx::query("INSERT INTO `sys_user` (`user_id`,`dept_id`,`user_name`,`nick_name`,`email`,`password`,`status`,`del_flag`,`pwd_update_date`)
        VALUES (1,100,?,?,NULLIF(?,''),?,'0','0',UTC_TIMESTAMP(6))")
        .bind(username.trim()).bind(username.trim()).bind(email.trim()).bind(hash).execute(&mut *tx).await.map_err(db)?;
    sqlx::query("INSERT INTO `sys_user_role` (`user_id`,`role_id`) VALUES (1,1)").execute(&mut *tx).await.map_err(db)?;
    crate::system::init_account(&mut tx, 1, 0).await?;
    sqlx::query("INSERT INTO `rustdns_schema_migration` (`version`,`checksum`,`state`,`step_no`,`started_at`,`finished_at`)
        VALUES (?,?,'applied',1,UTC_TIMESTAMP(6),UTC_TIMESTAMP(6))")
        .bind(INSTALL).bind(Sha256::digest(b"rustdns-first-boot-v1").to_vec()).execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(FirstBootResult::Initialized { admin_user_id: 1 })
}

#[async_trait]
impl BootstrapRepo for MySqlRepo {
    async fn run_migrations(&self) -> AppResult<u64> {
        let (mut conn, key) = self.locked().await?;
        let result = migrate(&mut conn, &key).await;
        release(conn, key, result).await
    }

    async fn run_first_boot(&self, admin_username: &str, admin_email: &str, password_hash: &str) -> AppResult<FirstBootResult> {
        let (mut conn, key) = self.locked().await?;
        let result = install(&mut conn, admin_username, admin_email, password_hash).await;
        release(conn, key, result).await
    }

    async fn check_ready(&self) -> AppResult<ReadyStatus> {
        let mut conn = self.pool.acquire().await.map_err(db)?;
        sqlx::query("SELECT 1").fetch_one(&mut *conn).await.map_err(db)?;
        let rows = sqlx::query("SELECT `version`,`checksum`,`state` FROM `rustdns_schema_migration`")
            .fetch_all(&mut *conn).await.map_err(db)?;
        let mut applied = std::collections::HashMap::<u64, Vec<u8>>::new();
        let mut clean = true;
        for row in rows {
            let version: u64 = row.try_get("version").map_err(db)?;
            let state: String = row.try_get("state").map_err(db)?;
            let checksum: Vec<u8> = row.try_get("checksum").map_err(db)?;
            if state == "applied" && newer_migration(version) { continue; }
            if state != "applied" || (version != INSTALL && !VERSIONS.iter().any(|(v, _)| *v == version)) {
                clean = false;
                continue;
            }
            applied.insert(version, checksum);
        }
        let all_migrations_ok = clean && VERSIONS.iter().all(|(version, script)| {
            applied.get(version).is_some_and(|sum| sum.as_slice() == Sha256::digest(script.as_bytes()).as_slice())
        }) && applied.get(&INSTALL).is_some_and(|sum| sum.as_slice() == Sha256::digest(b"rustdns-first-boot-v1").as_slice());
        let migration_version = applied.keys().copied().filter(|v| *v != INSTALL).max().unwrap_or(0);
        let installed = sqlx::query("SELECT 1 FROM `sys_user` u
            JOIN `sys_user_role` ur ON ur.`user_id`=u.`user_id`
            JOIN `sys_role` r ON r.`role_id`=ur.`role_id`
            JOIN `rustdns_schema_migration` m ON m.`version`=? AND m.`state`='applied'
            WHERE u.`user_id`=1 AND u.`status`='0' AND u.`del_flag`='0'
            AND r.`role_id`=1 AND r.`role_key`='admin' AND r.`status`='0' AND r.`del_flag`='0'")
            .bind(INSTALL).fetch_optional(&mut *conn).await.map_err(db)?.is_some();
        let installed = installed && all_migrations_ok && Some(migration_version) == VERSIONS.last().map(|v| v.0);
        // The application layer supplies the data-directory probe.
        Ok(ReadyStatus { db_ok: true, migration_version, installed, data_dir_ok: true })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_boundary_excludes_install_and_known_versions() {
        assert!(!newer_migration(INSTALL));
        assert!(!newer_migration(0));
        assert!(VERSIONS.iter().all(|(v, _)| !newer_migration(*v)));
        assert!(newer_migration(VERSIONS.last().unwrap().0 + 1));
    }

    #[test]
    fn mysql_57_syntax() {
        for script in [SCHEMA, SEED, WAVE2_SCHEMA, WAVE2_SEED] {
            let sql = script.to_ascii_uppercase();
            for token in ["WITH ", "UTF8MB4_0900", "SKIP LOCKED", "NOWAIT", "OVER (", "JSON_TABLE", "LATERAL", "CHECK (", "COLLATE ASCII_BIN", "COLLATE UTF8MB4_BIN"] {
                assert!(!sql.contains(token), "{token}");
            }
        }
    }

    #[test]
    fn table_options() {
        let mut ddl = statements(SCHEMA);
        ddl.extend(statements(WAVE2_SCHEMA));
        assert_eq!(ddl.len(), 43);
        for sql in ddl {
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS"));
            assert!(sql.contains("ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci"));
        }
    }

    #[test]
    fn mysql_57_column_types() {
        for (ddl, actual) in [
            ("INT", "int(11)"), ("BIGINT", "bigint(20)"), ("BIGINT UNSIGNED", "bigint(20) unsigned"),
            ("TINYINT(1)", "tinyint(1)"), ("DECIMAL(10,4)", "decimal(10,4)"),
            ("DECIMAL(18,4)", "decimal(18,4)"), ("DATETIME(6)", "datetime(6)"),
            ("TEXT", "text"), ("MEDIUMTEXT", "mediumtext"),
        ] {
            let base = actual.split('(').next().unwrap();
            assert!(matches_type(&format!("`col` {ddl} NOT NULL"), base, actual), "{ddl}");
        }
        assert!(!matches_type("`col` BIGINT NOT NULL", "bigint", "bigint(20) unsigned"));
        assert!(!matches_type("`col` DECIMAL(18,4) NOT NULL", "decimal", "decimal(18,2)"));
    }

    #[test]
    fn lifecycle_column_types() {
        for (script, name, base, actual, nullable) in [
            (SCHEMA, "active_fqdn", "varchar", "varchar(255)", true),
            (SCHEMA, "record_version", "bigint", "bigint(20) unsigned", false),
            (SCHEMA, "pending_delete_task_id", "bigint", "bigint(20)", true),
            (WAVE2_SCHEMA, "record_version", "bigint", "bigint unsigned", false),
            (WAVE2_SCHEMA, "active_record_id", "bigint", "bigint", true),
            (WAVE2_SCHEMA, "idempotency_key", "varchar", "varchar(128)", true),
        ] {
            let line = script.lines().map(str::trim)
                .find(|line| line.starts_with(&format!("`{name}` "))).unwrap();
            assert_eq!(line.contains("NOT NULL"), !nullable, "{name}");
            assert!(matches_type(line, base, actual), "{name}");
        }
    }

    #[test]
    fn mysql_version_floor() {
        assert!(mysql_version("5.7.42-log").is_err());
        assert!(mysql_version("5.7.bad").is_err());
        assert!(mysql_version("5.7.43-log").is_ok());
        assert!(mysql_version("8.0.36").is_ok());
    }

    #[test]
    fn seed_components_exist_in_allowlist() {
        let mut expected = std::collections::BTreeMap::from([
            (3063, ("dnsr1/domain/recordType", "NULL", "dnsr1:domain:edit")),
            (3064, ("dnsr1/domain/plan", "NULL", "dnsr1:domain:plan:list")),
            (2410, ("dnsr1/domain/tag", "NULL", "dnsr1:domain:tag:list")),
            (2101, ("dnsr1/proxy/node", "NULL", "dnsr1:proxy:node:list")),
            (2102, ("dnsr1/proxy/site", "NULL", "dnsr1:proxy:site:list")),
            (3091, ("dnsr1/proxy/log", "NULL", "dnsr1:proxy:log:list")),
            (100, ("system/user/index", "NULL", "system:user:list")),
            (101, ("system/role/index", "NULL", "system:role:list")),
            (102, ("system/menu/index", "NULL", "system:menu:list")),
            (103, ("system/dept/index", "NULL", "system:dept:list")),
            (104, ("system/post/index", "NULL", "system:post:list")),
            (105, ("system/dict/index", "NULL", "system:dict:list")),
            (106, ("system/config/index", "NULL", "system:config:list")),
            (109, ("monitor/online/index", "NULL", "monitor:online:list")),
            (110, ("monitor/server/index", "NULL", "monitor:server:list")),
            (3092, ("monitor/operlog/index", "NULL", "monitor:operlog:list")),
            (3093, ("monitor/logininfor/index", "NULL", "monitor:logininfor:list")),
            (3061, ("dnsr1/domain/index", "NULL", "dnsr1:domain:list")),
            (3071, ("dnsr1/domain/record", r#"{"tab":"active"}"#, "dnsr1:domain:record:list")),
            (3072, ("dnsr1/domain/record", r#"{"tab":"deleted"}"#, "dnsr1:domain:record:deleted")),
            (3041, ("dnsr1/profile/index", "NULL", "dnsr1:user:profile:list")),
            (3081, ("dnsr1/member/group", "NULL", "dnsr1:member:group:list")),
            (3112, ("system/notice/index", "NULL", "system:notice:list")),
            (2301, ("dnsr1/center/index", r#"{"tab":"dashboard"}"#, "NULL")),
            (2309, ("dnsr1/center/index", r#"{"tab":"domains"}"#, "NULL")),
            (2310, ("dnsr1/center/index", r#"{"tab":"records"}"#, "NULL")),
            (2305, ("dnsr1/center/index", r#"{"tab":"message"}"#, "NULL")),
            (2307, ("system/user/profile/index", "NULL", "NULL")),
        ]);
        // The seed uses one tuple per line and no embedded commas in menu fields.
        for sql in statements(SEED).into_iter().chain(statements(WAVE2_SEED)).filter(|s| s.contains("`sys_menu`")) {
            let (header, values) = sql.split_once(" VALUES").unwrap();
            assert!(header.ends_with("`menu_type`,`component`,`query`,`perms`)"));
            for line in values.trim().lines() {
                let tuple = line.trim_end_matches(',').strip_prefix('(').unwrap().strip_suffix(')').unwrap();
                let fields: Vec<_> = tuple.split(',').map(|s| s.trim().trim_matches('\'')).collect();
                assert_eq!(fields.len(), 9);
                let id = fields[0].parse::<i64>().unwrap();
                let view = (fields[6], fields[7], fields[8]);
                if fields[5] == "M" {
                    assert_eq!(view, ("NULL", "NULL", "NULL"));
                } else {
                    assert_eq!(fields[5], "C");
                    assert_eq!(expected.remove(&id), Some(view), "menu {id}");
                }
            }
        }
        assert!(expected.is_empty(), "missing views: {expected:?}");
    }

    #[test]
    fn seed_allowlist() {
        let sql = [SEED, WAVE2_SEED].join("\n").to_ascii_lowercase();
        for token in ["commercial-license", "/monitor/cache", "/tool/gen", "/ai-detection", "/account-risk",
            "rainyun", "integration-test", "whiteyun-pages", "registration"] {
            assert!(!sql.contains(token), "{token}");
        }
    }
}
