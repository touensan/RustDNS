//! Authentication mail always uses the operator-controlled transport.
use rustdns_core::{AppError, AppResult};
use std::collections::BTreeMap;
use std::net::IpAddr;

#[derive(Default)]
pub struct Settings(pub BTreeMap<String, String>);

impl Settings {
    pub fn get(&self, key: &str) -> &str {
        self.0.get(key).map(|s| s.trim()).unwrap_or_default()
    }
    pub fn enabled(&self, key: &str) -> bool {
        matches!(self.get(key), "1" | "true" | "on")
    }
    pub fn send(&self) -> bool {
        self.enabled("mail.enabled")
    }
    pub fn register(&self) -> bool {
        self.send() && self.enabled("mail.registerEmailCodeEnabled")
    }
    pub fn verify(&self) -> bool {
        self.send() && self.enabled("mail.emailCodeEnabled")
    }
    pub fn suffixes(&self) -> Vec<String> {
        self.get("mail.allowedEmailSuffixes")
            .split([' ', ',', ';', '\n', '，', '；', '\t'])
            .map(|s| s.trim().trim_start_matches('@').to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    }
    pub fn tip(&self) -> String {
        let suffixes = self.suffixes();
        if suffixes.is_empty() {
            String::new()
        } else {
            format!("仅支持以下邮箱后缀：{}", suffixes.join("、"))
        }
    }
    pub fn normalize(&self, email: &str, restrict: bool) -> AppResult<String> {
        let address = email.trim().to_ascii_lowercase();
        let err = || AppError::BadRequest("邮箱格式无效".into());
        let (local, domain) = address.split_once('@').ok_or_else(err)?;
        if local.is_empty()
            || local.len() > 64
            || address.len() > 254
            || local.starts_with('.')
            || local.ends_with('.')
            || local.contains("..")
            || !local
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-+".contains(&c))
            || !domain.contains('.')
            || !domain.split('.').all(|v| {
                !v.is_empty()
                    && v.len() <= 63
                    && !v.starts_with('-')
                    && !v.ends_with('-')
                    && v.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            })
        {
            return Err(err());
        }
        if restrict {
            if local.contains('+') {
                return Err(AppError::BadRequest("不支持邮箱别名".into()));
            }
            let allowed = self.suffixes();
            if !allowed.is_empty() && !allowed.iter().any(|v| v == domain) {
                return Err(AppError::BadRequest(self.tip()));
            }
        }
        Ok(address)
    }
}

pub fn smtp_destination(ip: IpAddr) -> bool {
    !crate::validator::restricted_ip(ip)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suffix_and_alias_policy() {
        let mut cfg = Settings::default();
        cfg.0.insert(
            "mail.allowedEmailSuffixes".into(),
            "@test.com,example.org".into(),
        );
        assert_eq!(
            cfg.normalize(" Alice@TEST.com ", true).unwrap(),
            "alice@test.com"
        );
        for bad in [
            "abc@eviltest.com",
            "a+tag@test.com",
            "a\r\nb@test.com",
            "@test.com",
        ] {
            assert!(cfg.normalize(bad, true).is_err());
        }
    }
}
