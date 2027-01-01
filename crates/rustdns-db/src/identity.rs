//! Identity data never leaves this repository as plaintext except provider credentials
//! and the owner's verification token. Keep the keyring outside the site and database.
use crate::{MySqlRepo, billing::actor, db};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as B64},
};
use ring::{
    aead::{self, Aad, LessSafeKey, Nonce, UnboundKey},
    rand::{SecureRandom, SystemRandom},
};
use rustdns_core::{AppError, AppResult, AuthContext, PageQuery, TenantScope};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{Row, mysql::MySqlRow};
use std::collections::BTreeMap;

fn unavailable() -> AppError {
    AppError::ServiceUnavailable("实名数据保护密钥不可用".into())
}
fn stale() -> AppError {
    AppError::Conflict("实名申请或配置已变更，请刷新".into())
}

struct Keys {
    active: String,
    values: BTreeMap<String, LessSafeKey>,
}

static KEYRING: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Without an external keyring, keep a generated one beside the signing key.
pub fn init_keyring(secrets: &std::path::Path) -> std::io::Result<()> {
    if std::env::var_os("RUSTDNS_REALNAME_KEYRING").is_some() {
        return Ok(());
    }
    let path = secrets.join("realname.key");
    // Two versions overlap during a smooth update, only one may create the key.
    let guard = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))?;
    guard.lock()?;
    if !path.exists() {
        use std::io::Write;
        let mut raw = [0u8; 36];
        SystemRandom::new()
            .fill(&mut raw)
            .map_err(|_| std::io::Error::other("no random source"))?;
        let id: String = raw[32..].iter().map(|b| format!("{b:02x}")).collect();
        let temporary = path.with_extension("tmp");
        let _ = std::fs::remove_file(&temporary);
        let mut options = std::fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&temporary)?;
        file.write_all(format!("active={id}\nkey.{id}={}\n", STANDARD.encode(&raw[..32])).as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&temporary, &path)?;
    }
    let _ = KEYRING.set(path);
    Ok(())
}

impl Keys {
    fn load() -> AppResult<Self> {
        let path = std::env::var_os("RUSTDNS_REALNAME_KEYRING")
            .map(std::path::PathBuf::from)
            .or_else(|| KEYRING.get().cloned())
            .ok_or_else(unavailable)?;
        let mut f = std::fs::File::open(path).map_err(|_| unavailable())?;
        let meta = f.metadata().map_err(|_| unavailable())?;
        if !meta.is_file() || meta.len() > 65536 {
            return Err(unavailable());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o077 != 0 {
                return Err(unavailable());
            }
        }
        let mut input = String::new();
        std::io::Read::read_to_string(&mut f, &mut input).map_err(|_| unavailable())?;
        Self::parse(&input)
    }

    fn parse(input: &str) -> AppResult<Self> {
        let mut active = String::new();
        let mut values = BTreeMap::new();
        for line in input
            .lines()
            .map(str::trim)
            .filter(|s| !s.starts_with('#') && !s.is_empty())
        {
            let (k, v) = line.split_once('=').ok_or_else(unavailable)?;
            let v = v.trim();
            if k.trim() == "active" {
                active = v.into();
            }
            if let Some(id) = k.trim().strip_prefix("key.") {
                if id.is_empty()
                    || id.len() > 32
                    || !id
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
                {
                    return Err(unavailable());
                }
                let key = STANDARD.decode(v).map_err(|_| unavailable())?;
                let key = UnboundKey::new(&aead::AES_256_GCM, &key).map_err(|_| unavailable())?;
                if values
                    .insert(id.to_owned(), LessSafeKey::new(key))
                    .is_some()
                {
                    return Err(unavailable());
                }
            }
        }
        if !values.contains_key(&active) {
            return Err(unavailable());
        }
        Ok(Self { active, values })
    }

    fn seal(&self, user: i64, field: &str, text: &str) -> AppResult<String> {
        let mut nonce = [0; 12];
        SystemRandom::new()
            .fill(&mut nonce)
            .map_err(|_| unavailable())?;
        let id = &self.active;
        let aad = format!("DNSR1/realname/v1/{id}/{user}/{field}");
        let mut payload = text.as_bytes().to_vec();
        self.values[id]
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(aad.as_bytes()),
                &mut payload,
            )
            .map_err(|_| unavailable())?;
        Ok(format!(
            "dnsr1:v1:{id}:{}:{}",
            B64.encode(nonce),
            B64.encode(payload)
        ))
    }

    fn open(&self, user: i64, field: &str, text: &str) -> AppResult<String> {
        let mut parts = text
            .strip_prefix("dnsr1:v1:")
            .ok_or_else(unavailable)?
            .split(':');
        let id = parts.next().ok_or_else(unavailable)?;
        let nonce = B64
            .decode(parts.next().ok_or_else(unavailable)?)
            .map_err(|_| unavailable())?;
        let mut payload = B64
            .decode(parts.next().ok_or_else(unavailable)?)
            .map_err(|_| unavailable())?;
        if parts.next().is_some() {
            return Err(unavailable());
        }
        let aad = format!("DNSR1/realname/v1/{id}/{user}/{field}");
        let plain = self
            .values
            .get(id)
            .ok_or_else(unavailable)?
            .open_in_place(
                Nonce::try_assume_unique_for_key(&nonce).map_err(|_| unavailable())?,
                Aad::from(aad.as_bytes()),
                &mut payload,
            )
            .map_err(|_| unavailable())?;
        String::from_utf8(plain.to_vec()).map_err(|_| unavailable())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityConfig {
    pub id: Option<i64>,
    pub tenant_id: i64,
    pub provider_code: String,
    pub enabled: i8,
    #[serde(default)]
    pub require_for_dns: i8,
    pub status: Option<String>,
    pub config_ref: Option<String>,
}

pub struct Channel {
    pub provider: String,
    pub credentials: String,
    pub revision: i64,
}

#[derive(Clone, Copy)]
pub enum IdentitySource<'a> {
    Owner(&'a AuthContext),
    Worker,
}

pub struct Attempt {
    pub id: i64,
    pub revision: i64,
    pub tenant: i64,
    pub user: i64,
    pub provider: String,
    pub evidence: Option<String>,
    pub status: i32,
    pub auto: bool,
    pub name: String,
    pub card: String,
}

fn public_config(r: MySqlRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id":r.try_get::<i64,_>("id")?,"tenantId":r.try_get::<i64,_>("tenant_id")?,
        "providerCode":r.try_get::<String,_>("provider_code")?, "enabled":r.try_get::<i8,_>("enabled")?,
        "requireForDns":r.try_get::<i8,_>("require_for_dns")?, "status":r.try_get::<String,_>("status")?,
        "configRef":r.try_get::<i64,_>("configured")?.ne(&0).then_some("********")}),
    )
}

impl MySqlRepo {
    pub async fn identity_context(&self, tenant: i64) -> AppResult<Vec<Value>> {
        sqlx::query("SELECT id,tenant_id,provider_code,enabled,require_for_dns,status,CAST(0 AS SIGNED) AS configured FROM dnsr1_realname_config WHERE tenant_id=? AND enabled=1 AND status='0' ORDER BY id")
            .bind(tenant).try_map(public_config).fetch_all(&self.pool).await.map_err(db)
    }

    pub async fn identity_configs(
        &self,
        tenant: Option<i64>,
        provider: Option<&str>,
        page: &PageQuery,
    ) -> AppResult<(Vec<Value>, u64)> {
        let n:i64=sqlx::query_scalar("SELECT COUNT(*) FROM dnsr1_realname_config WHERE (? IS NULL OR tenant_id=?) AND (? IS NULL OR provider_code=?)")
            .bind(tenant).bind(tenant).bind(provider).bind(provider).fetch_one(&self.pool).await.map_err(db)?;
        let rows=sqlx::query("SELECT id,tenant_id,provider_code,enabled,require_for_dns,status,CAST(config_ref IS NOT NULL AS SIGNED) AS configured FROM dnsr1_realname_config WHERE (? IS NULL OR tenant_id=?) AND (? IS NULL OR provider_code=?) ORDER BY id DESC LIMIT ? OFFSET ?")
            .bind(tenant).bind(tenant).bind(provider).bind(provider).bind(page.clamped_page_size())
            .bind(page.clamped_page_num().saturating_sub(1).saturating_mul(page.clamped_page_size()))
            .try_map(public_config).fetch_all(&self.pool).await.map_err(db)?;
        Ok((rows, n as u64))
    }

    pub async fn identity_save(&self, auth: &AuthContext, c: IdentityConfig) -> AppResult<()> {
        if auth.admin_scope() != TenantScope::PlatformAdmin
            || !auth.has_permission("dnsr1:realname:config:edit")
            || auth.impersonator_user_id.is_some()
        {
            return Err(AppError::Forbidden("无权配置实名渠道".into()));
        }
        let status = c.status.as_deref().unwrap_or("0");
        if !matches!(status, "0" | "1")
            || c.tenant_id < 0
            || !matches!(c.enabled, 0 | 1)
            || !matches!(c.require_for_dns, 0 | 1)
        {
            return Err(AppError::BadRequest("实名配置无效".into()));
        }
        let key = c
            .config_ref
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.chars().all(|c| c == '*'));
        if key.is_some_and(|s| s.len() > 8192) {
            return Err(AppError::BadRequest("实名配置过长".into()));
        }
        let secret = key
            .map(|s| Keys::load()?.seal(c.tenant_id, &format!("config/{}", c.provider_code), s))
            .transpose()?;
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, auth).await?;
        // Keep account-before-configuration lock ordering. Recheck expiry after any lock wait.
        let existing:Option<(i64,Option<String>)>=sqlx::query_as("SELECT id,config_ref FROM dnsr1_realname_config WHERE tenant_id=? AND provider_code=? FOR UPDATE")
            .bind(c.tenant_id).bind(&c.provider_code).fetch_optional(&mut *tx).await.map_err(db)?;
        actor(&mut tx, auth).await?;
        if c.id.is_some() && c.id != existing.as_ref().map(|r| r.0) {
            return Err(stale());
        }
        let secret = secret.or_else(|| existing.and_then(|r| r.1));
        if c.enabled == 1 && c.provider_code != "MANUAL" && secret.is_none() {
            return Err(AppError::BadRequest("未配置实名渠道密钥".into()));
        }
        sqlx::query("INSERT INTO dnsr1_realname_config(tenant_id,provider_code,enabled,require_for_dns,status,config_ref) VALUES (?,?,?,?,?,?) ON DUPLICATE KEY UPDATE enabled=VALUES(enabled),require_for_dns=VALUES(require_for_dns),status=VALUES(status),config_ref=VALUES(config_ref),revision=revision+1")
            .bind(c.tenant_id).bind(c.provider_code).bind(c.enabled).bind(c.require_for_dns).bind(status).bind(secret)
            .execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)
    }

    pub async fn identity_channel(
        &self,
        tenant: i64,
        provider: Option<&str>,
    ) -> AppResult<Channel> {
        let (provider,secret,revision):(String,Option<String>,i64)=sqlx::query_as("SELECT provider_code, config_ref, revision FROM dnsr1_realname_config WHERE tenant_id=? AND enabled=1 AND status='0' AND (? IS NULL OR provider_code=?) ORDER BY id LIMIT 1")
            .bind(tenant).bind(provider).bind(provider).fetch_optional(&self.pool).await.map_err(db)?
            .ok_or_else(||AppError::BadRequest("未开启所选实名认证渠道".into()))?;
        let keys = Keys::load()?;
        let credentials = secret
            .map(|s| keys.open(tenant, &format!("config/{provider}"), &s))
            .transpose()?
            .unwrap_or_default();
        Ok(Channel {
            provider,
            credentials,
            revision,
        })
    }

    pub async fn identity_latest(&self, user: i64, tenant: i64) -> AppResult<Option<Attempt>> {
        let row:Option<(i64,i64,String,Option<String>,i32,i64,String,String)>=sqlx::query_as(
            "SELECT r.id,r.config_revision,r.provider_code,r.evidence_ref,r.status,CAST(IF(r.next_query_at IS NOT NULL AND r.create_time>NOW(6)-INTERVAL 30 MINUTE,1,0) AS SIGNED),r.real_name_masked,r.idcard_masked
             FROM dnsr1_realname_record r JOIN sys_user u ON u.user_id=r.user_id AND u.status='0' AND u.del_flag='0' JOIN dnsr1_user_profile p ON p.user_id=r.user_id AND p.tenant_id=r.tenant_id
             WHERE r.user_id=? AND r.tenant_id=? AND p.status='0' ORDER BY r.id DESC LIMIT 1")
            .bind(user).bind(tenant).fetch_optional(&self.pool).await.map_err(db)?;
        let Some((id, revision, provider, token, status, auto, name, card)) = row else {
            return Ok(None);
        };
        // A lost key must not stop the visitor from applying again.
        let evidence = token.and_then(|s| {
            Keys::load()
                .and_then(|keys| keys.open(user, &format!("evidence/{tenant}/{provider}"), &s))
                .ok()
        });
        Ok(Some(Attempt {
            id,
            revision,
            user,
            tenant,
            provider,
            evidence,
            status,
            auto: auto == 1,
            name,
            card,
        }))
    }

    async fn lock_identity(
        tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
        user: i64,
        tenant: i64,
        channel: &Channel,
        expected: Option<i64>,
    ) -> AppResult<()> {
        let account:Option<i64>=sqlx::query_scalar("SELECT user_id FROM sys_user WHERE user_id=? AND status='0' AND del_flag='0' FOR UPDATE")
            .bind(user).fetch_optional(&mut **tx).await.map_err(db)?;
        if account.is_none() {
            return Err(stale());
        }
        let status:Option<i32>=sqlx::query_scalar("SELECT realname_status FROM dnsr1_user_profile WHERE user_id=? AND tenant_id=? AND status='0' FOR UPDATE")
            .bind(user).bind(tenant).fetch_optional(&mut **tx).await.map_err(db)?;
        if !matches!(status, Some(0 | 2)) {
            return Err(stale());
        }
        let latest:Option<i64>=sqlx::query_scalar("SELECT id FROM dnsr1_realname_record WHERE user_id=? AND tenant_id=? ORDER BY id DESC LIMIT 1 FOR UPDATE")
            .bind(user).bind(tenant).fetch_optional(&mut **tx).await.map_err(db)?;
        let revision:Option<i64>=sqlx::query_scalar("SELECT revision FROM dnsr1_realname_config WHERE tenant_id=? AND provider_code=? AND enabled=1 AND status='0' FOR UPDATE")
            .bind(tenant).bind(&channel.provider).fetch_optional(&mut **tx).await.map_err(db)?;
        if latest != expected || revision != Some(channel.revision) {
            return Err(stale());
        }
        Ok(())
    }

    pub async fn identity_begin(
        &self,
        auth: &AuthContext,
        channel: &Channel,
        expected: Option<i64>,
        name: &str,
        card: &str,
        token: Option<&str>,
    ) -> AppResult<Attempt> {
        let (user, tenant) = (auth.user_id, auth.tenant_id);
        let keys = Keys::load()?;
        if !(15..=18).contains(&card.len())
            || !card.is_ascii()
            || token.is_some() == (channel.provider == "MANUAL")
        {
            return Err(AppError::BadRequest("实名申请无效".into()));
        }
        let name_cipher = keys.seal(user, "name", name)?;
        let card_cipher = keys.seal(user, "card", card)?;
        let provider = &channel.provider;
        let evidence = token
            .map(|s| keys.seal(user, &format!("evidence/{tenant}/{provider}"), s))
            .transpose()?;
        let digest = token.map(|s| Sha256::digest(s.as_bytes()).to_vec());
        let name = if name.chars().count() <= 1 {
            "*".to_owned()
        } else {
            format!("{}**", name.chars().next().unwrap_or('*'))
        };
        let card = format!("{}***********{}", &card[..3], &card[card.len() - 4..]);
        let mut tx = self.pool.begin().await.map_err(db)?;
        Self::lock_identity(&mut tx, user, tenant, channel, expected).await?;
        // Obtain the owner row exclusively before actor's shared session checks.
        actor(&mut tx, auth).await?;
        sqlx::query("UPDATE dnsr1_realname_record SET next_query_at=NULL WHERE user_id=? AND tenant_id=? AND status=0")
            .bind(user).bind(tenant).execute(&mut *tx).await.map_err(db)?;
        let inserted=sqlx::query("INSERT INTO dnsr1_realname_record(user_id,tenant_id,provider_code,config_revision,real_name_masked,idcard_masked,name_cipher,card_cipher,evidence_ref,evidence_digest,next_query_at) VALUES(?,?,?,?,?,?,?,?,?,?,IF(?,NOW(6)+INTERVAL 8 SECOND,NULL))")
            .bind(user).bind(tenant).bind(provider).bind(channel.revision).bind(&name).bind(&card).bind(name_cipher).bind(card_cipher).bind(evidence).bind(digest).bind(token.is_some())
            .execute(&mut *tx).await.map_err(db)?;
        sqlx::query("UPDATE dnsr1_user_profile SET realname_status=0,real_name_masked=?,idcard_masked=? WHERE user_id=? AND tenant_id=?")
            .bind(&name).bind(&card).bind(user).bind(tenant).execute(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(Attempt {
            id: inserted.last_insert_id() as i64,
            revision: channel.revision,
            user,
            tenant,
            provider: provider.clone(),
            evidence: token.map(String::from),
            status: 0,
            auto: token.is_some(),
            name,
            card,
        })
    }

    pub async fn identity_due(&self) -> AppResult<Vec<(i64, i64, i64)>> {
        sqlx::query_as("SELECT r.id,r.user_id,r.tenant_id FROM dnsr1_realname_record r
            JOIN sys_user u ON u.user_id=r.user_id AND u.status='0' AND u.del_flag='0' JOIN dnsr1_user_profile p ON p.user_id=r.user_id AND p.tenant_id=r.tenant_id AND p.status='0' AND p.realname_status=0
            JOIN dnsr1_realname_config c ON c.tenant_id=r.tenant_id AND c.provider_code=r.provider_code AND c.revision=r.config_revision AND c.enabled=1 AND c.status='0'
            WHERE r.status=0 AND r.next_query_at<=NOW(6) AND r.create_time>NOW(6)-INTERVAL 30 MINUTE
            AND r.evidence_ref IS NOT NULL ORDER BY r.next_query_at,r.id LIMIT 10")
            .fetch_all(&self.pool).await.map_err(db)
    }

    pub async fn identity_claim(&self, id: i64) -> AppResult<bool> {
        let result=sqlx::query("UPDATE dnsr1_realname_record SET next_query_at=IF(create_time>NOW(6)-INTERVAL 3 MINUTE,NOW(6)+INTERVAL 10 SECOND,NOW(6)+INTERVAL 60 SECOND) WHERE id=? AND status=0 AND next_query_at<=NOW(6) AND create_time>NOW(6)-INTERVAL 30 MINUTE")
            .bind(id).execute(&self.pool).await.map_err(db)?;
        Ok(result.rows_affected() == 1)
    }

    pub async fn identity_finish(
        &self,
        source: IdentitySource<'_>,
        a: &Attempt,
        channel: &Channel,
        status: i32,
    ) -> AppResult<()> {
        if !matches!(status, 0..=2)
            || a.provider == "MANUAL"
            || a.evidence.is_none()
            || a.provider != channel.provider
            || a.revision != channel.revision
        {
            return Err(stale());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        Self::lock_identity(&mut tx, a.user, a.tenant, channel, Some(a.id)).await?;
        match source {
            IdentitySource::Owner(auth) => {
                if (auth.user_id, auth.tenant_id) != (a.user, a.tenant) {
                    return Err(stale());
                }
                actor(&mut tx, auth).await?;
            }
            IdentitySource::Worker if !a.auto => return Err(stale()),
            IdentitySource::Worker => {}
        }
        // Even a pending response can disclose a verification token. Before
        // returning it, recheck both session and current application after I/O.
        if status == 0 {
            let pending = sqlx::query("SELECT id FROM dnsr1_realname_record WHERE id=? AND status=0 AND user_id=? AND tenant_id=? FOR UPDATE")
                .bind(a.id).bind(a.user).bind(a.tenant).fetch_optional(&mut *tx).await.map_err(db)?;
            pending.ok_or_else(stale)?;
            return tx.commit().await.map_err(db);
        }
        let result=sqlx::query("UPDATE dnsr1_realname_record SET status=?,audit_time=NOW(6),next_query_at=NULL WHERE id=? AND user_id=? AND tenant_id=? AND provider_code=? AND config_revision=? AND status=0")
            .bind(status).bind(a.id).bind(a.user).bind(a.tenant).bind(&a.provider).bind(channel.revision).execute(&mut *tx).await.map_err(db)?;
        if result.rows_affected() != 1 {
            return Err(stale());
        }
        let result=sqlx::query("UPDATE dnsr1_user_profile SET realname_status=? WHERE user_id=? AND tenant_id=? AND realname_status=0 AND status='0' AND real_name_masked=? AND idcard_masked=?")
            .bind(status).bind(a.user).bind(a.tenant).bind(&a.name).bind(&a.card).execute(&mut *tx).await.map_err(db)?;
        if result.rows_affected() != 1 {
            return Err(stale());
        }
        tx.commit().await.map_err(db)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_keyring_is_private_and_stable() {
        let dir = std::env::temp_dir().join(format!("rustdns-keyring-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        init_keyring(&dir).unwrap();
        let text = std::fs::read_to_string(dir.join("realname.key")).unwrap();
        init_keyring(&dir).unwrap();
        assert_eq!(text, std::fs::read_to_string(dir.join("realname.key")).unwrap());
        assert!(Keys::parse(&text).is_ok());
        let sealed = Keys::load().unwrap().seal(1, "name", "示例").unwrap();
        assert_eq!(Keys::load().unwrap().open(1, "name", &sealed).unwrap(), "示例");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn protected_identity_fields_are_not_interchangeable() {
        let keys = Keys::parse(&format!("active=t\nkey.t={}", STANDARD.encode([7; 32]))).unwrap();
        let sealed = keys.seal(5, "name", "示例").unwrap();
        assert_ne!(sealed, keys.seal(5, "name", "示例").unwrap());
        assert_eq!(keys.open(5, "name", &sealed).unwrap(), "示例");
        assert!(keys.open(6, "name", &sealed).is_err());
        assert!(keys.open(5, "card", &sealed).is_err());
        assert!(keys.open(5, "name", "plaintext").is_err());
    }
}
