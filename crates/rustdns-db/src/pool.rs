use rustdns_core::{config::DatabaseConfig, error::{AppError, AppResult}};
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};
use crate::{MySqlRepo, db};

impl MySqlRepo {
    pub async fn connect(cfg: &DatabaseConfig) -> AppResult<Self> {
        let options = match cfg.url.as_deref().filter(|url| !url.is_empty()) {
            Some(url) => url.parse::<MySqlConnectOptions>()
                .map_err(|_| AppError::Database("invalid MySQL URL".into()))?,
            None => MySqlConnectOptions::new()
                .host(&cfg.host).port(cfg.port).database(&cfg.database)
                .username(&cfg.user).password(&cfg.password),
        };
        let pool = MySqlPoolOptions::new()
            .max_connections(cfg.max_connections)
            .after_connect(|conn, _| Box::pin(async move {
                sqlx::query("SET SESSION time_zone = '+00:00'").execute(&mut *conn).await?;
                sqlx::query("SET SESSION sql_mode = 'STRICT_TRANS_TABLES,NO_ENGINE_SUBSTITUTION,ONLY_FULL_GROUP_BY'")
                    .execute(&mut *conn).await?;
                Ok(())
            }))
            .connect_with(options.charset("utf8mb4").collation("utf8mb4_unicode_ci"))
            .await.map_err(db)?;
        Ok(Self { pool })
    }
}
