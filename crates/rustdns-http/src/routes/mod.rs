pub mod plugins;
mod input;
pub mod seo;
pub mod mail;
pub mod spi;
pub mod dashboard;
pub mod billing;
pub mod reconciliation;
pub mod identity;
pub mod payment;
pub mod finance_config;
pub mod auth;
pub mod dns_read;
pub mod dns_write;
pub mod api_key;
pub mod open_api;
pub mod files;
pub mod monitor;
pub mod static_spa;
pub mod system;
pub mod tenant;

use crate::{AppState, error::ApiError, extract::*};
use axum::{Json, Router, extract::State, routing::{get, post, put, delete}};
use rustdns_core::{AjaxResult, AppError, AppResult, AuthContext, PageQuery, TableDataInfo, models::*};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

type Api = Result<Json<Value>, ApiError>;
type Shared = State<AppState>;
fn ok() -> Api { Ok(Json(json!(AjaxResult::ok()))) }
fn data(v: impl Serialize) -> Api { Ok(Json(json!(AjaxResult::ok_data(v)))) }
fn extra(v: Value) -> Api {
    let mut result = AjaxResult::ok();
    if let Value::Object(map) = v { result.extra = map; }
    Ok(Json(json!(result)))
}
fn table<T: Serialize>((rows, total): (Vec<T>, u64)) -> Api {
    Ok(Json(json!(TableDataInfo::ok(rows, total))))
}
fn missing() -> AppError { AppError::NotFound("数据不存在".into()) }
fn bad() -> AppError { AppError::BadRequest("参数无效".into()) }
fn found<T>(v: Option<T>) -> AppResult<T> { v.ok_or_else(missing) }
fn options() -> PageQuery { PageQuery { page_size: 200, ..Default::default() } }

pub mod jobs;
pub mod org;
pub mod notice;
pub mod tenant_extra;
pub mod sheets;
