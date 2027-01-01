CREATE TABLE IF NOT EXISTS `dnsr1_point_package` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL,
  `package_name` VARCHAR(100) NOT NULL,
  `package_type` VARCHAR(24) NOT NULL,
  `amount` DECIMAL(18,2) NOT NULL,
  `points` DECIMAL(18,4) NOT NULL,
  `visible_to_user` INT NOT NULL DEFAULT 1,
  `sort_order` INT NOT NULL DEFAULT 0,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  `create_by` BIGINT NOT NULL,
  `update_by` BIGINT NOT NULL,
  `create_time` DATETIME(6) NOT NULL,
  `update_time` DATETIME(6) NOT NULL,
  KEY `ix_display` (`tenant_id`, `del_flag`, `status`, `visible_to_user`, `sort_order`, `id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_payment_order` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `order_no` VARCHAR(64) CHARACTER SET ascii COLLATE ascii_general_ci NOT NULL,
  `tenant_id` BIGINT NOT NULL,
  `user_id` BIGINT NOT NULL,
  `package_id` BIGINT NULL,
  `package_type` VARCHAR(24) NOT NULL,
  `subject` VARCHAR(100) NOT NULL,
  `gateway_code` VARCHAR(16) NOT NULL,
  `merchant_pid` VARCHAR(64) NOT NULL,
  `api_mode` CHAR(2) NOT NULL,
  `payment_type` VARCHAR(16) NOT NULL,
  `gateway_trade_no` VARCHAR(128) CHARACTER SET ascii COLLATE ascii_general_ci NULL,
  `amount` DECIMAL(18,2) NOT NULL,
  `payable_amount` DECIMAL(18,2) NOT NULL,
  `fee_rate_percent` DECIMAL(6,4) NOT NULL,
  `gateway_amount` DECIMAL(18,2) NULL,
  `points` DECIMAL(18,4) NOT NULL,
  `status` INT NOT NULL DEFAULT 0,
  `client_ip` VARCHAR(64) NOT NULL,
  `create_time` DATETIME(6) NOT NULL,
  `paid_time` DATETIME(6) NULL,
  `last_notify_time` DATETIME(6) NULL,
  `notify_count` INT NOT NULL DEFAULT 0,
  UNIQUE KEY `uk_order` (`order_no`),
  UNIQUE KEY `uk_trade` (`gateway_code`, `gateway_trade_no`),
  KEY `ix_tenant` (`tenant_id`, `user_id`, `id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_payment_notify_log` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL,
  `order_no` VARCHAR(64) NOT NULL,
  `source` VARCHAR(24) NOT NULL,
  `outcome` VARCHAR(32) NOT NULL,
  `signature_verified` TINYINT(1) NULL,
  `request_sha256` BINARY(32) NULL,
  `operator_id` BIGINT NULL,
  `reason` VARCHAR(255) NULL,
  `create_time` DATETIME(6) NOT NULL,
  KEY `ix_order` (`tenant_id`, `order_no`, `id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_payment_outbox` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL,
  `user_id` BIGINT NOT NULL,
  `order_no` VARCHAR(64) NOT NULL,
  `ledger_id` BIGINT NOT NULL,
  `event_type` VARCHAR(32) NOT NULL,
  `status` VARCHAR(16) NOT NULL DEFAULT 'PENDING',
  `create_time` DATETIME(6) NOT NULL,
  UNIQUE KEY `uk_event` (`event_type`, `order_no`),
  KEY `ix_pending` (`status`, `id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
