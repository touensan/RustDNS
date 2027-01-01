use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AppError;

/// RuoYi-compatible JSON response envelope.
///
/// Matches `AjaxResult`: numeric `code`, string `msg`, optional `data`, plus
/// flattened top-level extension fields (`token`, `user`, `roles`, `permissions`,
/// `features`, `uuid`, `img`, `checkedKeys`, etc.).
#[derive(Debug, Clone, Serialize)]
pub struct AjaxResult<T = Value>
where
    T: Serialize,
{
    pub code: u16,
    pub msg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl AjaxResult<Value> {
    pub fn ok() -> Self {
        Self {
            code: 200,
            msg: "操作成功".to_string(),
            data: None,
            extra: Map::new(),
        }
    }

    pub fn ok_msg(msg: impl Into<String>) -> Self {
        Self {
            code: 200,
            msg: msg.into(),
            data: None,
            extra: Map::new(),
        }
    }

    pub fn error(code: u16, msg: impl Into<String>) -> Self {
        Self {
            code,
            msg: msg.into(),
            data: None,
            extra: Map::new(),
        }
    }

    pub fn from_app_error(err: &AppError) -> Self {
        Self::error(err.business_code(), err.client_message())
    }
}

impl<T: Serialize> AjaxResult<T> {
    pub fn ok_data(data: T) -> Self {
        Self {
            code: 200,
            msg: "操作成功".to_string(),
            data: Some(data),
            extra: Map::new(),
        }
    }

    pub fn with_extra(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }

    pub fn with_msg(mut self, msg: impl Into<String>) -> Self {
        self.msg = msg.into();
        self
    }
}

/// RuoYi-compatible paginated table response (`TableDataInfo`).
#[derive(Debug, Clone, Serialize)]
pub struct TableDataInfo<T: Serialize> {
    pub code: u16,
    pub msg: String,
    pub rows: Vec<T>,
    pub total: u64,
}

impl<T: Serialize> TableDataInfo<T> {
    pub fn ok(rows: Vec<T>, total: u64) -> Self {
        Self {
            code: 200,
            msg: "查询成功".to_string(),
            rows,
            total,
        }
    }
}

/// Standard RuoYi pagination & sorting query parameters.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageQuery {
    #[serde(default = "default_page_num")]
    pub page_num: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    pub order_by_column: Option<String>,
    pub is_asc: Option<String>,
}

fn default_page_num() -> u64 {
    1
}

fn default_page_size() -> u64 {
    10
}

impl Default for PageQuery {
    fn default() -> Self {
        Self {
            page_num: 1,
            page_size: 10,
            order_by_column: None,
            is_asc: None,
        }
    }
}

impl PageQuery {
    pub fn clamped_page_num(&self) -> u64 {
        self.page_num.max(1)
    }

    pub fn clamped_page_size(&self) -> u64 {
        self.page_size.clamp(1, 200)
    }

    pub fn offset(&self) -> u64 {
        (self.clamped_page_num() - 1) * self.clamped_page_size()
    }

    pub fn is_desc(&self) -> bool {
        matches!(
            self.is_asc.as_deref().map(str::to_ascii_lowercase).as_deref(),
            Some("desc" | "descending")
        )
    }
}
