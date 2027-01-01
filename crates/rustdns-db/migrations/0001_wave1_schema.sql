CREATE TABLE IF NOT EXISTS `rustdns_schema_migration` (
  `version` BIGINT UNSIGNED NOT NULL PRIMARY KEY,
  `checksum` BINARY(32) NOT NULL,
  `state` VARCHAR(12) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL,
  `step_no` INT UNSIGNED NOT NULL DEFAULT 0,
  `started_at` DATETIME(6) NOT NULL,
  `finished_at` DATETIME(6) NULL,
  `error_code` VARCHAR(64) CHARACTER SET ascii COLLATE ascii_general_ci NULL,
  KEY `ix_state` (`state`, `version`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_session` (
  `sid_hash` BINARY(32) NOT NULL PRIMARY KEY,
  `session_public_id` CHAR(32) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL UNIQUE,
  `tenant_id` BIGINT NOT NULL,
  `user_id` BIGINT NOT NULL,
  `impersonator_user_id` BIGINT NULL,
  `auth_version` BIGINT NOT NULL,
  `issued_at` DATETIME(6) NOT NULL,
  `last_seen` DATETIME(6) NOT NULL,
  `expires_at` DATETIME(6) NOT NULL,
  `revoked_at` DATETIME(6) NULL,
  `ip_addr` VARCHAR(64) NOT NULL,
  `ua_summary` VARCHAR(160) NOT NULL,
  KEY `ix_user` (`user_id`, `revoked_at`),
  KEY `ix_actor` (`impersonator_user_id`, `revoked_at`),
  KEY `ix_online` (`tenant_id`, `revoked_at`, `last_seen`, `sid_hash`),
  KEY `ix_exp` (`expires_at`, `sid_hash`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_captcha` (
  `challenge` BINARY(16) NOT NULL PRIMARY KEY,
  `scope_hash` BINARY(32) NOT NULL,
  `answer_mac` BINARY(32) NOT NULL,
  `expires_at` DATETIME(6) NOT NULL,
  `consumed_at` DATETIME(6) NULL,
  KEY `ix_exp` (`expires_at`, `challenge`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_rate_limit` (
  `scope_hash` BINARY(32) NOT NULL PRIMARY KEY,
  `window_end` DATETIME(6) NOT NULL,
  `hits` INT UNSIGNED NOT NULL DEFAULT 0,
  `blocked_until` DATETIME(6) NULL,
  `purge_at` DATETIME(6) NOT NULL,
  KEY `ix_purge` (`purge_at`, `scope_hash`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_job_lease` (
  `job_key` VARBINARY(160) NOT NULL PRIMARY KEY,
  `owner` BINARY(16) NULL,
  `lease_until` DATETIME(6) NULL,
  `fencing_token` BIGINT UNSIGNED NOT NULL DEFAULT 0,
  KEY `ix_due` (`lease_until`, `job_key`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_api_key` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `user_id` BIGINT NOT NULL,
  `tenant_id` BIGINT NOT NULL,
  `key_prefix` VARCHAR(16) NOT NULL,
  `key_hash` BINARY(32) NOT NULL UNIQUE,
  `name` VARCHAR(64) NOT NULL,
  `scopes_json` JSON NOT NULL,
  `domain_ids_json` JSON NULL,
  `record_ids_json` JSON NULL,
  `expires_at` DATETIME(6) NULL,
  `revoked_at` DATETIME(6) NULL,
  `last_used_at` DATETIME(6) NULL,
  KEY `ix_owner` (`tenant_id`, `user_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_user_role` (
  `user_id` BIGINT NOT NULL,
  `role_id` BIGINT NOT NULL,
  PRIMARY KEY (`user_id`, `role_id`),
  KEY `ix_role` (`role_id`, `user_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_role_menu` (
  `role_id` BIGINT NOT NULL,
  `menu_id` BIGINT NOT NULL,
  PRIMARY KEY (`role_id`, `menu_id`),
  KEY `ix_menu` (`menu_id`, `role_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_role_dept` (
  `role_id` BIGINT NOT NULL,
  `dept_id` BIGINT NOT NULL,
  PRIMARY KEY (`role_id`, `dept_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_user_post` (
  `user_id` BIGINT NOT NULL,
  `post_id` BIGINT NOT NULL,
  PRIMARY KEY (`user_id`, `post_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_notice_read` (
  `user_id` BIGINT NOT NULL,
  `notice_id` BIGINT NOT NULL,
  `read_time` DATETIME(6) NOT NULL,
  PRIMARY KEY (`user_id`, `notice_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_point_account` (
  `user_id` BIGINT NOT NULL,
  `balance` DECIMAL(18,4) NOT NULL DEFAULT 0.0000,
  `frozen_balance` DECIMAL(18,4) NOT NULL DEFAULT 0.0000,
  `version` BIGINT NOT NULL DEFAULT 0,
  `last_ledger_id` BIGINT NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `update_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) ON UPDATE CURRENT_TIMESTAMP(6),
  PRIMARY KEY (`user_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_system_config` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `config_key` VARCHAR(128) NOT NULL,
  `config_value` TEXT NOT NULL,
  UNIQUE KEY `uk_config` (`tenant_id`, `config_key`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_dept` (
  `dept_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `parent_id` BIGINT NOT NULL DEFAULT 0,
  `ancestors` VARCHAR(255) NOT NULL DEFAULT '',
  `dept_name` VARCHAR(255) NOT NULL DEFAULT '',
  `order_num` INT NOT NULL DEFAULT 0,
  `leader` VARCHAR(255) NULL,
  `phone` VARCHAR(255) NULL,
  `email` VARCHAR(255) NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_user` (
  `user_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `dept_id` BIGINT NULL,
  `user_name` VARCHAR(128) NOT NULL,
  `nick_name` VARCHAR(255) NOT NULL DEFAULT '',
  `user_type` VARCHAR(255) NOT NULL DEFAULT '00',
  `email` VARCHAR(255) NULL,
  `phonenumber` VARCHAR(255) NOT NULL DEFAULT '',
  `sex` CHAR(1) NOT NULL DEFAULT '2',
  `avatar` VARCHAR(255) NOT NULL DEFAULT '',
  `password` VARCHAR(255) NOT NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  `login_ip` VARCHAR(255) NOT NULL DEFAULT '',
  `login_date` DATETIME(6) NULL,
  `pwd_update_date` DATETIME(6) NULL,
  `auth_version` BIGINT NOT NULL DEFAULT 0,
  `create_by` VARCHAR(255) NOT NULL DEFAULT '',
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `update_by` VARCHAR(255) NOT NULL DEFAULT '',
  `update_time` DATETIME(6) NULL,
  `remark` VARCHAR(255) NULL,
  UNIQUE KEY `uk_user` (`user_name`),
  UNIQUE KEY `uk_email` (`email`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_post` (
  `post_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `post_code` VARCHAR(128) NOT NULL DEFAULT '',
  `post_name` VARCHAR(255) NOT NULL DEFAULT '',
  `post_sort` INT NOT NULL DEFAULT 0,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `remark` VARCHAR(255) NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  UNIQUE KEY `uk_post` (`post_code`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_role` (
  `role_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `role_name` VARCHAR(255) NOT NULL DEFAULT '',
  `role_key` VARCHAR(128) NOT NULL,
  `role_sort` INT NOT NULL DEFAULT 0,
  `data_scope` VARCHAR(255) NOT NULL DEFAULT '1',
  `menu_check_strictly` TINYINT(1) NOT NULL DEFAULT 0,
  `dept_check_strictly` TINYINT(1) NOT NULL DEFAULT 0,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  `remark` VARCHAR(255) NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `create_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_time` DATETIME(6) NULL,
  UNIQUE KEY `uk_role` (`role_key`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_menu` (
  `menu_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `menu_name` VARCHAR(255) NOT NULL DEFAULT '',
  `parent_id` BIGINT NOT NULL DEFAULT 0,
  `order_num` INT NOT NULL DEFAULT 0,
  `path` VARCHAR(255) NOT NULL DEFAULT '',
  `component` VARCHAR(255) NULL,
  `query` VARCHAR(255) NULL,
  `route_name` VARCHAR(255) NOT NULL DEFAULT '',
  `is_frame` CHAR(1) NOT NULL DEFAULT '1',
  `is_cache` CHAR(1) NOT NULL DEFAULT '0',
  `menu_type` CHAR(1) NOT NULL DEFAULT '',
  `visible` CHAR(1) NOT NULL DEFAULT '0',
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `perms` VARCHAR(255) NULL,
  `icon` VARCHAR(255) NOT NULL DEFAULT '#',
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `remark` VARCHAR(255) NULL,
  `create_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_time` DATETIME(6) NULL,
  KEY `ix_parent` (`parent_id`, `order_num`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_dict_type` (
  `dict_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `dict_name` VARCHAR(255) NOT NULL DEFAULT '',
  `dict_type` VARCHAR(128) NOT NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `remark` VARCHAR(255) NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `create_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_time` DATETIME(6) NULL,
  UNIQUE KEY `uk_type` (`dict_type`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_dict_data` (
  `dict_code` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `dict_sort` INT NOT NULL DEFAULT 0,
  `dict_label` VARCHAR(255) NOT NULL DEFAULT '',
  `dict_value` VARCHAR(128) NOT NULL,
  `dict_type` VARCHAR(128) NOT NULL,
  `css_class` VARCHAR(255) NULL,
  `list_class` VARCHAR(255) NULL,
  `is_default` CHAR(1) NOT NULL DEFAULT 'N',
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `remark` VARCHAR(255) NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `create_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_time` DATETIME(6) NULL,
  UNIQUE KEY `uk_value` (`dict_type`, `dict_value`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_config` (
  `config_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `config_name` VARCHAR(255) NOT NULL DEFAULT '',
  `config_key` VARCHAR(128) NOT NULL,
  `config_value` MEDIUMTEXT NOT NULL,
  `config_type` CHAR(1) NOT NULL DEFAULT 'N',
  `remark` VARCHAR(255) NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `create_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_time` DATETIME(6) NULL,
  UNIQUE KEY `uk_config` (`config_key`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_notice` (
  `notice_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `notice_title` VARCHAR(255) NOT NULL DEFAULT '',
  `notice_type` VARCHAR(255) NOT NULL DEFAULT '',
  `notice_content` MEDIUMTEXT NOT NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `popup_flag` TINYINT(1) NOT NULL DEFAULT 0,
  `register_popup_flag` TINYINT(1) NOT NULL DEFAULT 0,
  `popup_daily_flag` TINYINT(1) NOT NULL DEFAULT 0,
  `top_flag` TINYINT(1) NOT NULL DEFAULT 0,
  `create_by` VARCHAR(255) NOT NULL DEFAULT '',
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `publish_time` DATETIME(6) NULL
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_oper_log` (
  `oper_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `title` VARCHAR(255) NOT NULL DEFAULT '',
  `business_type` INT NOT NULL DEFAULT 0,
  `method` VARCHAR(255) NOT NULL DEFAULT '',
  `request_method` VARCHAR(255) NOT NULL DEFAULT '',
  `operator_type` INT NOT NULL DEFAULT 0,
  `oper_name` VARCHAR(255) NOT NULL DEFAULT '',
  `dept_name` VARCHAR(255) NOT NULL DEFAULT '',
  `oper_url` VARCHAR(255) NOT NULL DEFAULT '',
  `oper_ip` VARCHAR(255) NOT NULL DEFAULT '',
  `oper_location` VARCHAR(255) NOT NULL DEFAULT '',
  `oper_param` MEDIUMTEXT NOT NULL,
  `json_result` MEDIUMTEXT NOT NULL,
  `status` INT NOT NULL DEFAULT 0,
  `error_msg` MEDIUMTEXT NOT NULL,
  `oper_time` DATETIME(6) NULL,
  `cost_time` BIGINT NOT NULL DEFAULT 0,
  KEY `ix_time` (`oper_time`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `sys_logininfor` (
  `info_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `user_name` VARCHAR(128) NOT NULL,
  `ipaddr` VARCHAR(255) NOT NULL DEFAULT '',
  `login_location` VARCHAR(255) NOT NULL DEFAULT '',
  `browser` VARCHAR(255) NOT NULL DEFAULT '',
  `os` VARCHAR(255) NOT NULL DEFAULT '',
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `msg` VARCHAR(255) NOT NULL DEFAULT '',
  `login_time` DATETIME(6) NULL,
  KEY `ix_time` (`login_time`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_tenant` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `owner_user_id` BIGINT NOT NULL,
  `tenant_code` VARCHAR(128) NOT NULL DEFAULT '',
  `tenant_name` VARCHAR(255) NOT NULL DEFAULT '',
  `tenant_type` VARCHAR(255) NOT NULL DEFAULT '',
  `contact_name` VARCHAR(255) NULL,
  `contact_phone` VARCHAR(255) NULL,
  `bind_domain` VARCHAR(255) NULL,
  `expire_time` DATETIME(6) NULL,
  `commission_rate` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `can_edit_site_info` TINYINT(1) NOT NULL DEFAULT 0,
  `can_bind_own_domain` TINYINT(1) NOT NULL DEFAULT 0,
  `can_manage_own_domains` TINYINT(1) NOT NULL DEFAULT 0,
  `can_config_payment` TINYINT(1) NOT NULL DEFAULT 0,
  `can_config_smtp` TINYINT(1) NOT NULL DEFAULT 0,
  `can_view_own_users` TINYINT(1) NOT NULL DEFAULT 0,
  `can_manage_own_users` TINYINT(1) NOT NULL DEFAULT 0,
  `can_view_orders` TINYINT(1) NOT NULL DEFAULT 0,
  `can_view_records` TINYINT(1) NOT NULL DEFAULT 0,
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `create_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_by` VARCHAR(128) NOT NULL DEFAULT '',
  `update_time` DATETIME(6) NULL,
  UNIQUE KEY `uk_code` (`tenant_code`),
  UNIQUE KEY `uk_domain` (`bind_domain`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_member_group` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `group_code` VARCHAR(128) NOT NULL DEFAULT '',
  `group_name` VARCHAR(255) NOT NULL DEFAULT '',
  `lowest_points` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `sold_points` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `discount_rate` DECIMAL(20,6) NOT NULL DEFAULT 1,
  `max_records` INT NOT NULL DEFAULT 0,
  `require_real_name` TINYINT(1) NOT NULL DEFAULT 0,
  `allow_hidden_domain` TINYINT(1) NOT NULL DEFAULT 0,
  `default_flag` TINYINT(1) NOT NULL DEFAULT 0,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `sort_order` INT NOT NULL DEFAULT 0,
  UNIQUE KEY `uk_group` (`tenant_id`, `group_code`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_user_member` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `user_id` BIGINT NOT NULL,
  `group_id` BIGINT NOT NULL,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `start_time` DATETIME(6) NULL,
  `expire_time` DATETIME(6) NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  UNIQUE KEY `uk_user` (`user_id`, `tenant_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_user_profile` (
  `user_id` BIGINT NOT NULL PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `parent_user_id` BIGINT NULL,
  `user_category` VARCHAR(255) NOT NULL DEFAULT 'NORMAL',
  `realname_status` INT NOT NULL DEFAULT 0,
  `real_name_masked` VARCHAR(255) NULL,
  `idcard_masked` VARCHAR(255) NULL,
  `phone_auth_status` INT NOT NULL DEFAULT 0,
  `new_user_guide_dismissed` TINYINT(1) NOT NULL DEFAULT 0,
  `exchange_spotlight_dismissed` TINYINT(1) NOT NULL DEFAULT 0,
  `register_source` VARCHAR(255) NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  KEY `ix_tenant` (`tenant_id`, `user_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_site_message` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `user_id` BIGINT NOT NULL,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `msg_title` VARCHAR(255) NOT NULL DEFAULT '',
  `msg_content` MEDIUMTEXT NOT NULL,
  `msg_type` VARCHAR(255) NOT NULL DEFAULT '',
  `read_status` INT NOT NULL DEFAULT 0,
  `read_time` DATETIME(6) NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  KEY `ix_user` (`tenant_id`, `user_id`, `id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_record_type` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `type_code` VARCHAR(128) NOT NULL DEFAULT '',
  `type_name` VARCHAR(255) NOT NULL DEFAULT '',
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `sort_order` INT NOT NULL DEFAULT 0,
  UNIQUE KEY `uk_type` (`type_code`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_domain` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `aggregate_domain_id` VARCHAR(255) NULL,
  `domain_name` VARCHAR(255) NOT NULL,
  `provider_code` VARCHAR(255) NOT NULL DEFAULT '',
  `provider_type` VARCHAR(255) NULL,
  `filing_number` VARCHAR(255) NULL,
  `filing_type` VARCHAR(255) NULL,
  `base_points` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `require_real_name` TINYINT(1) NOT NULL DEFAULT 0,
  `risk_detection_enabled` TINYINT(1) NOT NULL DEFAULT 0,
  `shared` TINYINT(1) NOT NULL DEFAULT 0,
  `blocked_prefixes` MEDIUMTEXT NULL,
  `group_id` BIGINT NULL,
  `hidden_status` INT NOT NULL DEFAULT 0,
  `tag` VARCHAR(255) NULL,
  `price_mode` VARCHAR(255) NOT NULL DEFAULT 'FIXED',
  `discount_template_id` BIGINT NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `sort_order` INT NOT NULL DEFAULT 0,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  UNIQUE KEY `uk_name` (`tenant_id`, `domain_name`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_domain_plan` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `domain_id` BIGINT NOT NULL,
  `plan_name` VARCHAR(255) NOT NULL DEFAULT '',
  `days` INT NOT NULL DEFAULT 0,
  `lowest_points` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `sold_points` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `renewal_points` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `merchant_points` DECIMAL(20,6) NOT NULL DEFAULT 0,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `sort_order` INT NOT NULL DEFAULT 0,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  KEY `ix_domain` (`tenant_id`, `domain_id`, `status`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_dns_record` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `record_no` VARCHAR(128) NOT NULL,
  `user_id` BIGINT NOT NULL,
  `domain_id` BIGINT NOT NULL,
  `plan_id` BIGINT NULL,
  `aggregate_record_id` VARCHAR(255) NULL,
  `host_record` VARCHAR(255) NOT NULL DEFAULT '',
  `fqdn` VARCHAR(255) NOT NULL DEFAULT '',
  `active_fqdn` VARCHAR(255) NULL,
  `record_version` BIGINT UNSIGNED NOT NULL DEFAULT 1,
  `pending_delete_task_id` BIGINT NULL,
  `main_domain` VARCHAR(255) NOT NULL DEFAULT '',
  `provider_type` VARCHAR(255) NULL,
  `record_type` VARCHAR(255) NOT NULL DEFAULT '',
  `record_line` VARCHAR(255) NOT NULL DEFAULT '',
  `record_value` MEDIUMTEXT NOT NULL,
  `ttl` INT NOT NULL DEFAULT 0,
  `expire_time` DATETIME(6) NULL,
  `status` INT NOT NULL DEFAULT 0,
  `sync_status` VARCHAR(255) NOT NULL DEFAULT '',
  `sync_error` MEDIUMTEXT NULL,
  `tag` VARCHAR(255) NULL,
  `pause_reason` VARCHAR(255) NULL,
  `risk_detection_enabled` TINYINT(1) NOT NULL DEFAULT 0,
  `ssl_enabled` TINYINT(1) NOT NULL DEFAULT 0,
  `force_https` TINYINT(1) NOT NULL DEFAULT 0,
  `ssl_status` VARCHAR(255) NULL,
  `tenant_id` BIGINT NOT NULL DEFAULT 0,
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `update_time` DATETIME(6) NULL,
  UNIQUE KEY `uk_no` (`record_no`),
  UNIQUE KEY `uk_active_fqdn` (`active_fqdn`),
  KEY `ix_fqdn` (`fqdn`, `id`),
  KEY `ix_owner` (`tenant_id`, `user_id`, `del_flag`, `id`),
  KEY `ix_domain` (`tenant_id`, `domain_id`, `del_flag`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
