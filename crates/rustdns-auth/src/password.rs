use crate::AuthService;
use rustdns_core::{AppError, AppResult};

impl AuthService {
    pub fn hash_password(plain: &str) -> AppResult<String> {
        if !(5..=72).contains(&plain.len()) {
            return Err(AppError::BadRequest("密码长度须为 5 至 72 字节".into()));
        }
        bcrypt::hash(plain, 10).map_err(|e| AppError::Internal(e.to_string()))
    }

    pub fn verify_password(plain: &str, hash: &str) -> bool {
        (5..=72).contains(&plain.len()) && bcrypt::verify(plain, hash).unwrap_or(false)
    }
}

#[test]
fn spring_hashes() {
    let hash = AuthService::hash_password("test-password").unwrap();
    for prefix in ["$2a$", "$2b$", "$2y$"] {
        let encoded = format!("{prefix}{}", &hash[4..]);
        assert!(AuthService::verify_password("test-password", &encoded));
        assert!(!AuthService::verify_password("other", &encoded));
    }
    assert!(AuthService::hash_password("1234").is_err());
    let max72 = "密".repeat(24);
    let max_hash = AuthService::hash_password(&max72).unwrap();
    assert!(AuthService::verify_password(&max72, &max_hash));
    assert!(!AuthService::verify_password(&format!("{max72}a"), &max_hash));
    assert!(AuthService::hash_password(&format!("{max72}a")).is_err());
}
