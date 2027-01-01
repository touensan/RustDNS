//! External upstream adapters and Pro SPI default implementations.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use rustdns_core::adapters::*;
use rustdns_core::error::{AppError, AppResult};
use rustdns_core::repos::SyncWorkerRepo;
use serde_json::Value;

pub use rustdns_core::spi::{
    CdnSaasProvider, NoopCdnSaasProvider, NoopRiskInspectionProvider, RiskInspectionProvider,
};

/// Live integration configuration source backed by `dnsr1_system_config` with env fallback.
#[derive(Clone)]
pub struct DbIntegrationConfigSource {
    worker_repo: Arc<dyn SyncWorkerRepo>,
    env_dns: AggregateDnsConfig,
    env_bt: BtPanelConfig,
}

impl DbIntegrationConfigSource {
    pub fn new(
        worker_repo: Arc<dyn SyncWorkerRepo>,
        env_dns: AggregateDnsConfig,
        env_bt: BtPanelConfig,
    ) -> Self {
        Self {
            worker_repo,
            env_dns,
            env_bt,
        }
    }
}

mod aggregate;
mod native;
pub mod plugins;
mod panel;
mod mocks;
#[cfg(test)]
mod tests;

pub use aggregate::HttpAggregateDnsClient;
pub use panel::HttpBtPanelClient;
pub use mocks::{MockAggregateDnsClient, MockBtPanelClient};

use std::{collections::HashMap, time::Duration};
use md5::{Digest, Md5};
use url::Url;

struct Settings(HashMap<String, String>);

impl Settings {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(|s| s.trim()).filter(|s| !s.is_empty())
    }

    fn flag(&self, key: &str, fallback: bool) -> bool {
        match self.get(key).map(str::to_ascii_lowercase).as_deref() {
            Some("true" | "1" | "on" | "yes") => true,
            Some("false" | "0" | "off" | "no") => false,
            _ => fallback,
        }
    }

    fn seconds(&self, key: &str, fallback: u64) -> u64 {
        self.get(key).and_then(|v| v.parse().ok()).filter(|n| *n > 0).unwrap_or(fallback)
    }
}

#[async_trait]
impl IntegrationConfigSource for DbIntegrationConfigSource {
    async fn aggregate_dns_config(&self) -> AppResult<AggregateDnsConfig> {
        let s = Settings(self.worker_repo.get_system_config_map(0, &[
            "aggregateDns.enabled", "aggregateDns.baseUrl", "aggregateDns.accessKey", "aggregateDns.secretKey",
            "aggregateDns.connectTimeoutSeconds", "aggregateDns.readTimeoutSeconds",
        ]).await?);
        let env = &self.env_dns;
        Ok(AggregateDnsConfig {
            enabled: s.flag("aggregateDns.enabled", env.enabled),
            base_url: s.get("aggregateDns.baseUrl").unwrap_or(&env.base_url).into(),
            uid: s.get("aggregateDns.accessKey").unwrap_or(&env.uid).into(),
            secret_key: s.get("aggregateDns.secretKey").unwrap_or(&env.secret_key).into(),
            connect_timeout_secs: s.seconds("aggregateDns.connectTimeoutSeconds", env.connect_timeout_secs),
            read_timeout_secs: s.seconds("aggregateDns.readTimeoutSeconds", env.read_timeout_secs),
        })
    }

    async fn zone_config(&self, zone: &str) -> AppResult<AggregateDnsConfig> {
        if let Some(suffix)=zone.strip_prefix("php:"){
            let p=suffix.split(':').next().ok_or_else(unavailable)?;
            plugins::validate("dns",plugins::dns_provider(p)?).await?;
            let key=format!("plugins.dns.{p}");
            let settings=Settings(self.worker_repo.get_system_config_map(0,&[&key]).await?);
            return Ok(AggregateDnsConfig{enabled:true,uid:p.into(),base_url:"php-cli".into(),
                secret_key:settings.get(&key).unwrap_or_default().into(),..Default::default()});
        }
        if !zone.starts_with("rd:") {return self.aggregate_dns_config().await;}
        let (host,id,key) = match zone.split(':').nth(1) {
            Some("cf") => ("api.cloudflare.com","","nativeDns.cfToken"),
            Some("ali") => ("alidns.aliyuncs.com","nativeDns.aliId","nativeDns.aliSecret"),
            Some("tx") => ("dnspod.tencentcloudapi.com","nativeDns.txId","nativeDns.txSecret"),
            _ => return Err(unavailable()),
        };
        let settings = Settings(self.worker_repo.get_system_config_map(0,&[id,key]).await?);
        Ok(AggregateDnsConfig {enabled:true, base_url:format!("https://{host}"),
            uid:if id.is_empty() {"token".into()} else {settings.get(id).unwrap_or_default().into()},
            secret_key:settings.get(key).unwrap_or_default().into(),connect_timeout_secs:5,read_timeout_secs:15})
    }

    async fn bt_panel_config(&self) -> AppResult<BtPanelConfig> {
        let s = Settings(self.worker_repo.get_system_config_map(0, &[
            "btPanel.enabled", "btPanel.baseUrl", "btPanel.accessKey",
            "btPanel.connectTimeoutSeconds", "btPanel.readTimeoutSeconds",
        ]).await?);
        let env = &self.env_bt;
        Ok(BtPanelConfig {
            enabled: s.flag("btPanel.enabled", env.enabled),
            base_url: s.get("btPanel.baseUrl").unwrap_or(&env.base_url).into(),
            api_key: s.get("btPanel.accessKey").unwrap_or(&env.api_key).into(),
            connect_timeout_secs: s.seconds("btPanel.connectTimeoutSeconds", env.connect_timeout_secs),
            read_timeout_secs: s.seconds("btPanel.readTimeoutSeconds", env.read_timeout_secs),
        })
    }

    async fn external_calls_paused(&self) -> AppResult<bool> {
        let s = Settings(self.worker_repo.get_system_config_map(0, &[
            "runtime.externalCallsPaused", "runtime.testServerMode",
        ]).await?);
        Ok(s.flag("runtime.externalCallsPaused", false) || s.flag("runtime.testServerMode", false))
    }
}

fn digest(s: &str) -> String {
    hex::encode(Md5::digest(s.as_bytes()))
}

fn unavailable() -> AppError {
    AppError::ServiceUnavailable("上游服务不可用".into())
}

fn invalid_response() -> AppError {
    AppError::ServiceUnavailable("上游响应无效".into())
}

fn timeout() -> AppError {
    AppError::ServiceUnavailable("上游请求超时 (timeout)".into())
}

fn base_url(raw: &str) -> AppResult<Url> {
    let bad = || AppError::BadRequest("上游地址无效".into());
    let (_, rest) = raw.split_once("://").ok_or_else(bad)?;
    let authority = rest.split('/').next().unwrap_or_default();
    let url = Url::parse(raw).map_err(|_| bad())?;
    if raw.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\')
        || authority.is_empty() || authority.contains('@') || !matches!(url.scheme(), "http" | "https")
        || !url.has_host() || !url.username().is_empty() || url.password().is_some()
        || url.query().is_some() || url.fragment().is_some() {
        return Err(bad());
    }
    Ok(url)
}

fn client(connect: u64, read: u64) -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(if connect == 0 { 5 } else { connect }))
        .timeout(Duration::from_secs(if read == 0 { 30 } else { read }))
        .build().map_err(|_| unavailable())
}

fn text(v: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| match v.get(*k)? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    })
}

fn rows(v: &Value) -> AppResult<&[Value]> {
    for k in ["rows", "list", "data", "records", "domains"] {
        if let Some(items) = v[k].as_array() { return Ok(items) }
    }
    if let Some(items) = v.as_array() { return Ok(items) }
    if v["data"].is_object() { return rows(&v["data"]) }
    Err(invalid_response())
}

fn status(name: &str, enabled: bool, ready: bool, url: &str) -> AdapterConfigStatus {
    AdapterConfigStatus {
        adapter: name.into(), enabled, ready: ready && base_url(url).is_ok(),
        base_url_configured: !url.trim().is_empty(), config_error: None, notes: vec![],
    }
}

fn config_failure(name: &str) -> AdapterConfigStatus {
    AdapterConfigStatus {
        config_error: Some("配置读取失败".into()),
        ..status(name, false, false, "")
    }
}

fn transport(e: reqwest::Error) -> AppError {
    if e.is_timeout() { timeout() } else { unavailable() }
}

pub mod payment;
pub mod identity;
pub mod mail;
pub mod spi;
