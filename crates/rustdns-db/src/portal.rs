use async_trait::async_trait;
use rustdns_core::{error::AppResult,features::FeatureCapabilities,models::PublicPortalPayload,repos::PortalReadRepo};
use rustdns_domain::seo::{string,rich_text};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use sqlx::Row;
use std::collections::HashMap;
use crate::{MySqlRepo, db};

#[async_trait]
impl PortalReadRepo for MySqlRepo {
    async fn get_public_portal(&self,host:Option<&str>)->AppResult<PublicPortalPayload>{
        let host=host.unwrap_or("invalid.invalid");
        let scope=self.seo_scope(host).await?;
        let (tenant,site_id)=scope.unwrap_or((-1,None));
        let settings:HashMap<String,String>=sqlx::query_as::<_,(String,String)>("SELECT config_key,config_value FROM dnsr1_system_config
            WHERE tenant_id=? AND config_key IN ('site.name','site.title','site.keywords','site.description','site.logo','site.icp',
            'site.portalEnabled','site.portalTemplate','site.maintenance','site.maintenanceEnabled','site.maintenanceTitle',
            'site.maintenanceStartTime','site.maintenanceEndTime','site.maintenanceProgress','site.maintenanceMessage','site.portalHeroImage','site.portalIntro','site.portalSlogan','site.contactImageUrl') AND ?=1")
            .bind(tenant).bind(site_id.is_none() && scope.is_some()).fetch_all(&self.pool).await.map_err(db)?.into_iter().collect();
        let value=|k:&str|settings.get(k).map(String::as_str);
        let message=value("site.maintenanceMessage").unwrap_or_default();
        let progress=value("site.maintenanceProgress").and_then(|v|v.parse::<i32>().ok()).unwrap_or_default().clamp(0,100);
        let template=value("site.portalTemplate").unwrap_or("default");
        let mut site=json!({"name":value("site.name").unwrap_or("RustDNS"),"title":value("site.title").unwrap_or("RustDNS"),
            "portalEnabled":if scope.is_some() && !matches!(value("site.portalEnabled"),Some("false"|"0")){"1"}else{"0"},
            "portalTemplate":template,"keywords":value("site.keywords"),"description":value("site.description"),
            "icp":value("site.icp"),"logo":value("site.logo"),"portalHeroImage":value("site.portalHeroImage"),
            "portalIntro":value("site.portalIntro"),"portalSlogan":value("site.portalSlogan"),"contactImageUrl":value("site.contactImageUrl")});
        if let Some(id)=site_id{
            let raw:String=sqlx::query_scalar("SELECT settings FROM dnsr1_seo_site WHERE id=? AND active_domain=? AND tenant_id=? AND del_flag='0' AND status='0'")
                .bind(id).bind(host).bind(tenant).fetch_one(&self.pool).await.map_err(db)?;
            let info:Value=serde_json::from_str(&raw).unwrap_or_default();
            for (to,from) in [("name","siteName"),("title","siteTitle"),("keywords","keywords"),("description","description"),("icp","icp"),("logo","logoUrl"),("portalIntro","description"),("portalSlogan","siteTitle")]{
                site[to]=json!(string(&info,from));
            }
        }
        let mut notices=Vec::new();
        if scope==Some((0,None)) {
            for r in sqlx::query("SELECT notice_id,notice_title,notice_content FROM sys_notice WHERE status='0' AND (publish_time IS NULL OR publish_time<=UTC_TIMESTAMP(6))
                ORDER BY top_flag DESC,notice_id DESC LIMIT 8").fetch_all(&self.pool).await.map_err(db)?{
                notices.push(json!({"noticeId":r.try_get::<i64,_>(0).map_err(db)?,"noticeTitle":r.try_get::<String,_>(1).map_err(db)?,
                    "noticeContent":rich_text(r.try_get::<&str,_>(2).map_err(db)?)}));
            }
        }
        let stats=if scope.is_some() && site_id.is_none(){
            let (domains,records):(u64,u64)=sqlx::query_as("SELECT
                (SELECT CAST(COUNT(*) AS UNSIGNED) FROM dnsr1_domain WHERE tenant_id=? AND del_flag='0' AND status='0' AND hidden_status=0 AND shared=1 AND COALESCE(group_id,0)=0),
                (SELECT CAST(COUNT(*) AS UNSIGNED) FROM dnsr1_dns_record WHERE tenant_id=? AND del_flag='0')")
                .bind(tenant).bind(tenant).fetch_one(&self.pool).await.map_err(db)?;
            json!({"domainCount":domains,"recordCount":records})
        }else{json!({})};
        Ok(PublicPortalPayload{site,stats,features:FeatureCapabilities::open_source_default(),notices,
            actions:json!({"loginUrl":"/login","registerUrl":"/register","dashboardUrl":"/account/console"}),
            template:template.to_string(),maintenance:json!({"enabled":matches!(value("site.maintenanceEnabled").or_else(||value("site.maintenance")),Some("1"|"true")),
                "title":value("site.maintenanceTitle"),"startTime":value("site.maintenanceStartTime"),
                "endTime":value("site.maintenanceEndTime"),"message":message,"displayText":message,"progress":progress})})
    }
}

impl MySqlRepo{
    pub async fn portal_visit(&self,host:&str,v:&Value,referrer:&str)->AppResult<bool>{
        let Some((tenant,_))=self.seo_scope(host).await? else{return Ok(false);};
        let site=if host.is_empty(){"main"}else{host};
        let field=|k:&str,n:usize|string(v,k).chars().filter(|c|!c.is_control()).take(n).collect::<String>();
        let token=|k:&str|{
            let raw=string(v,k);
            if raw.is_empty(){uuid::Uuid::new_v4().simple().to_string()}
            else{hex::encode(Sha256::digest(format!("{tenant}/{site}/{k}/{raw}").as_bytes()))}
        };
        let path=field("path",500);
        let path=path.split(['?','#']).next().filter(|s|s.starts_with('/')).unwrap_or("/");
        let written=sqlx::query("INSERT INTO dnsr1_portal_visit
            (tenant_id,site_code,visitor_id,session_id,event_id,path,referrer,title,duration,language,screen,template_code)
            VALUES (?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(tenant).bind(site).bind(token("visitorId")).bind(token("sessionId")).bind(token("eventId"))
            .bind(path).bind(referrer).bind(field("title",255)).bind(v["duration"].as_i64().unwrap_or_default().clamp(0,86400))
            .bind(field("language",64)).bind(field("screen",64)).bind(field("templateCode",64)).execute(&self.pool).await;
        match written{
            Err(sqlx::Error::Database(e)) if e.is_unique_violation()=>Ok(false),
            r=>r.map(|_|true).map_err(db)
        }
    }
}
