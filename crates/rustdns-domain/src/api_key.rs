use crate::{bad, missing, required};
use chrono::{DateTime, Utc};
use rand::{RngCore, rngs::OsRng};
use rustdns_core::{AppError, AppResult, AuthContext, dns_models::*, repos::ApiKeyRepo};
use sha2::{Digest, Sha256};
use std::sync::Arc;

pub struct ApiKeyService(Arc<dyn ApiKeyRepo>);

fn ids(mut input: Option<Vec<i64>>) -> AppResult<Option<Vec<i64>>> {
    if let Some(list) = &mut input {
        if list.iter().any(|id| *id <= 0) { return Err(bad()); }
        list.sort_unstable();
        list.dedup();
    }
    // Some([]) means no access. Never promote it to unrestricted access.
    Ok(input)
}

fn validate(name: &str, scopes: Vec<String>, expires: Option<DateTime<Utc>>) -> AppResult<(String, Vec<String>)> {
    let name = required(name, 64)?;
    if scopes.is_empty() || scopes.iter().any(|s| !ALL_API_KEY_SCOPES.contains(&s.as_str()))
        || expires.is_some_and(|t| t <= Utc::now()) { return Err(bad()); }
    let mut unique = Vec::new();
    for scope in scopes {
        if !unique.contains(&scope) { unique.push(scope); }
    }
    Ok((name, unique))
}

impl ApiKeyService {
    pub fn new(repo: Arc<dyn ApiKeyRepo>) -> Self { Self(repo) }

    pub async fn list_keys(&self, a: &AuthContext) -> AppResult<Vec<ApiKeyView>> {
        let now = Utc::now();
        Ok(self.0.list_user_api_keys(a).await?.into_iter()
            .filter(|k| k.user_id == a.user_id && k.tenant_id == a.tenant_id)
            .map(|k| k.to_view(now)).collect())
    }

    pub async fn create_key(&self, a: &AuthContext, name: &str, scopes: Vec<String>,
        domain_ids: Option<Vec<i64>>, record_ids: Option<Vec<i64>>, expires_at: Option<DateTime<Utc>>
    ) -> AppResult<ApiKeyCreatedView> {
        let (name, scopes) = validate(name, scopes, expires_at)?;
        if self.list_keys(a).await?.iter().filter(|k| k.active).count() >= 20 {
            return Err(AppError::Conflict("有效密钥数量已达上限".into()));
        }
        let mut raw = [0u8; 32];
        OsRng.try_fill_bytes(&mut raw).map_err(|_| AppError::Internal("密钥生成失败".into()))?;
        let token = format!("dnsr1_{}", hex::encode(raw));
        let key = self.0.create_api_key(CreateApiKeyCmd {
            user_id: a.user_id, tenant_id: a.tenant_id, key_prefix: token[..12].to_owned(),
            key_hash: Sha256::digest(token.as_bytes()).into(), name, scopes,
            domain_ids: ids(domain_ids)?, record_ids: ids(record_ids)?, expires_at,
        }).await?;
        if key.user_id != a.user_id || key.tenant_id != a.tenant_id { return Err(missing()); }
        Ok(ApiKeyCreatedView { key: key.to_view(Utc::now()), token })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update_key(&self, a: &AuthContext, id: i64, name: &str, scopes: Vec<String>,
        domain_ids: Option<Vec<i64>>, record_ids: Option<Vec<i64>>, expires_at: Option<DateTime<Utc>>
    ) -> AppResult<ApiKeyView> {
        let (name, scopes) = validate(name, scopes, expires_at)?;
        if !self.list_keys(a).await?.iter().any(|k| k.id == id && k.active) { return Err(missing()); }
        let key = self.0.update_api_key(UpdateApiKeyCmd {
            id, user_id: a.user_id, tenant_id: a.tenant_id, name, scopes,
            domain_ids: ids(domain_ids)?, record_ids: ids(record_ids)?, expires_at,
        }).await?;
        if key.id != id || key.user_id != a.user_id || key.tenant_id != a.tenant_id { return Err(missing()); }
        Ok(key.to_view(Utc::now()))
    }

    pub async fn revoke_key(&self, a: &AuthContext, id: i64) -> AppResult<bool> {
        if !self.list_keys(a).await?.iter().any(|k| k.id == id) { return Err(missing()); }
        self.0.revoke_api_key(a, id).await
    }

    pub async fn revoke_all(&self, a: &AuthContext) -> AppResult<u64> {
        self.0.revoke_all_user_api_keys(a).await
    }

    pub async fn legacy_status(&self, a: &AuthContext) -> AppResult<Option<ApiKeyView>> {
        Ok(self.list_keys(a).await?.into_iter().find(|k| k.active && k.name == "default"))
    }

    pub async fn legacy_generate(&self, a: &AuthContext, reset: bool) -> AppResult<ApiKeyCreatedView> {
        if self.legacy_status(a).await?.is_some() {
            if !reset { return Err(AppError::Conflict("密钥已存在".into())); }
            self.legacy_disable(a).await?;
        }
        self.create_key(a, "default", ALL_API_KEY_SCOPES.iter().map(|s| s.to_string()).collect(),
            None, None, None).await
    }

    pub async fn legacy_disable(&self, a: &AuthContext) -> AppResult<u64> {
        let mut count = 0;
        for key in self.list_keys(a).await?.into_iter().filter(|k| k.active && k.name == "default") {
            if self.0.revoke_api_key(a, key.id).await? { count += 1; }
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_scopes_and_preserve_explicit_empty_scope() {
        assert!(validate("x", vec![], None).is_err());
        assert!(validate("x", vec!["*".into()], None).is_err());
        assert!(validate(" ", vec!["create".into()], None).is_err());
        assert!(validate("x", vec!["create".into()], Some(Utc::now())).is_err());
        assert_eq!(ids(Some(vec![])).unwrap(), Some(vec![]));
        assert_eq!(ids(Some(vec![2,1,1])).unwrap(), Some(vec![1,2]));
    }
}
