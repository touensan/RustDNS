CREATE TABLE IF NOT EXISTS `dnsr1_seo_site` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL,
  `domain` VARCHAR(253) NOT NULL,
  `active_domain` VARCHAR(253) NULL,
  `site_name` VARCHAR(128) NOT NULL,
  `template_code` VARCHAR(64) NOT NULL,
  `domain_mode` VARCHAR(16) NOT NULL,
  `settings` MEDIUMTEXT NOT NULL,
  `status` CHAR(1) NOT NULL DEFAULT '0',
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  `publish_status` VARCHAR(24) NOT NULL DEFAULT 'UNPUBLISHED',
  `revision` BIGINT NOT NULL DEFAULT 0,
  `last_publish_time` DATETIME(6) NULL,
  UNIQUE KEY `uk_host` (`active_domain`),
  KEY `ix_owner` (`tenant_id`,`status`,`del_flag`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_seo_site_domain` (
  `site_id` BIGINT NOT NULL,
  `domain_id` BIGINT NOT NULL,
  `featured` INT NOT NULL,
  `sort_order` INT NOT NULL,
  `display_label` VARCHAR(128) NOT NULL,
  `display_reason` VARCHAR(500) NOT NULL,
  `display_mode` VARCHAR(16) NOT NULL,
  PRIMARY KEY (`site_id`,`domain_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_seo_article` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `site_id` BIGINT NOT NULL,
  `title` VARCHAR(255) NOT NULL,
  `settings` MEDIUMTEXT NOT NULL,
  `publish_status` VARCHAR(24) NOT NULL DEFAULT 'DRAFT',
  `published_at` DATETIME(6) NULL,
  `sort_order` INT NOT NULL DEFAULT 0,
  `del_flag` CHAR(1) NOT NULL DEFAULT '0',
  KEY `ix_due` (`publish_status`,`del_flag`,`published_at`,`site_id`),
  KEY `ix_site` (`site_id`,`del_flag`,`publish_status`,`sort_order`,`id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_seo_snapshot` (
  `site_id` BIGINT NOT NULL,
  `path` VARCHAR(128) NOT NULL,
  `content` MEDIUMTEXT NOT NULL,
  PRIMARY KEY (`site_id`,`path`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `dnsr1_portal_visit` (
  `id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `tenant_id` BIGINT NOT NULL,
  `site_code` VARCHAR(253) NOT NULL,
  `visitor_id` VARCHAR(64) NOT NULL,
  `session_id` VARCHAR(64) NOT NULL,
  `event_id` VARCHAR(64) NOT NULL,
  `path` VARCHAR(500) NOT NULL,
  `referrer` VARCHAR(253) NOT NULL,
  `title` VARCHAR(255) NOT NULL,
  `duration` INT NOT NULL,
  `language` VARCHAR(64) NOT NULL,
  `screen` VARCHAR(64) NOT NULL,
  `template_code` VARCHAR(64) NOT NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  UNIQUE KEY `uk_event` (`tenant_id`,`site_code`,`event_id`),
  KEY `ix_timeline` (`tenant_id`,`create_time`,`site_code`),
  KEY `ix_time` (`create_time`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
