use serde::{Deserialize, Serialize};

/// Frozen Gate G0 capability flags returned on `/getInfo` (top-level `features`)
/// and `/dnsr1/public/portal` (`data.features`).
///
/// The first 10 flags are permanently locked to `false` in the MIT open-source edition.
/// Only `pro_risk_saas` and `pro_cdn_saas` may become `true` when an external Pro
/// provider is registered, enabled by platform & tenant config, and permitted for the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FeatureCapabilities {
    pub commercial_license: bool,
    pub redis_cache: bool,
    pub pages_hosting: bool,
    pub domain_registration: bool,
    pub local_ai_detection: bool,
    pub ai_assistant: bool,
    pub rainyun_rewards: bool,
    pub code_generator: bool,
    pub integration_test: bool,
    pub legacy_updater: bool,
    pub pro_risk_saas: bool,
    pub pro_cdn_saas: bool,
}

impl FeatureCapabilities {
    /// Default MIT open-source edition flags (all excluded & Pro flags disabled).
    pub const fn open_source_default() -> Self {
        Self {
            commercial_license: false,
            redis_cache: false,
            pages_hosting: false,
            domain_registration: false,
            local_ai_detection: false,
            ai_assistant: false,
            rainyun_rewards: false,
            code_generator: false,
            integration_test: false,
            legacy_updater: false,
            pro_risk_saas: false,
            pro_cdn_saas: false,
        }
    }

    /// Construct capability flags while enforcing open-source hard locks on B/C exclusions.
    pub const fn for_providers(pro_risk_saas: bool, pro_cdn_saas: bool) -> Self {
        Self {
            pro_risk_saas,
            pro_cdn_saas,
            ..Self::open_source_default()
        }
    }
}
