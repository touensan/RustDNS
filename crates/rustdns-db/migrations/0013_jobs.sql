-- Optional operator-defined housekeeping. Existing worker leases retain ownership of expiry.
CREATE TABLE IF NOT EXISTS `rustdns_job` (
  `job_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `job_name` VARCHAR(64) NOT NULL,
  `job_group` VARCHAR(64) NOT NULL,
  `invoke_target` VARCHAR(64) NOT NULL,
  `cron_expression` VARCHAR(128) NOT NULL,
  `status` CHAR(1) NOT NULL DEFAULT '1',
  `last_tick` DATETIME NULL,
  `create_time` DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  UNIQUE KEY `uk_housekeeping_target` (`invoke_target`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `rustdns_job_log` (
  `job_log_id` BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  `job_id` BIGINT NOT NULL,
  `job_name` VARCHAR(64) NOT NULL,
  `job_group` VARCHAR(64) NOT NULL,
  `invoke_target` VARCHAR(64) NOT NULL,
  `job_message` VARCHAR(256) NOT NULL,
  `status` CHAR(1) NOT NULL,
  `exception_info` VARCHAR(128) NOT NULL,
  `start_time` DATETIME(6) NOT NULL,
  `end_time` DATETIME(6) NOT NULL,
  KEY `ix_jobs_start` (`start_time`),
  KEY `ix_jobs_log` (`job_id`,`job_log_id`)
) ENGINE=InnoDB ROW_FORMAT=DYNAMIC DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
