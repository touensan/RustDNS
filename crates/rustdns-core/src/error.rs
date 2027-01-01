use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

/// Unified application error mapped to RuoYi-compatible business codes.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Unauthorized(String),

    #[error("{0}")]
    Forbidden(String),

    #[error("{0}")]
    BadRequest(String),

    #[error("{0}")]
    NotFound(String),

    #[error("{0}")]
    MethodNotAllowed(String),

    /// RuoYi warning business code (601).
    #[error("{0}")]
    Warn(String),

    #[error("{0}")]
    Conflict(String),

    #[error("{0}")]
    TooManyRequests(String),

    #[error("{0}")]
    ServiceUnavailable(String),

    #[error("internal error: {0}")]
    Internal(String),

    #[error("database error: {0}")]
    Database(String),
}

impl AppError {
    /// RuoYi JSON `code` field (strictly numeric u16; never 0 or string).
    pub fn business_code(&self) -> u16 {
        match self {
            Self::Unauthorized(_) => 401,
            Self::Forbidden(_) => 403,
            Self::BadRequest(_) => 400,
            Self::NotFound(_) => 404,
            Self::MethodNotAllowed(_) => 405,
            Self::Warn(_) => 601,
            Self::Conflict(_) => 409,
            Self::TooManyRequests(_) => 429,
            Self::ServiceUnavailable(_) => 503,
            Self::Internal(_) | Self::Database(_) => 500,
        }
    }

    /// Client-facing message; never leaks raw SQL or internal panic details.
    pub fn client_message(&self) -> String {
        match self {
            Self::Internal(_) | Self::Database(_) => "系统繁忙，请稍后再试".to_string(),
            other => other.to_string(),
        }
    }

    pub fn feature_disabled(feature_name: &str) -> Self {
        Self::NotFound(format!("当前开源版本未开放该功能：{feature_name}"))
    }
}
