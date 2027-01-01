use std::fmt;
use std::fs;
use std::path::PathBuf;

use rand::RngCore;

use crate::error::{AppError, AppResult};

/// Database connection configuration supporting `DATABASE_URL`, `RUSTDNS_DB_*`
/// (from `rustsite.json`), and standard `MYSQL_*` environment variables.
#[derive(Clone)]
pub struct DatabaseConfig {
    pub url: Option<String>,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: String,
    pub max_connections: u32,
}

impl fmt::Debug for DatabaseConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DatabaseConfig")
            .field("url_configured", &self.url.is_some())
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database", &self.database)
            .field("user", &self.user)
            .field("password", &"<redacted>")
            .field("max_connections", &self.max_connections)
            .finish()
    }
}

/// One-shot administrator bootstrap credentials supplied via `firstBoot` fields.
#[derive(Clone)]
pub struct FirstBootAdmin {
    pub username: String,
    pub email: String,
    pub password: String,
}

impl fmt::Debug for FirstBootAdmin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FirstBootAdmin")
            .field("username", &self.username)
            .field("email", &self.email)
            .field("password", &"<redacted>")
            .finish()
    }
}

#[derive(Clone)]
pub struct JwtConfig {
    pub secret_override: Option<String>,
    pub expire_minutes: i64,
    pub refresh_threshold_minutes: i64,
    pub max_login_retries: u32,
    pub lock_minutes: i64,
}

impl fmt::Debug for JwtConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JwtConfig")
            .field("secret_override", &self.secret_override.as_ref().map(|_| "<redacted>"))
            .field("expire_minutes", &self.expire_minutes)
            .field("refresh_threshold_minutes", &self.refresh_threshold_minutes)
            .field("max_login_retries", &self.max_login_retries)
            .field("lock_minutes", &self.lock_minutes)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub enabled: bool,
    pub paused_cleanup_enabled: bool,
    pub expiry_cleanup_enabled: bool,
    pub sync_poll_secs: u64,
    pub sync_batch_size: u32,
    pub sync_lease_secs: u64,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            paused_cleanup_enabled: false,
            expiry_cleanup_enabled: false,
            sync_poll_secs: 3,
            sync_batch_size: 10,
            sync_lease_secs: 120,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub data_dir: PathBuf,
    pub public_dir: PathBuf,
    pub origin: Option<String>,
    pub business_timezone: String,
    pub trusted_proxies: Vec<String>,
    pub db: DatabaseConfig,
    pub jwt: JwtConfig,
    pub first_boot: Option<FirstBootAdmin>,
    pub aggregate_dns: crate::adapters::AggregateDnsConfig,
    pub bt_panel: crate::adapters::BtPanelConfig,
    pub worker: WorkerConfig,
}

impl AppConfig {
    /// Load configuration from process environment without logging any secret values.
    pub fn from_env() -> AppResult<Self> {
        let host = env_first(&["HOST", "RUSTDNS_HOST"]).unwrap_or_else(|| "127.0.0.1".to_string());
        let port = match env_first(&["PORT", "RUSTDNS_PORT"]) {
            Some(v) => v
                .parse::<u16>()
                .map_err(|_| AppError::BadRequest("invalid PORT environment variable".to_string()))?,
            None => 8080,
        };

        let data_dir = PathBuf::from(
            env_first(&["DATA_DIR", "RUSTDNS_DATA_DIR"]).unwrap_or_else(|| "./data".to_string()),
        );
        let public_dir = PathBuf::from(
            env_first(&["PUBLIC_DIR", "RUSTDNS_PUBLIC_DIR"]).unwrap_or_else(|| "./public".to_string()),
        );
        let origin = env_first(&["RUSTDNS_ORIGIN"]);
        let business_timezone =
            env_first(&["RUSTDNS_TIMEZONE"]).unwrap_or_else(|| "Asia/Shanghai".to_string());
        let trusted_proxies = env_first(&["RUSTDNS_TRUSTED_PROXIES"])
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| vec!["127.0.0.1".to_string(), "::1".to_string()]);

        let db_url = env_first(&["DATABASE_URL", "RUSTDNS_DATABASE_URL"]);
        let db_host =
            env_first(&["RUSTDNS_DB_HOST", "MYSQL_HOST"]).unwrap_or_else(|| "127.0.0.1".to_string());
        let db_port = match env_first(&["RUSTDNS_DB_PORT", "MYSQL_PORT"]) {
            Some(v) => v
                .parse::<u16>()
                .map_err(|_| AppError::BadRequest("invalid MySQL port".to_string()))?,
            None => 3306,
        };
        let db_name = env_first(&["RUSTDNS_DB_NAME", "MYSQL_DATABASE"]).unwrap_or_default();
        let db_user = env_first(&["RUSTDNS_DB_USER", "MYSQL_USER"]).unwrap_or_default();
        let db_password = env_first(&["RUSTDNS_DB_PASSWORD", "MYSQL_PASSWORD"]).unwrap_or_default();

        if db_url.is_none() && (db_name.is_empty() || db_user.is_empty()) {
            return Err(AppError::BadRequest(
                "missing MySQL configuration (DATABASE_URL or RUSTDNS_DB_NAME/USER)".to_string(),
            ));
        }

        let max_connections = env_first(&["RUSTDNS_DB_MAX_CONNS"])
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(16)
            .clamp(2, 128);

        let jwt = JwtConfig {
            secret_override: env_first(&["RUSTDNS_JWT_SECRET"]),
            expire_minutes: env_first(&["RUSTDNS_TOKEN_EXPIRE_MINUTES"])
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(120)
                .clamp(5, 43_200),
            refresh_threshold_minutes: env_first(&["RUSTDNS_TOKEN_REFRESH_MINUTES"])
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(20)
                .clamp(1, 1440),
            max_login_retries: env_first(&["RUSTDNS_MAX_LOGIN_RETRIES"])
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(5)
                .clamp(3, 20),
            lock_minutes: env_first(&["RUSTDNS_LOGIN_LOCK_MINUTES"])
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(10)
                .clamp(1, 1440),
        };

        let admin_password = env_first(&["RUSTDNS_ADMIN_PASSWORD", "ADMIN_PASSWORD"]);
        let admin_email = env_first(&["RUSTDNS_ADMIN_EMAIL", "ADMIN_EMAIL"]);
        let admin_username = env_first(&["RUSTDNS_ADMIN_USERNAME", "ADMIN_USERNAME"]);

        let first_boot = match (admin_email, admin_password) {
            (Some(email), Some(password)) => {
                let username = admin_username.unwrap_or_else(|| "admin".to_string());
                Some(FirstBootAdmin {
                    username: username.trim().to_string(),
                    email: email.trim().to_string(),
                    password,
                })
            }
            (None, None) => None,
            _ => {
                return Err(AppError::BadRequest(
                    "incomplete firstBoot admin environment variables".to_string(),
                ));
            }
        };

        let aggregate_dns = crate::adapters::AggregateDnsConfig {
            enabled: env_bool(&["RUSTDNS_AGGREGATE_DNS_ENABLED"]).unwrap_or(false),
            base_url: env_first(&["RUSTDNS_AGGREGATE_DNS_URL"]).unwrap_or_default(),
            uid: env_first(&["RUSTDNS_AGGREGATE_DNS_UID"]).unwrap_or_default(),
            secret_key: env_first(&["RUSTDNS_AGGREGATE_DNS_SECRET"]).unwrap_or_default(),
            connect_timeout_secs: env_first(&["RUSTDNS_AGGREGATE_DNS_CONNECT_TIMEOUT"])
                .and_then(|v| v.parse().ok())
                .unwrap_or(8)
                .clamp(1, 60),
            read_timeout_secs: env_first(&["RUSTDNS_AGGREGATE_DNS_READ_TIMEOUT"])
                .and_then(|v| v.parse().ok())
                .unwrap_or(15)
                .clamp(1, 120),
        };
        let bt_panel = crate::adapters::BtPanelConfig {
            enabled: env_bool(&["RUSTDNS_BT_PANEL_ENABLED"]).unwrap_or(false),
            base_url: env_first(&["RUSTDNS_BT_PANEL_URL"]).unwrap_or_default(),
            api_key: env_first(&["RUSTDNS_BT_PANEL_API_KEY"]).unwrap_or_default(),
            connect_timeout_secs: env_first(&["RUSTDNS_BT_PANEL_CONNECT_TIMEOUT"])
                .and_then(|v| v.parse().ok())
                .unwrap_or(8)
                .clamp(1, 60),
            read_timeout_secs: env_first(&["RUSTDNS_BT_PANEL_READ_TIMEOUT"])
                .and_then(|v| v.parse().ok())
                .unwrap_or(20)
                .clamp(1, 120),
        };
        let worker = WorkerConfig {
            enabled: env_bool(&["RUSTDNS_WORKER_ENABLED"]).unwrap_or(true),
            paused_cleanup_enabled: env_bool(&["RUSTDNS_CLEANUP_PAUSED"]).unwrap_or(false),
            expiry_cleanup_enabled: env_bool(&["RUSTDNS_CLEANUP_EXPIRY"]).unwrap_or(false),
            sync_poll_secs: env_first(&["RUSTDNS_SYNC_POLL_SECS"])
                .and_then(|v| v.parse().ok())
                .unwrap_or(3)
                .clamp(1, 300),
            sync_batch_size: env_first(&["RUSTDNS_SYNC_BATCH_SIZE"])
                .and_then(|v| v.parse().ok())
                .unwrap_or(10)
                .clamp(1, 100),
            sync_lease_secs: env_first(&["RUSTDNS_SYNC_LEASE_SECS"])
                .and_then(|v| v.parse().ok())
                .unwrap_or(120)
                .clamp(30, 900),
        };

        Ok(Self {
            host,
            port,
            data_dir,
            public_dir,
            origin,
            business_timezone,
            trusted_proxies,
            db: DatabaseConfig {
                url: db_url,
                host: db_host,
                port: db_port,
                database: db_name,
                user: db_user,
                password: db_password,
                max_connections,
            },
            jwt,
            first_boot,
            aggregate_dns,
            bt_panel,
            worker,
        })
    }

    /// Ensure writable runtime subdirectories exist under `DATA_DIR`.
    pub fn ensure_data_dirs(&self) -> AppResult<()> {
        for sub in ["public_uploads", "private", "seo_sites", "secrets"] {
            let dir = self.data_dir.join(sub);
            fs::create_dir_all(&dir)
                .map_err(|e| AppError::Internal(format!("failed to create {}: {e}", dir.display())))?;
        }
        Ok(())
    }

    pub fn public_uploads_dir(&self) -> PathBuf {
        self.data_dir.join("public_uploads")
    }

    /// Resolve JWT signing secret: env override or persisted CSPRNG key under `DATA_DIR/secrets/jwt.key`.
    pub fn load_or_init_jwt_secret(&self) -> AppResult<String> {
        if let Some(secret) = &self.jwt.secret_override {
            if secret.len() < 32 {
                return Err(AppError::BadRequest(
                    "RUSTDNS_JWT_SECRET must be at least 32 characters".to_string(),
                ));
            }
            return Ok(secret.clone());
        }

        self.ensure_data_dirs()?;
        let key_path = self.data_dir.join("secrets").join("jwt.key");
        // Serialize first creation as well as reads; never expose a partial key.
        let guard = fs::OpenOptions::new().create(true).truncate(false).write(true)
            .open(key_path.with_extension("lock"))
            .map_err(|_| AppError::Internal("cannot open signing key lock".into()))?;
        guard.lock().map_err(|_| AppError::Internal("cannot lock signing key".into()))?;
        if key_path.exists() {
            let content = fs::read_to_string(&key_path)
                .map_err(|e| AppError::Internal(format!("failed to read jwt key: {e}")))?;
            let trimmed = content.trim().to_string();
            if trimmed.len() >= 32 {
                return Ok(trimmed);
            }
        }

        let mut raw = [0u8; 48];
        rand::thread_rng().fill_bytes(&mut raw);
        let secret = hex::encode(raw);

        #[cfg(unix)]
        {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            let mut file = fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(0o600)
                .open(&key_path)
                .map_err(|e| AppError::Internal(format!("failed to write jwt key: {e}")))?;
            file.write_all(secret.as_bytes())
                .map_err(|e| AppError::Internal(format!("failed to flush jwt key: {e}")))?;
        }
        #[cfg(not(unix))]
        {
            fs::write(&key_path, &secret)
                .map_err(|e| AppError::Internal(format!("failed to write jwt key: {e}")))?;
        }

        Ok(secret)
    }
}

fn env_first(keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn env_bool(keys: &[&str]) -> Option<bool> {
    let raw = env_first(keys)?;
    match raw.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}
