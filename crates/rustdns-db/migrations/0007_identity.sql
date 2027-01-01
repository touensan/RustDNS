CREATE TABLE IF NOT EXISTS `dnsr1_realname_config` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL,
  `provider_code` VARCHAR(32) NOT NULL,
  `enabled` TINYINT NOT NULL DEFAULT 0,
  `require_for_dns` TINYINT NOT NULL DEFAULT 0,
  `config_ref` TEXT NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `revision` BIGINT NOT NULL DEFAULT 1,
  UNIQUE KEY uq_identity_config(tenant_id, provider_code)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_realname_record` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `user_id` BIGINT NOT NULL,
  `tenant_id` BIGINT NOT NULL,
  `provider_code` VARCHAR(32) NOT NULL,
  `config_revision` BIGINT NOT NULL,
  `real_name_masked` VARCHAR(128) NOT NULL,
  `idcard_masked` VARCHAR(32) NOT NULL,
  `name_cipher` TEXT NOT NULL,
  `card_cipher` TEXT NOT NULL,
  `evidence_ref` TEXT NULL,
  `evidence_digest` BINARY(32) NULL,
  `status` INT NOT NULL DEFAULT 0,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  `next_query_at` DATETIME(6) NULL,
  `audit_time` DATETIME(6) NULL,
  UNIQUE KEY uq_identity_evidence(provider_code, evidence_digest),
  KEY ix_identity_owner(user_id,tenant_id,id),
  KEY ix_identity_due(status,next_query_at,id)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
