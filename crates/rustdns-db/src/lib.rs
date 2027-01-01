//! MySQL 5.7.43+ persistence for RustDNS.
#![forbid(unsafe_code)]

use rustdns_core::error::AppError;
use sqlx::MySqlPool;

#[derive(Clone)]
pub struct MySqlRepo {
    pool: MySqlPool,
}

fn db(error: sqlx::Error) -> AppError {
    match error {
        sqlx::Error::RowNotFound => AppError::NotFound("记录不存在".into()),
        sqlx::Error::Database(e) if e.is_unique_violation() =>
            AppError::Conflict("记录已存在".into()),
        sqlx::Error::Database(e) => {
            let code = e.code().unwrap_or_default().into_owned();
            tracing::warn!(sqlstate = %code, "mysql database error");
            AppError::Database(format!("SQLSTATE {}", if code.is_empty() { "unknown" } else { &code }))
        }
        sqlx::Error::ColumnDecode { index, .. } => {
            tracing::warn!(column = %index, "mysql column decode error");
            AppError::Database(format!("column decode: {index}"))
        }
        _ => {
            tracing::warn!("mysql operation failed");
            AppError::Database("MySQL operation failed".into())
        }
    }
}

mod rows;
mod select;
mod pool;
mod migrations;
mod captcha;
mod session;
mod rate_limit;
mod system;
mod dns_read;
mod portal;
mod api_key;
mod dns_write;
mod proxy;
mod worker_repo;

// A final guard for externally supplied audit summaries and upstream responses.
// Suppress the whole field if it may carry credentials, including nested JSON or form data.
fn audit_text(value: &str) -> &str {
    let normalized = value.to_ascii_lowercase().replace(['_', '-'], "");
    if ["authorization", "bearer ", "token", "password", "apikey", "accesskey", "secret",
        "cookie", "privatekey", "sign=", "\"sign\""].iter().any(|key| normalized.contains(*key)) {
        "[redacted]"
    } else {
        value
    }
}

pub mod billing;
pub mod reconciliation;
pub mod payment;
pub mod identity;
mod finance_config;
pub mod seo;
pub mod mail;
pub mod spi;
pub mod dashboard;

pub mod jobs;
pub mod org;
pub mod notice;
pub mod tenant_extra;
pub mod imports;
