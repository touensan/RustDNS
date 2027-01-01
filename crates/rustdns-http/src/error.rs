use axum::{Json, http::{StatusCode, header}, response::{IntoResponse, Response}};
use rustdns_core::{AjaxResult, AppError};

#[derive(Debug)]
pub struct ApiError(pub AppError);

impl From<AppError> for ApiError {
    fn from(e: AppError) -> Self { Self(e) }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if matches!(self.0, AppError::Database(_) | AppError::Internal(_)) {
            tracing::error!(error = %self.0, "api internal error");
        }
        ([(header::CONTENT_TYPE, "application/json")], Json(AjaxResult::from_app_error(&self.0))).into_response()
    }
}

pub(crate) async fn missing() -> Response {
    (StatusCode::NOT_FOUND, ApiError(AppError::NotFound("资源不存在".into()))).into_response()
}

pub(crate) async fn wrong_method() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, ApiError(AppError::MethodNotAllowed("请求方法不支持".into()))).into_response()
}

pub(crate) async fn disabled() -> Response {
    (StatusCode::NOT_FOUND, ApiError(AppError::feature_disabled("该模块"))).into_response()
}
