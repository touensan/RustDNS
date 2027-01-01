CREATE TABLE IF NOT EXISTS `rustdns_mail_challenge` (
  `scope` BINARY(32) NOT NULL PRIMARY KEY,
  `answer_mac` BINARY(32) NOT NULL,
  `auth_version` BIGINT NOT NULL,
  `expires_at` DATETIME(6) NOT NULL,
  KEY `ix_expire` (`expires_at`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_mail_outbox` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `event_key` VARCHAR(160) NOT NULL,
  `tenant_id` BIGINT NOT NULL,
  `user_id` BIGINT NOT NULL,
  `target` VARCHAR(16) NOT NULL,
  `kind` VARCHAR(24) NOT NULL,
  `subject_ref` VARCHAR(255) NOT NULL,
  `status` VARCHAR(16) NOT NULL DEFAULT 'PENDING',
  `attempts` INT NOT NULL DEFAULT 0,
  `owner` BINARY(16) NULL,
  `due_at` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `sent_at` DATETIME(6) NULL,
  UNIQUE KEY `uk_event` (`event_key`,`target`),
  KEY `ix_due` (`status`,`due_at`,`id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
