use super::*;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

fn zero() -> String { "0".into() }
fn one() -> String { "1".into() }

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct CreateUser {
    pub dept_id: Option<i64>,
    pub user_name: String,
    pub nick_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phonenumber: String,
    #[serde(default="zero")]
    pub sex: String,
    pub password: String,
    #[serde(default="zero")]
    pub status: String,
    pub remark: Option<String>,
    #[serde(default)]
    pub role_ids: Vec<i64>,
    #[serde(default)]
    pub tenant_id: i64,
}

impl CreateUser {
    pub fn command(self, operator: String, password_hash: String) -> CreateUserCmd {
        CreateUserCmd {
            dept_id: self.dept_id,
            user_name: self.user_name,
            nick_name: self.nick_name,
            email: self.email,
            phonenumber: self.phonenumber,
            sex: self.sex,
            password_hash,
            status: self.status,
            remark: self.remark,
            role_ids: self.role_ids,
            tenant_id: self.tenant_id,
            operator,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct UpdateUser {
    pub user_id: i64,
    pub user_name: Option<String>,
    pub dept_id: Option<i64>,
    pub nick_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phonenumber: String,
    #[serde(default="zero")]
    pub sex: String,
    #[serde(default, deserialize_with="present_status")]
    pub status: Option<String>,
    pub remark: Option<String>,
    pub role_ids: Option<Vec<i64>>,
}

// Omission preserves the stored status. Explicit null is not a status.
fn present_status<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

impl UpdateUser {
    pub fn command(self, operator: String) -> UpdateUserCmd {
        UpdateUserCmd {
            user_id: self.user_id,
            dept_id: self.dept_id,
            nick_name: self.nick_name,
            email: self.email,
            phonenumber: self.phonenumber,
            sex: self.sex,
            status: self.status,
            remark: self.remark,
            role_ids: self.role_ids,
            operator,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct UpsertRole {
    pub role_id: Option<i64>,
    pub role_name: String,
    pub role_key: String,
    pub role_sort: i32,
    #[serde(default="one")]
    pub data_scope: String,
    #[serde(default)]
    pub menu_check_strictly: bool,
    #[serde(default)]
    pub dept_check_strictly: bool,
    #[serde(default="zero")]
    pub status: String,
    pub remark: Option<String>,
    #[serde(default)]
    pub menu_ids: Vec<i64>,
}

impl UpsertRole {
    pub fn command(self, operator: String) -> UpsertRoleCmd {
        UpsertRoleCmd {
            role_id: self.role_id,
            role_name: self.role_name,
            role_key: self.role_key,
            role_sort: self.role_sort,
            data_scope: self.data_scope,
            menu_check_strictly: self.menu_check_strictly,
            dept_check_strictly: self.dept_check_strictly,
            status: self.status,
            remark: self.remark,
            menu_ids: self.menu_ids,
            operator,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct UpsertMenu {
    pub menu_id: Option<i64>,
    pub parent_id: i64,
    pub menu_name: String,
    pub order_num: i32,
    pub path: String,
    pub component: Option<String>,
    pub query: Option<String>,
    #[serde(default)]
    pub route_name: String,
    #[serde(default="one")]
    pub is_frame: String,
    #[serde(default="one")]
    pub is_cache: String,
    pub menu_type: String,
    #[serde(default="zero")]
    pub visible: String,
    #[serde(default="zero")]
    pub status: String,
    pub perms: Option<String>,
    #[serde(default)]
    pub icon: String,
    pub remark: Option<String>,
}

impl UpsertMenu {
    pub fn command(self, operator: String) -> UpsertMenuCmd {
        UpsertMenuCmd {
            menu_id: self.menu_id,
            parent_id: self.parent_id,
            menu_name: self.menu_name,
            order_num: self.order_num,
            path: self.path,
            component: self.component,
            query: self.query,
            route_name: self.route_name,
            is_frame: self.is_frame,
            is_cache: self.is_cache,
            menu_type: self.menu_type,
            visible: self.visible,
            status: self.status,
            perms: self.perms,
            icon: self.icon,
            remark: self.remark,
            operator,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct UpsertDictType {
    pub dict_id: Option<i64>,
    pub dict_name: String,
    pub dict_type: String,
    #[serde(default="zero")]
    pub status: String,
    pub remark: Option<String>,
}

impl UpsertDictType {
    pub fn command(self, operator: String) -> UpsertDictTypeCmd {
        UpsertDictTypeCmd {
            dict_id: self.dict_id,
            dict_name: self.dict_name,
            dict_type: self.dict_type,
            status: self.status,
            remark: self.remark,
            operator,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct UpsertDictData {
    pub dict_code: Option<i64>,
    pub dict_sort: i32,
    pub dict_label: String,
    pub dict_value: String,
    pub dict_type: String,
    pub css_class: Option<String>,
    pub list_class: Option<String>,
    pub is_default: String,
    #[serde(default="zero")]
    pub status: String,
    pub remark: Option<String>,
}

impl UpsertDictData {
    pub fn command(self, operator: String) -> UpsertDictDataCmd {
        UpsertDictDataCmd {
            dict_code: self.dict_code,
            dict_sort: self.dict_sort,
            dict_label: self.dict_label,
            dict_value: self.dict_value,
            dict_type: self.dict_type,
            css_class: self.css_class,
            list_class: self.list_class,
            is_default: self.is_default,
            status: self.status,
            remark: self.remark,
            operator,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct UpsertConfig {
    pub config_id: Option<i64>,
    pub config_name: String,
    pub config_key: String,
    pub config_value: String,
    pub config_type: String,
    pub remark: Option<String>,
}

impl UpsertConfig {
    pub fn command(self, operator: String) -> UpsertConfigCmd {
        UpsertConfigCmd {
            config_id: self.config_id,
            config_name: self.config_name,
            config_key: self.config_key,
            config_value: self.config_value,
            config_type: self.config_type,
            remark: self.remark,
            operator,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct UpsertTenant {
    pub id: Option<i64>,
    pub owner_user_id: i64,
    pub tenant_code: String,
    pub tenant_name: String,
    pub tenant_type: String,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub bind_domain: Option<String>,
    #[serde(default, with="rustdns_core::serde_dt::option")]
    pub expire_time: Option<DateTime<Utc>>,
    #[serde(default)]
    pub commission_rate: Decimal,
    #[serde(default="zero")]
    pub status: String,
    #[serde(default)]
    pub can_edit_site_info: bool,
    #[serde(default)]
    pub can_bind_own_domain: bool,
    #[serde(default)]
    pub can_manage_own_domains: bool,
    #[serde(default)]
    pub can_config_payment: bool,
    #[serde(default)]
    pub can_config_smtp: bool,
    #[serde(default)]
    pub can_view_own_users: bool,
    #[serde(default)]
    pub can_manage_own_users: bool,
    #[serde(default)]
    pub can_view_orders: bool,
    #[serde(default)]
    pub can_view_records: bool,
}

impl UpsertTenant {
    pub fn command(self, operator: String) -> UpsertTenantCmd {
        UpsertTenantCmd {
            id: self.id,
            owner_user_id: self.owner_user_id,
            tenant_code: self.tenant_code,
            tenant_name: self.tenant_name,
            tenant_type: self.tenant_type,
            contact_name: self.contact_name,
            contact_phone: self.contact_phone,
            bind_domain: self.bind_domain,
            expire_time: self.expire_time,
            commission_rate: self.commission_rate,
            status: self.status,
            can_edit_site_info: self.can_edit_site_info,
            can_bind_own_domain: self.can_bind_own_domain,
            can_manage_own_domains: self.can_manage_own_domains,
            can_config_payment: self.can_config_payment,
            can_config_smtp: self.can_config_smtp,
            can_view_own_users: self.can_view_own_users,
            can_manage_own_users: self.can_manage_own_users,
            can_view_orders: self.can_view_orders,
            can_view_records: self.can_view_records,
            operator,
        }
    }
}
