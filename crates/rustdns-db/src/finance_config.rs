use crate::{MySqlRepo, db};
use rustdns_core::{AppError, AppResult, AuthContext};
use std::collections::BTreeMap;

const KEYS: &[&str] = &[
    "site.name",
    "site.title",
    "site.logo",
    "site.keywords",
    "site.description",
    "site.icp",
    "site.portalEnabled",
    "site.portalTemplate",
    "site.portalHeroImage",
    "site.portalIntro",
    "site.portalSlogan",
    "site.contactImageUrl",
    "site.newUserGuideEnabled",
    "site.maintenanceEnabled",
    "site.maintenanceTitle",
    "site.maintenanceMessage",
    "site.maintenanceStartTime",
    "site.maintenanceEndTime",
    "site.maintenanceProgress",
    "mail.enabled",
    "mail.emailCodeEnabled",
    "mail.registerEmailCodeEnabled",
    "mail.allowedEmailSuffixes",
    "mail.notifyAdminOnRecord",
    "mail.notifyAdminOnRecharge",
    "mail.notifyUserOnRecord",
    "mail.notifyAdminOnError",
    "mail.adminNotifyEmails",
    "mail.smtpHost",
    "mail.smtpPort",
    "mail.username",
    "mail.senderName",
    "mail.password",
    "mail.sslEnabled",
    "mail.tlsEnabled",
    "nativeDns.cfToken","nativeDns.aliId","nativeDns.aliSecret","nativeDns.txId","nativeDns.txSecret",
    "aggregateDns.enabled",
    "aggregateDns.apiUrl",
    "aggregateDns.uid",
    "aggregateDns.secretKey",
    "aggregateDns.certOrderIds",
    "epay.enabled",
    "epay.mode",
    "epay.apiUrl",
    "epay.v2ApiUrl",
    "epay.pid",
    "epay.v1Key",
    "epay.v2MerchantPrivateKey",
    "epay.v2PlatformPublicKey",
    "epay.notifyUrl",
    "epay.returnUrl",
    "epay.notifyUrlHint",
    "epay.enabledMethods",
    "epay.feeRatePercent",
    "payment.customPointsEnabled",
    "payment.notice",
    "points.registerBonus",
    "points.editRecordCost",
];
fn secret(key: &str) -> bool {
    matches!(key, "nativeDns.cfToken"|"nativeDns.aliSecret"|"nativeDns.txSecret"|"mail.password" | "aggregateDns.secretKey" | "epay.v1Key" | "epay.v2MerchantPrivateKey")
}

impl MySqlRepo {
    pub async fn finance_settings(
        &self,
        a: &AuthContext,
        changes: Option<BTreeMap<String, String>>,
    ) -> AppResult<BTreeMap<String, String>> {
        let perm = if changes.is_some() {
            "dnsr1:system:config:edit"
        } else {
            "dnsr1:system:config:list"
        };
        let mut tx = self.pool.begin().await.map_err(db)?;
        crate::billing::actor(&mut tx, a).await?;
        if !a.has_permission(perm) || a.impersonator_user_id.is_some() {
            return Err(AppError::Forbidden("无权管理配置".into()));
        }
        let platform = a.admin_scope()==rustdns_core::TenantScope::PlatformAdmin;
        let capabilities = if a.tenant_id==0 { (true,true,true) } else {
            sqlx::query_as::<_,(bool,bool,bool)>("SELECT can_config_payment,can_config_smtp,can_edit_site_info FROM dnsr1_tenant
                WHERE id=? AND status='0' AND del_flag='0' AND (expire_time IS NULL OR expire_time>UTC_TIMESTAMP()) LOCK IN SHARE MODE")
                .bind(a.tenant_id).fetch_optional(&mut *tx).await.map_err(db)?
                .ok_or_else(||AppError::Forbidden("租户不可用".into()))?
        };
        let allowed=|k:&str| match k.split('.').next().unwrap_or("") {
            "site"=>capabilities.2,
            "mail"=> capabilities.1 && (platform || !matches!(k,"mail.emailCodeEnabled"|"mail.registerEmailCodeEnabled"|"mail.allowedEmailSuffixes")),
            "epay"|"payment"|"points"=>capabilities.0,
            "aggregateDns"|"nativeDns"=>platform,
            _=>false,
        };
        if let Some(changes) = changes {
            for (key, value) in changes {
                if !KEYS.contains(&key.as_str())
                    || (secret(&key) && (value.is_empty() || value == "******"))
                {
                    continue;
                }
                if !allowed(&key) {return Err(AppError::Forbidden("无权修改该配置".into()));}
                let invalid = || AppError::BadRequest("配置参数无效".into());
                if value.len() > 16384 || value.contains('\0') {
                    return Err(invalid());
                }
                match key.as_str() {
                    "mail.smtpPort" if value.parse::<u16>().unwrap_or(0)==0 => return Err(invalid()),
                    "mail.smtpHost"|"mail.username"|"mail.senderName" if value.chars().any(char::is_control) => return Err(invalid()),
                    "points.registerBonus" | "points.editRecordCost" => {
                        rustdns_domain::billing::parse_points(&value)?;
                    }
                    "epay.feeRatePercent" => {
                        let n = crate::payment::exact(&value, 4)?;
                        if n.is_sign_negative() || n >= 100.into() {
                            return Err(invalid());
                        }
                    }
                    "epay.mode" if !matches!(value.as_str(), "V1" | "V2") => return Err(invalid()),
                    "epay.enabled" | "payment.customPointsEnabled"
                        if !matches!(value.as_str(), "0" | "1") =>
                    {
                        return Err(invalid());
                    }
                    _ => {}
                }
                let alias = match key.as_str() {
                    "aggregateDns.uid"=>Some("aggregateDns.accessKey"),
                    "aggregateDns.apiUrl"=>Some("aggregateDns.baseUrl"), "site.maintenanceEnabled"=>Some("site.maintenance"), _=>None,
                };
                for k in std::iter::once(key.as_str()).chain(alias) {
                sqlx::query("INSERT INTO dnsr1_system_config(tenant_id,config_key,config_value) VALUES(?,?,?) ON DUPLICATE KEY UPDATE config_value=VALUES(config_value)")
                    .bind(a.tenant_id).bind(k).bind(&value).execute(&mut *tx).await.map_err(db)?;
                }
            }
        }
        let rows = sqlx::query_as::<_, (String, String)>(
            "SELECT config_key,config_value FROM dnsr1_system_config WHERE tenant_id=?",
        )
        .bind(a.tenant_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(rows
            .into_iter()
            .filter(|(k, _)| KEYS.contains(&k.as_str()) && allowed(k) && !secret(k))
            .collect())
    }
}


impl MySqlRepo {
    pub async fn public_settings(&self, tenant:i64) -> AppResult<BTreeMap<String,String>> {
        let values = sqlx::query_as::<_,(String,String)>("SELECT config_key,config_value FROM dnsr1_system_config
            WHERE tenant_id=? AND config_key IN ('epay.enabledMethods','epay.enabled','payment.notice','payment.customPointsEnabled',
                'points.editRecordCost','site.newUserGuideEnabled','exchange.enabled')")
            .bind(tenant).fetch_all(&self.pool).await.map_err(db)?;
        Ok(values.into_iter().collect())
    }

    pub async fn epay_probe_url(&self, actor:&AuthContext)->AppResult<String>{
        let mut tx=self.pool.begin().await.map_err(db)?;
        crate::billing::actor(&mut tx,actor).await?;
        let (mode,v1,v2):(Option<String>,Option<String>,Option<String>)=sqlx::query_as("SELECT
            MAX(IF(config_key='epay.mode',config_value,NULL)),MAX(IF(config_key='epay.apiUrl',config_value,NULL)),
            MAX(IF(config_key='epay.v2ApiUrl',config_value,NULL)) FROM dnsr1_system_config WHERE tenant_id=?")
            .bind(actor.tenant_id).fetch_one(&mut *tx).await.map_err(db)?;
        tx.commit().await.map_err(db)?;
        (if mode.as_deref()==Some("V2"){v2.filter(|v|!v.is_empty()).or(v1)}else{v1})
            .filter(|v|!v.is_empty()).ok_or_else(||AppError::BadRequest("未配置支付通道".into()))
    }
}

// Not part of public or general settings. Only an authenticated platform operator can use this store.
impl MySqlRepo {
    pub async fn plugin_settings(&self,a:&AuthContext,key:&str,change:Option<(&str,&str)>)->AppResult<String>{
        if a.admin_scope()!=rustdns_core::TenantScope::PlatformAdmin || a.impersonator_user_id.is_some()
            || !a.has_permission("dnsr1:system:config:edit") || !key.starts_with("plugins.") || key.len()>120 {
            return Err(AppError::Forbidden("仅平台管理员可管理插件".into()));
        }
        let mut tx=self.pool.begin().await.map_err(db)?;
        crate::billing::actor(&mut tx,a).await?;
        let paused:i64=sqlx::query_scalar("SELECT COUNT(*) FROM dnsr1_system_config WHERE tenant_id=0 AND config_key IN ('runtime.externalCallsPaused','runtime.testServerMode') AND LOWER(config_value) IN ('1','true','on','yes')")
            .fetch_one(&mut *tx).await.map_err(db)?;
        if paused>0 && key!="plugins.catalog"{return Err(AppError::Forbidden("外部调用已暂停".into()))}
        let current=sqlx::query_scalar::<_,String>("SELECT config_value FROM dnsr1_system_config WHERE tenant_id=0 AND config_key=? FOR UPDATE")
            .bind(key).fetch_optional(&mut *tx).await.map_err(db)?.unwrap_or_default();
        if let Some((expected,value))=change{
            if current!=expected || value.len()>65000{return Err(AppError::Conflict("状态已变化或配置过长，请刷新".into()))}
            sqlx::query("INSERT INTO dnsr1_system_config(tenant_id,config_key,config_value) VALUES(0,?,?) ON DUPLICATE KEY UPDATE config_value=VALUES(config_value)")
                .bind(key).bind(value).execute(&mut *tx).await.map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        Ok(current)
    }
}
impl MySqlRepo {
    pub async fn dns_accounts(&self,a:&AuthContext)->AppResult<BTreeMap<String,String>>{
        self.plugin_settings(a,"plugins.catalog",None).await?;
        let rows: Vec<(String,String)> = sqlx::query_as("SELECT config_key,config_value FROM dnsr1_system_config WHERE tenant_id=0 AND (config_key LIKE 'plugins.dns.%' OR config_key LIKE 'nativeDns.%' OR config_key LIKE 'aggregateDns.%') AND config_value<>''")
            .fetch_all(&self.pool).await.map_err(db)?;
        let mut out=BTreeMap::new();
        for (k,v) in &rows {
            if let Some(id)=k.strip_prefix("plugins.dns."){
                let config:serde_json::Value=serde_json::from_str(v).unwrap_or_default();
                out.insert(format!("php:{id}"),config["_accountName"].as_str().unwrap_or("").to_string());
            }
        }
        for (id,name,keys) in [
            ("cf","Cloudflare",&["nativeDns.cfToken"][..]),
            ("ali","阿里云",&["nativeDns.aliId","nativeDns.aliSecret"][..]),
            ("tx","腾讯云 DNSPod",&["nativeDns.txId","nativeDns.txSecret"][..]),
            ("dnsmgr","彩虹聚合 DNS",&["aggregateDns.baseUrl","aggregateDns.accessKey","aggregateDns.secretKey"][..])
        ] {
            if keys.iter().all(|key| rows.iter().any(|(k,_)| k==key)) {out.insert(id.into(),format!("{name} · 原直连"));}
        }
        Ok(out)
    }
    pub async fn configured_plugins(&self,a:&AuthContext)->AppResult<Vec<String>>{
        self.plugin_settings(a,"plugins.catalog",None).await?;
        sqlx::query_scalar("SELECT config_key FROM dnsr1_system_config WHERE tenant_id=0 AND (config_key LIKE 'plugins.dns.%' OR config_key LIKE 'plugins.cert.%') AND config_value<>''")
            .fetch_all(&self.pool).await.map_err(db)
    }
}
