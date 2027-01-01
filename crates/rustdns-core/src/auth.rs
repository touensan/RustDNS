/// Explicit tenant isolation scope derived from authenticated caller context.
///
/// Domain and repository layers never accept `Option<i64>` as an implicit admin bypass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantScope {
    PlatformAdmin,
    Tenant(i64),
    SelfOnly { tenant_id: i64, user_id: i64 },
}

/// Mandatory authenticated caller context threaded into every protected domain/repo call.
#[derive(Debug, Clone)]
pub struct AuthContext {
    pub user_id: i64,
    pub user_name: String,
    pub nick_name: String,
    pub tenant_id: i64,
    pub is_platform_admin: bool,
    pub impersonator_user_id: Option<i64>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub session_public_id: String,
    pub sid_hash: [u8; 32],
    pub auth_version: i64,
}

impl AuthContext {
    pub fn is_admin(&self) -> bool {
        self.is_platform_admin
            || self.user_id == 1
            || self.roles.iter().any(|r| r == "admin")
            || self.permissions.iter().any(|p| p == "*:*:*")
    }

    pub fn has_permission(&self, perm: &str) -> bool {
        if self.is_admin() {
            return true;
        }
        self.permissions.iter().any(|p| p == perm || p == "*:*:*")
    }

    pub fn has_any_permission(&self, perms: &[&str]) -> bool {
        if self.is_admin() {
            return true;
        }
        perms.iter().any(|perm| self.has_permission(perm))
    }

    pub fn admin_scope(&self) -> TenantScope {
        if self.is_admin() && self.tenant_id == 0 {
            TenantScope::PlatformAdmin
        } else {
            TenantScope::Tenant(self.tenant_id)
        }
    }

    pub fn self_scope(&self) -> TenantScope {
        TenantScope::SelfOnly {
            tenant_id: self.tenant_id,
            user_id: self.user_id,
        }
    }

    pub fn can_access_tenant(&self, target_tenant_id: i64) -> bool {
        match self.admin_scope() {
            TenantScope::PlatformAdmin => true,
            TenantScope::Tenant(tid) => tid == target_tenant_id,
            TenantScope::SelfOnly { tenant_id, .. } => tenant_id == target_tenant_id,
        }
    }
}
