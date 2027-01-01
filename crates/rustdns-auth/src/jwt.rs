use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rustdns_core::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize)]
pub(crate) struct Claims {
    pub login_user_key: String,
    pub sub: String,
}

impl Claims {
    pub fn hash(&self) -> [u8; 32] {
        Sha256::digest(self.login_user_key.as_bytes()).into()
    }

    pub fn sign(&self, secret: &[u8]) -> AppResult<String> {
        encode(&Header::new(Algorithm::HS512), self, &EncodingKey::from_secret(secret))
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub fn parse(header: &str, secret: &[u8]) -> AppResult<Self> {
        let header = header.trim();
        let token = match header.split_once(' ') {
            Some((scheme, value)) if scheme.eq_ignore_ascii_case("Bearer") => value.trim(),
            _ => header,
        };
        let mut validation = Validation::new(Algorithm::HS512);
        // RuoYi tokens omit exp. The session row participates in every request.
        validation.required_spec_claims.clear();
        validation.validate_exp = false;
        decode::<Self>(token, &DecodingKey::from_secret(secret), &validation)
            .map(|t| t.claims)
            .map_err(|_| AppError::Unauthorized("登录凭证无效".into()))
    }
}
