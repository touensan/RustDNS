use chrono::NaiveDateTime;
use rustdns_core::models::*;
use sqlx::{Row, mysql::MySqlRow};

pub(crate) trait DecodeRow: Sized {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error>;
}

impl DecodeRow for DeptRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            dept_id: row.try_get("dept_id")?,
            parent_id: row.try_get("parent_id")?,
            ancestors: row.try_get("ancestors")?,
            dept_name: row.try_get("dept_name")?,
            order_num: row.try_get("order_num")?,
            leader: row.try_get("leader")?,
            phone: row.try_get("phone")?,
            email: row.try_get("email")?,
            status: row.try_get("status")?,
            del_flag: row.try_get("del_flag")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for UserRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            user_id: row.try_get("user_id")?,
            dept_id: row.try_get("dept_id")?,
            user_name: row.try_get("user_name")?,
            nick_name: row.try_get("nick_name")?,
            user_type: row.try_get("user_type")?,
            email: row.try_get::<Option<String>, _>("email")?.unwrap_or_default(),
            phonenumber: row.try_get("phonenumber")?,
            sex: row.try_get("sex")?,
            avatar: row.try_get("avatar")?,
            password_hash: row.try_get("password")?,
            status: row.try_get("status")?,
            del_flag: row.try_get("del_flag")?,
            login_ip: row.try_get("login_ip")?,
            login_date: row.try_get::<Option<NaiveDateTime>, _>("login_date")?.map(|v| v.and_utc()),
            pwd_update_date: row.try_get::<Option<NaiveDateTime>, _>("pwd_update_date")?.map(|v| v.and_utc()),
            auth_version: row.try_get("auth_version")?,
            create_by: row.try_get("create_by")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
            update_by: row.try_get("update_by")?,
            update_time: row.try_get::<Option<NaiveDateTime>, _>("update_time")?.map(|v| v.and_utc()),
            remark: row.try_get("remark")?,
        })
    }
}

impl DecodeRow for PostRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            post_id: row.try_get("post_id")?,
            post_code: row.try_get("post_code")?,
            post_name: row.try_get("post_name")?,
            post_sort: row.try_get("post_sort")?,
            status: row.try_get("status")?,
            remark: row.try_get("remark")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for RoleRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            role_id: row.try_get("role_id")?,
            role_name: row.try_get("role_name")?,
            role_key: row.try_get("role_key")?,
            role_sort: row.try_get("role_sort")?,
            data_scope: row.try_get("data_scope")?,
            menu_check_strictly: row.try_get("menu_check_strictly")?,
            dept_check_strictly: row.try_get("dept_check_strictly")?,
            status: row.try_get("status")?,
            del_flag: row.try_get("del_flag")?,
            remark: row.try_get("remark")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for MenuRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            menu_id: row.try_get("menu_id")?,
            menu_name: row.try_get("menu_name")?,
            parent_id: row.try_get("parent_id")?,
            order_num: row.try_get("order_num")?,
            path: row.try_get("path")?,
            component: row.try_get("component")?,
            query: row.try_get("query")?,
            route_name: row.try_get("route_name")?,
            is_frame: row.try_get("is_frame")?,
            is_cache: row.try_get("is_cache")?,
            menu_type: row.try_get("menu_type")?,
            visible: row.try_get("visible")?,
            status: row.try_get("status")?,
            perms: row.try_get("perms")?,
            icon: row.try_get("icon")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
            remark: row.try_get("remark")?,
        })
    }
}

impl DecodeRow for DictTypeRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            dict_id: row.try_get("dict_id")?,
            dict_name: row.try_get("dict_name")?,
            dict_type: row.try_get("dict_type")?,
            status: row.try_get("status")?,
            remark: row.try_get("remark")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for DictDataRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            dict_code: row.try_get("dict_code")?,
            dict_sort: row.try_get("dict_sort")?,
            dict_label: row.try_get("dict_label")?,
            dict_value: row.try_get("dict_value")?,
            dict_type: row.try_get("dict_type")?,
            css_class: row.try_get("css_class")?,
            list_class: row.try_get("list_class")?,
            is_default: row.try_get("is_default")?,
            status: row.try_get("status")?,
            remark: row.try_get("remark")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for SysConfigRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            config_id: row.try_get("config_id")?,
            config_name: row.try_get("config_name")?,
            config_key: row.try_get("config_key")?,
            config_value: row.try_get("config_value")?,
            config_type: row.try_get("config_type")?,
            remark: row.try_get("remark")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for NoticeRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            notice_id: row.try_get("notice_id")?,
            notice_title: row.try_get("notice_title")?,
            notice_type: row.try_get("notice_type")?,
            notice_content: row.try_get("notice_content")?,
            status: row.try_get("status")?,
            popup_flag: row.try_get("popup_flag")?,
            register_popup_flag: row.try_get("register_popup_flag")?,
            popup_daily_flag: row.try_get("popup_daily_flag")?,
            top_flag: row.try_get("top_flag")?,
            is_read: row.try_get::<i64, _>("is_read")? != 0,
            create_by: row.try_get("create_by")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
            publish_time: row.try_get::<Option<NaiveDateTime>, _>("publish_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for OperLogRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            oper_id: row.try_get("oper_id")?,
            title: row.try_get("title")?,
            business_type: row.try_get("business_type")?,
            method: row.try_get("method")?,
            request_method: row.try_get("request_method")?,
            operator_type: row.try_get("operator_type")?,
            oper_name: row.try_get("oper_name")?,
            dept_name: row.try_get("dept_name")?,
            oper_url: row.try_get("oper_url")?,
            oper_ip: row.try_get("oper_ip")?,
            oper_location: row.try_get("oper_location")?,
            oper_param: row.try_get("oper_param")?,
            json_result: row.try_get("json_result")?,
            status: row.try_get("status")?,
            error_msg: row.try_get("error_msg")?,
            oper_time: row.try_get::<Option<NaiveDateTime>, _>("oper_time")?.map(|v| v.and_utc()),
            cost_time: row.try_get("cost_time")?,
        })
    }
}

impl DecodeRow for LoginInfoRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            info_id: row.try_get("info_id")?,
            user_name: row.try_get("user_name")?,
            ipaddr: row.try_get("ipaddr")?,
            login_location: row.try_get("login_location")?,
            browser: row.try_get("browser")?,
            os: row.try_get("os")?,
            status: row.try_get("status")?,
            msg: row.try_get("msg")?,
            login_time: row.try_get::<Option<NaiveDateTime>, _>("login_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for TenantRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            owner_user_id: row.try_get("owner_user_id")?,
            tenant_code: row.try_get("tenant_code")?,
            tenant_name: row.try_get("tenant_name")?,
            tenant_type: row.try_get("tenant_type")?,
            contact_name: row.try_get("contact_name")?,
            contact_phone: row.try_get("contact_phone")?,
            bind_domain: row.try_get("bind_domain")?,
            expire_time: row.try_get::<Option<NaiveDateTime>, _>("expire_time")?.map(|v| v.and_utc()),
            commission_rate: row.try_get("commission_rate")?,
            status: row.try_get("status")?,
            can_edit_site_info: row.try_get("can_edit_site_info")?,
            can_bind_own_domain: row.try_get("can_bind_own_domain")?,
            can_manage_own_domains: row.try_get("can_manage_own_domains")?,
            can_config_payment: row.try_get("can_config_payment")?,
            can_config_smtp: row.try_get("can_config_smtp")?,
            can_view_own_users: row.try_get("can_view_own_users")?,
            can_manage_own_users: row.try_get("can_manage_own_users")?,
            can_view_orders: row.try_get("can_view_orders")?,
            can_view_records: row.try_get("can_view_records")?,
            del_flag: row.try_get("del_flag")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for MemberGroupRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            tenant_id: row.try_get("tenant_id")?,
            group_code: row.try_get("group_code")?,
            group_name: row.try_get("group_name")?,
            lowest_points: row.try_get("lowest_points")?,
            sold_points: row.try_get("sold_points")?,
            discount_rate: row.try_get("discount_rate")?,
            max_records: row.try_get("max_records")?,
            require_real_name: row.try_get("require_real_name")?,
            allow_hidden_domain: row.try_get("allow_hidden_domain")?,
            default_flag: row.try_get("default_flag")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
        })
    }
}

impl DecodeRow for UserMemberRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            group_id: row.try_get("group_id")?,
            tenant_id: row.try_get("tenant_id")?,
            start_time: row.try_get::<Option<NaiveDateTime>, _>("start_time")?.map(|v| v.and_utc()),
            expire_time: row.try_get::<Option<NaiveDateTime>, _>("expire_time")?.map(|v| v.and_utc()),
            status: row.try_get("status")?,
            group_name: row.try_get("group_name")?,
        })
    }
}

impl DecodeRow for UserProfileRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            user_id: row.try_get("user_id")?,
            tenant_id: row.try_get("tenant_id")?,
            parent_user_id: row.try_get("parent_user_id")?,
            user_category: row.try_get("user_category")?,
            realname_status: row.try_get("realname_status")?,
            real_name_masked: row.try_get("real_name_masked")?,
            idcard_masked: row.try_get("idcard_masked")?,
            phone_auth_status: row.try_get("phone_auth_status")?,
            new_user_guide_dismissed: row.try_get("new_user_guide_dismissed")?,
            exchange_spotlight_dismissed: row.try_get("exchange_spotlight_dismissed")?,
            register_source: row.try_get("register_source")?,
            status: row.try_get("status")?,
            user_name: row.try_get("user_name")?,
            nick_name: row.try_get("nick_name")?,
            email: row.try_get("email")?,
            point_balance: row.try_get::<Option<rust_decimal::Decimal>, _>("point_balance")?
                .unwrap_or_default(),
            member_group_id: row.try_get("member_group_id")?,
            member_group_name: row.try_get("member_group_name")?,
            tenant_name: row.try_get("tenant_name")?,
        })
    }
}

impl DecodeRow for SiteMessageRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            tenant_id: row.try_get("tenant_id")?,
            msg_title: row.try_get("msg_title")?,
            msg_content: row.try_get("msg_content")?,
            msg_type: row.try_get("msg_type")?,
            read_status: row.try_get("read_status")?,
            read_time: row.try_get::<Option<NaiveDateTime>, _>("read_time")?.map(|v| v.and_utc()),
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for RecordTypeRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            type_code: row.try_get("type_code")?,
            type_name: row.try_get("type_name")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
        })
    }
}

impl DecodeRow for DomainRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            aggregate_domain_id: row.try_get("aggregate_domain_id")?,
            domain_name: row.try_get("domain_name")?,
            provider_code: row.try_get("provider_code")?,
            provider_type: row.try_get("provider_type")?,
            filing_number: row.try_get("filing_number")?,
            filing_type: row.try_get("filing_type")?,
            base_points: row.try_get("base_points")?,
            require_real_name: row.try_get("require_real_name")?,
            risk_detection_enabled: row.try_get("risk_detection_enabled")?,
            shared: row.try_get("shared")?,
            blocked_prefixes: row.try_get("blocked_prefixes")?,
            group_id: row.try_get("group_id")?,
            hidden_status: row.try_get("hidden_status")?,
            tag: row.try_get("tag")?,
            price_mode: row.try_get("price_mode")?,
            discount_template_id: row.try_get("discount_template_id")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
            tenant_id: row.try_get("tenant_id")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for DomainPlanRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            domain_id: row.try_get("domain_id")?,
            plan_name: row.try_get("plan_name")?,
            days: row.try_get("days")?,
            lowest_points: row.try_get("lowest_points")?,
            sold_points: row.try_get("sold_points")?,
            renewal_points: row.try_get("renewal_points")?,
            merchant_points: row.try_get("merchant_points")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
            tenant_id: row.try_get("tenant_id")?,
            domain_name: row.try_get("domain_name")?,
        })
    }
}

impl DecodeRow for DnsRecordItem {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            record_version: row.try_get("record_version")?,
            pending_delete_task_id: row.try_get("pending_delete_task_id")?,
            record_no: row.try_get("record_no")?,
            user_id: row.try_get("user_id")?,
            domain_id: row.try_get("domain_id")?,
            plan_id: row.try_get("plan_id")?,
            aggregate_record_id: row.try_get("aggregate_record_id")?,
            host_record: row.try_get("host_record")?,
            fqdn: row.try_get("fqdn")?,
            main_domain: row.try_get("main_domain")?,
            provider_type: row.try_get("provider_type")?,
            record_type: row.try_get("record_type")?,
            record_line: row.try_get("record_line")?,
            record_value: row.try_get("record_value")?,
            ttl: row.try_get("ttl")?,
            expire_time: row.try_get::<Option<NaiveDateTime>, _>("expire_time")?.map(|v| v.and_utc()),
            status: row.try_get("status")?,
            sync_status: row.try_get("sync_status")?,
            sync_error: row.try_get("sync_error")?,
            tag: row.try_get("tag")?,
            pause_reason: row.try_get("pause_reason")?,
            ssl_enabled: row.try_get("ssl_enabled")?,
            force_https: row.try_get("force_https")?,
            ssl_status: row.try_get("ssl_status")?,
            tenant_id: row.try_get("tenant_id")?,
            del_flag: row.try_get("del_flag")?,
            user_name: row.try_get("user_name")?,
            domain_name: row.try_get("domain_name")?,
            plan_name: row.try_get("plan_name")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
            update_time: row.try_get::<Option<NaiveDateTime>, _>("update_time")?.map(|v| v.and_utc()),
        })
    }
}

use rustdns_core::dns_models::*;

impl DecodeRow for PublicDomainRow {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            domain_name: row.try_get("domain_name")?,
            filing_number: row.try_get("filing_number")?,
            filing_type: row.try_get("filing_type")?,
            base_points: row.try_get("base_points")?,
            require_real_name: row.try_get("require_real_name")?,
            tag: row.try_get("tag")?,
            price_mode: row.try_get("price_mode")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
        })
    }
}

impl DecodeRow for DomainTagRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            tag_code: row.try_get("tag_code")?,
            tag_name: row.try_get("tag_name")?,
            tag_type: row.try_get("tag_type")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
        })
    }
}

impl DecodeRow for DiscountTemplateRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            template_name: row.try_get("template_name")?,
            activity_name: row.try_get("activity_name")?,
            monthly_rate: row.try_get("monthly_rate")?,
            quarterly_rate: row.try_get("quarterly_rate")?,
            semiannual_rate: row.try_get("semiannual_rate")?,
            yearly_rate: row.try_get("yearly_rate")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
            tenant_id: row.try_get("tenant_id")?,
        })
    }
}

impl DecodeRow for ProxyNodeRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            node_code: row.try_get("node_code")?,
            node_name: row.try_get("node_name")?,
            node_url: row.try_get("node_url")?,
            entry_host: row.try_get("entry_host")?,
            bt_config_ref: row.try_get("bt_config_ref")?,
            health_status: row.try_get("health_status")?,
            capacity_limit: row.try_get("capacity_limit")?,
            used_capacity: row.try_get("used_capacity")?,
            last_check_time: row.try_get::<Option<NaiveDateTime>, _>("last_check_time")?.map(|v| v.and_utc()),
            last_check_message: row.try_get("last_check_message")?,
            last_bt_status: row.try_get("last_bt_status")?,
            status: row.try_get("status")?,
            config_json: row.try_get("config_json")?,
            tenant_id: row.try_get("tenant_id")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for ProxySiteRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            mapping_no: row.try_get("mapping_no")?,
            record_id: row.try_get("record_id")?,
            user_id: row.try_get("user_id")?,
            tenant_id: row.try_get("tenant_id")?,
            node_id: row.try_get("node_id")?,
            bt_site_id: row.try_get("bt_site_id")?,
            site_name: row.try_get("site_name")?,
            access_domain: row.try_get("access_domain")?,
            origin_url: row.try_get("origin_url")?,
            proxy_path: row.try_get("proxy_path")?,
            proxy_host_header: row.try_get("proxy_host_header")?,
            proxy_timeout_seconds: row.try_get("proxy_timeout_seconds")?,
            cache_enabled: row.try_get("cache_enabled")?,
            ssl_enabled: row.try_get("ssl_enabled")?,
            force_https: row.try_get("force_https")?,
            rewrite_config_path: row.try_get("rewrite_config_path")?,
            proxy_config: row.try_get("proxy_config")?,
            status: row.try_get("status")?,
            bind_status: row.try_get("bind_status")?,
            proxy_status: row.try_get("proxy_status")?,
            last_action: row.try_get("last_action")?,
            last_success: row.try_get("last_success")?,
            last_message: row.try_get("last_message")?,
            last_action_time: row.try_get::<Option<NaiveDateTime>, _>("last_action_time")?.map(|v| v.and_utc()),
            last_operation_id: row.try_get("last_operation_id")?,
            node_name: row.try_get("node_name")?,
            record_no: row.try_get("record_no")?,
            fqdn: row.try_get("fqdn")?,
            user_name: row.try_get("user_name")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for ProxyOperationLogRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            node_id: row.try_get("node_id")?,
            proxy_site_id: row.try_get("proxy_site_id")?,
            record_id: row.try_get("record_id")?,
            mapping_no: row.try_get("mapping_no")?,
            operation: row.try_get("operation")?,
            request_payload: row.try_get("request_payload")?,
            response_status: row.try_get("response_status")?,
            response_body: row.try_get("response_body")?,
            success: i32::from(row.try_get::<i8, _>("success")?),
            message: row.try_get("message")?,
            tenant_id: row.try_get("tenant_id")?,
            node_name: row.try_get("node_name")?,
            site_name: row.try_get("site_name")?,
            access_domain: row.try_get("access_domain")?,
            record_no: row.try_get("record_no")?,
            create_time: row.try_get::<Option<NaiveDateTime>, _>("create_time")?.map(|v| v.and_utc()),
        })
    }
}

impl DecodeRow for DnsPauseWindowRecord {
    fn decode(row: &MySqlRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            record_id: row.try_get("record_id")?,
            record_no: row.try_get("record_no")?,
            fqdn: row.try_get("fqdn")?,
            user_id: row.try_get("user_id")?,
            tenant_id: row.try_get("tenant_id")?,
            domain_id: row.try_get("domain_id")?,
            paused_at: row.try_get::<NaiveDateTime, _>("paused_at")?.and_utc(),
            task_id: row.try_get("task_id")?,
        })
    }
}
