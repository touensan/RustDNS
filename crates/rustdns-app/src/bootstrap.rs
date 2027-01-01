use anyhow::{Result, anyhow, ensure};
use rustdns_auth::AuthService;
use rustdns_core::{FirstBootAdmin, models::FirstBootResult, repos::BootstrapRepo};
use tracing::info;

pub async fn run_startup_bootstrap(
    repo: &dyn BootstrapRepo,
    admin: Option<FirstBootAdmin>,
) -> Result<()> {
    let version = repo
        .run_migrations()
        .await
        .map_err(|_| anyhow!("database migration failed"))?;
    info!(version, "database migrations complete");
    let Some(admin) = admin else {
        let ready = repo
            .check_ready()
            .await
            .map_err(|_| anyhow!("database readiness check failed"))?;
        ensure!(
            ready.installed,
            "RustDNS is not installed. Supply firstBoot administrator credentials in RustSite"
        );
        ensure!(ready.db_ok, "database is unavailable");
        return Ok(());
    };

    ensure!(
        (2..=30).contains(&admin.username.len())
            && admin
                .username
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')),
        "invalid administrator username"
    );
    ensure!(valid_email(&admin.email), "invalid administrator email");
    ensure!(
        (8..=72).contains(&admin.password.len()),
        "administrator password requires 8–72 bytes"
    );
    let hash = AuthService::hash_password(&admin.password)
        .map_err(|_| anyhow!("password hashing failed"))?;
    // The repository serializes concurrent installations and owns the permanent lock.
    match repo
        .run_first_boot(&admin.username, &admin.email, &hash)
        .await
        .map_err(|_| anyhow!("administrator initialization failed"))?
    {
        FirstBootResult::Initialized { .. } => info!("administrator initialized"),
        FirstBootResult::AlreadyInstalled => info!("existing installation preserved"),
    }
    Ok(())
}

fn valid_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    value.len() <= 254
        && local.len() <= 64
        && local.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~".contains(&b))
        })
        && domain.contains('.')
        && domain.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdns_core::{AppResult, models::ReadyStatus};
    use std::{pin::Pin, sync::OnceLock};

    // Match BootstrapRepo's erased futures without changing the workspace lockfile.
    type Response<'a, T> = Pin<Box<dyn Future<Output = AppResult<T>> + Send + 'a>>;

    #[derive(Default)]
    struct Memory(OnceLock<String>);

    impl BootstrapRepo for Memory {
        fn run_migrations<'a, 'f>(&'a self) -> Response<'f, u64>
        where
            'a: 'f,
            Self: 'f,
        {
            Box::pin(async { Ok(1) })
        }

        fn run_first_boot<'a, 'b, 'c, 'd, 'f>(
            &'a self,
            _: &'b str,
            _: &'c str,
            hash: &'d str,
        ) -> Response<'f, FirstBootResult>
        where
            'a: 'f,
            'b: 'f,
            'c: 'f,
            'd: 'f,
            Self: 'f,
        {
            Box::pin(async move {
                Ok(if self.0.set(hash.to_owned()).is_ok() {
                    FirstBootResult::Initialized { admin_user_id: 1 }
                } else {
                    FirstBootResult::AlreadyInstalled
                })
            })
        }

        fn check_ready<'a, 'f>(&'a self) -> Response<'f, ReadyStatus>
        where
            'a: 'f,
            Self: 'f,
        {
            Box::pin(async move {
                Ok(ReadyStatus {
                    installed: self.0.get().is_some(),
                    migration_version: 1,
                    db_ok: true,
                    data_dir_ok: true,
                })
            })
        }
    }

    fn admin(password: &str) -> Option<FirstBootAdmin> {
        Some(FirstBootAdmin {
            username: "test-admin".into(),
            email: "admin@example.org".into(),
            password: password.into(),
        })
    }

    #[tokio::test]
    async fn installs_hashed_password() {
        let repo = Memory::default();
        run_startup_bootstrap(&repo, admin("first-test-password"))
            .await
            .unwrap();
        assert!(AuthService::verify_password(
            "first-test-password",
            repo.0.get().unwrap()
        ));
    }

    #[tokio::test]
    async fn first_boot_enforces_bcrypt_byte_limit() {
        let repo = Memory::default();
        let limit = "界".repeat(24);
        let over_limit = format!("{limit}a");
        let error = run_startup_bootstrap(&repo, admin(&over_limit))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("8–72 bytes"));
        assert!(repo.0.get().is_none());
        run_startup_bootstrap(&repo, admin(&limit)).await.unwrap();
        assert!(repo.0.get().is_some());
    }

    #[tokio::test]
    async fn repeated_install_keeps_original_hash() {
        let repo = Memory::default();
        run_startup_bootstrap(&repo, admin("first-test-password"))
            .await
            .unwrap();
        let original = repo.0.get().unwrap().clone();
        run_startup_bootstrap(&repo, admin("second-test-password"))
            .await
            .unwrap();
        assert_eq!(repo.0.get(), Some(&original));
    }

    #[tokio::test]
    async fn restart_without_credentials() {
        let repo = Memory::default();
        run_startup_bootstrap(&repo, admin("first-test-password"))
            .await
            .unwrap();
        run_startup_bootstrap(&repo, None).await.unwrap();
    }

    #[tokio::test]
    async fn refuses_unconfigured_install() {
        let repo = Memory::default();
        assert!(run_startup_bootstrap(&repo, None).await.is_err());
        assert!(repo.0.get().is_none());
    }
}
