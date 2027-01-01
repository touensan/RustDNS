//! Guard rails for optional extensions. No endpoints, signing keys or proprietary
//! policies are installed by the open-source application.
use hmac::{Hmac, Mac};
use reqwest::header::HeaderMap;
use rustdns_core::spi::ProviderError;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const MAX_BODY: usize = 16 * 1024;
pub const INSPECTION_PATH: &str = "/open-api/v1/extensions/inspection/callback";
pub const CDN_PATH: &str = "/open-api/v1/extensions/cdn/callback";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Channel {
    Inspection,
    Cdn,
}

impl Channel {
    pub fn path(self) -> &'static str {
        match self {
            Self::Inspection => INSPECTION_PATH,
            Self::Cdn => CDN_PATH,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Inspection => "inspection",
            Self::Cdn => "cdn",
        }
    }
}

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_' | b':'))
}

fn rejected() -> ProviderError {
    ProviderError::InvalidSignature("invalid envelope".into())
}

fn header<'a>(headers: &'a HeaderMap, name: &'static str) -> Result<&'a str, ProviderError> {
    let mut values = headers.get_all(name).iter();
    let value = values
        .next()
        .and_then(|v| v.to_str().ok())
        .ok_or_else(rejected)?;
    if values.next().is_some() || !valid_id(value) {
        return Err(rejected());
    }
    Ok(value)
}

/// The external provider can describe progress, never prescribe local actions.
/// The local binding, tenant and record revision must also be checked in SQL.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExtensionEvent {
    pub tenant_id: i64,
    pub event_id: String,
    pub external_id: String,
    pub resource_ref: String,
    pub revision: u64,
    pub sequence: u64,
    pub status: String,
}

pub struct VerifiedEvent {
    channel: Channel,
    provider: &'static str,
    nonce: String,
    digest: [u8; 32],
    event: ExtensionEvent,
}

impl VerifiedEvent {
    pub fn channel(&self) -> Channel {
        self.channel
    }
    pub fn provider(&self) -> &'static str {
        self.provider
    }
    pub fn nonce(&self) -> &str {
        &self.nonce
    }
    pub fn digest(&self) -> &[u8; 32] {
        &self.digest
    }
    pub fn event(&self) -> &ExtensionEvent {
        &self.event
    }
}

/// V1 signs LF-delimited version, provider, key id, canonical tenant, Unix
/// seconds, nonce, method, externally visible path and lower-case SHA-256.
/// The key resolver must be local and tenant-specific. Parse only after MAC.
pub fn verify_event(
    channel: Channel,
    provider: &'static str,
    path: &str,
    headers: &HeaderMap,
    raw: &[u8],
    now: i64,
    resolve: impl FnOnce(i64, &str) -> Option<[u8; 32]>,
) -> Result<VerifiedEvent, ProviderError> {
    if !valid_id(provider)
        || raw.is_empty()
        || raw.len() > MAX_BODY
        || path.strip_prefix("/prod-api").unwrap_or(path) != channel.path()
    {
        return Err(rejected());
    }
    let kid = header(headers, "x-extension-key")?;
    let tenant = header(headers, "x-extension-tenant")?;
    let tenant_id = tenant.parse::<i64>().map_err(|_| rejected())?;
    let time = header(headers, "x-extension-timestamp")?;
    let timestamp = time.parse::<i64>().map_err(|_| rejected())?;
    let nonce = header(headers, "x-extension-nonce")?;
    if tenant_id < 0
        || tenant_id.to_string() != tenant
        || timestamp.to_string() != time
        || now.abs_diff(timestamp) > 300
        || nonce.len() < 16
    {
        return Err(rejected());
    }
    let key = resolve(tenant_id, kid).ok_or_else(rejected)?;
    let digest: [u8; 32] = Sha256::digest(raw).into();
    let signed = format!(
        "v1\n{provider}\n{kid}\n{tenant}\n{time}\n{nonce}\nPOST\n{path}\n{}",
        hex::encode(digest)
    );
    let signature =
        hex::decode(header(headers, "x-extension-signature")?).map_err(|_| rejected())?;
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).map_err(|_| rejected())?;
    mac.update(signed.as_bytes());
    mac.verify_slice(&signature).map_err(|_| rejected())?;
    let event: ExtensionEvent = serde_json::from_slice(raw).map_err(|_| rejected())?;
    if event.tenant_id != tenant_id
        || !valid_id(&event.event_id)
        || !valid_id(&event.external_id)
        || !valid_id(&event.resource_ref)
        || event.revision == 0
        || event.sequence == 0
        || !matches!(
            event.status.as_str(),
            "pending" | "completed" | "unavailable"
        )
    {
        return Err(rejected());
    }
    Ok(VerifiedEvent {
        channel,
        provider,
        event,
        nonce: nonce.to_owned(),
        digest,
    })
}

fn unavailable() -> ProviderError {
    ProviderError::Unavailable("extension temporarily unavailable".into())
}

#[derive(Default)]
struct State {
    generation: u64,
    failures: u32,
    inflight: usize,
    retry: Option<Instant>,
    probing: bool,
}

type Scope = (Channel, &'static str, i64);
type States = Arc<Mutex<HashMap<Scope, State>>>;

/// Per-router and per-tenant. A dropped future releases its slot; late results
/// from the previous generation cannot accidentally close a tripped circuit.
#[derive(Clone)]
pub struct Circuits {
    states: States,
    timeout: Duration,
    backoff: Duration,
}

impl Default for Circuits {
    fn default() -> Self {
        Self::new(Duration::from_secs(8), Duration::from_secs(30))
    }
}

struct Ticket<'a> {
    owner: &'a Circuits,
    scope: Scope,
    generation: u64,
    probe: bool,
    succeeded: bool,
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        let Ok(mut all) = self.owner.states.lock() else {
            return;
        };
        let Some(s) = all.get_mut(&self.scope) else {
            return;
        };
        s.inflight -= 1;
        if s.generation != self.generation {
            return;
        }
        s.probing = false;
        if self.succeeded {
            s.failures = 0;
            s.retry = None;
            if s.inflight == 0 {
                all.remove(&self.scope);
            }
        } else {
            s.failures = s.failures.saturating_add(1);
            if self.probe || s.failures >= 3 {
                s.generation = s.generation.wrapping_add(1);
                let multiplier = 1 << s.failures.saturating_sub(3).min(4);
                s.retry = Some(Instant::now() + self.owner.backoff * multiplier);
            }
        }
    }
}

impl Circuits {
    pub fn new(timeout: Duration, backoff: Duration) -> Self {
        Self {
            states: Default::default(),
            timeout: timeout.min(Duration::from_secs(60)),
            backoff: backoff.min(Duration::from_secs(300)),
        }
    }

    fn ticket(&self, scope: Scope) -> Result<Ticket<'_>, ProviderError> {
        let mut all = self.states.lock().map_err(|_| unavailable())?;
        let s = all.entry(scope).or_default();
        if s.inflight >= 4 || s.probing || s.retry.is_some_and(|t| t > Instant::now()) {
            return Err(unavailable());
        }
        let probe = s.retry.is_some();
        s.probing = probe;
        s.inflight += 1;
        Ok(Ticket {
            owner: self,
            scope,
            generation: s.generation,
            probe,
            succeeded: false,
        })
    }

    /// Never retries writes automatically. A successful read-only probe is
    /// required after cooldown before admitting the next caller's operation.
    pub async fn call<T>(
        &self,
        channel: Channel,
        provider: &'static str,
        tenant: i64,
        probe: impl Future<Output = Result<(), ProviderError>>,
        operation: impl Future<Output = Result<T, ProviderError>>,
    ) -> Result<T, ProviderError> {
        if tenant < 0 || !valid_id(provider) {
            return Err(ProviderError::Disabled);
        }
        let scope = (channel, provider, tenant);
        let mut ticket = self.ticket(scope)?;
        if ticket.probe {
            tokio::time::timeout(self.timeout, probe)
                .await
                .map_err(|_| unavailable())??;
            ticket.succeeded = true;
            drop(ticket);
            ticket = self.ticket(scope)?;
            if ticket.probe {
                return Err(unavailable());
            }
        }
        let result = tokio::time::timeout(self.timeout, operation)
            .await
            .map_err(|_| unavailable())?;
        ticket.succeeded = result.is_ok();
        result
    }
}
