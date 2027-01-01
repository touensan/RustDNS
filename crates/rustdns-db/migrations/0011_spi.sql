-- Optional extension infrastructure. No local enforcement or rule data.
CREATE TABLE IF NOT EXISTS `rustdns_extension_binding` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `channel` VARBINARY(16) NOT NULL,
  `provider_code` VARBINARY(128) NOT NULL,
  `tenant_id` BIGINT NOT NULL,
  `resource_ref` VARBINARY(128) NOT NULL,
  `external_id` VARBINARY(128) NOT NULL,
  `revision` BIGINT UNSIGNED NOT NULL,
  `last_sequence` BIGINT UNSIGNED NOT NULL DEFAULT 0,
  `terminal` TINYINT(1) NOT NULL DEFAULT 0,
  UNIQUE KEY `uk_external` (`channel`,`provider_code`,`external_id`),
  UNIQUE KEY `uk_resource` (`channel`,`provider_code`,`tenant_id`,`resource_ref`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_extension_inbox` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `channel` VARBINARY(16) NOT NULL,
  `provider_code` VARBINARY(128) NOT NULL,
  `tenant_id` BIGINT NOT NULL,
  `resource_ref` VARBINARY(128) NOT NULL,
  `external_id` VARBINARY(128) NOT NULL,
  `event_id` VARBINARY(128) NOT NULL,
  `nonce` VARBINARY(128) NOT NULL,
  `revision` BIGINT UNSIGNED NOT NULL,
  `sequence_no` BIGINT UNSIGNED NOT NULL,
  `body_sha256` BINARY(32) NOT NULL,
  `provider_status` VARCHAR(24) NOT NULL,
  `queue_status` VARCHAR(16) NOT NULL DEFAULT 'REVIEW',
  `received_at` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  UNIQUE KEY `uk_event` (`channel`,`provider_code`,`tenant_id`,`event_id`),
  UNIQUE KEY `uk_nonce` (`channel`,`provider_code`,`tenant_id`,`nonce`),
  KEY `ix_review` (`tenant_id`,`queue_status`,`id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
