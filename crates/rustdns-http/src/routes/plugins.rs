use super::*;
use rustdns_adapters::plugins::{catalog, invoke, validate};
use rustdns_domain::validator::normalize_domain_name;
use std::collections::BTreeMap;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/system-config/admin/plugins", get(list).post(action))
        .layer(axum::middleware::map_response(
            |mut response: axum::response::Response| async move {
                response.headers_mut().insert(
                    axum::http::header::CACHE_CONTROL,
                    "no-store".parse().unwrap(),
                );
                response
            },
        ))
}

async fn list(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let repo = s.billing.as_ref().ok_or_else(missing)?;
    repo.plugin_settings(&a, "plugins.catalog", None).await?;
    let mut result = catalog().await?.clone();
    result["configured"] = json!(repo.configured_plugins(&a).await?);
    result["accounts"]=json!(repo.dns_accounts(&a).await?);
    data(result)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
#[derive(Default)]
struct Input {
    family: String,
    provider: String,
    action: String,
    config: BTreeMap<String, String>,
    account: String,
    label: String,
    domains: Vec<String>,
    root: String,

    confirm: bool,
    zone: String,
    page: u32,
}
static MUTATION: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
async fn action(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(x): JsonBody<Input>,
) -> Api {
    let repo = s.billing.as_ref().ok_or_else(missing)?;
    let (f, p, op) = (x.family.as_str(), x.provider.as_str(), x.action.as_str());
    if !matches!(f, "dns" | "cert")
        || p.is_empty()
        || p.len() > 40
        || !p.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return Err(bad().into());
    }
    let _guard = MUTATION
        .try_lock()
        .map_err(|_| AppError::Conflict("插件正在执行，请稍后重试".into()))?;
    let create=f=="dns" && op=="save" && x.account.is_empty();
    let account=if create {format!("{p}-{}",uuid::Uuid::new_v4().simple())}
        else if f=="dns" && !x.account.is_empty(){x.account.clone()}else{p.to_string()};
    if f=="dns" && rustdns_adapters::plugins::dns_provider(&account)?!=p {return Err(bad().into())}
    let key = format!("plugins.{f}.{account}");
    let old = repo.plugin_settings(&a, &key, None).await?;
    validate(f, p).await?;
    let mut saved: Value = if old.is_empty() {
        json!({})
    } else {
        serde_json::from_str(&old).map_err(|_| bad())?
    };
    let mut state = saved["state"].clone();
    let pending = state["order"].is_object() || state["order"].is_array();
    if op == "state" {
        return data(
            json!({"configured":!old.is_empty(),"pending":pending,"records":state["records"],"domains":state["domains"],"ready":saved["cert"]["fullchain"].is_string()}),
        );
    }
    let mut config = if f == "dns" {
        saved.clone()
    } else {
        saved["config"].clone()
    };
    if op == "save" {
        if pending || x.config.is_empty() {
            return Err(bad().into());
        }
        if f=="dns" && (create!=old.is_empty() || x.label.trim().is_empty() || x.label.chars().count()>48 || x.label.chars().any(char::is_control)) {return Err(bad().into())}
        config = json!(x.config);
        if config.to_string().len() > 24000 {
            return Err(bad().into());
        }
        for field in catalog().await?["plugins"][f][p]["fields"]
            .as_array()
            .ok_or_else(bad)?
        {
            let k = field["key"].as_str().ok_or_else(bad)?;
            if field["required"] == true && config[k].as_str().unwrap_or_default().trim().is_empty()
            {
                return Err(AppError::BadRequest("请填写必填的账号参数".into()).into());
            }
        }
        let result =
            invoke(json!({"family":f,"provider":p,"config":config,"action":"check"})).await?;
        if f == "dns" {
            config["_accountName"]=json!(x.label.trim());
            saved = config;
        } else {
            saved["config"] = config;
            saved["state"] = result;
        }
        repo.plugin_settings(&a, &key, Some((&old, &saved.to_string())))
            .await?;
        return data(json!({"account":account}));
    }
    if old.is_empty() {
        return Err(AppError::BadRequest("请先保存插件账号".into()).into());
    }
    if f == "cert" && op == "download" && saved["cert"]["fullchain"].is_string() {
        return data(&saved["cert"]);
    }
    if f=="dns" && matches!(op,"records"|"logs"|"lines"|"ttl") {
        if !x.zone.starts_with(&format!("php:{account}:")) || x.page>10000 {return Err(bad().into())}
        let domain=s.aggregate_dns.get_domain(&x.zone).await?.ok_or_else(missing)?;
        if domain.id!=x.zone{return Err(bad().into())}
        if op=="records"{
            let result=s.aggregate_dns.list_records(&domain.id,None,x.page as usize*20,20).await?;
            let items:Vec<_>=result.rows.iter().map(|r|json!({"host":r.name,"type":r.record_type,"value":r.value,"line":r.line,"ttl":r.ttl,"status":r.status})).collect();
            return data(json!({"list":items,"total":result.total}))
        }
        let zone=rustdns_adapters::plugins::zone_id(&domain.id)?;
        return data(invoke(json!({"family":f,"provider":p,"action":op,"config":config,"domain":domain.name,"zone":zone,"page":x.page+1,"limit":20})).await?)
    }
    if !x.confirm {
        return Err(bad().into());
    }
    let mut input = json!({"family":f,"provider":p,"config":config,"action":op,"state":state});
    match (f, op) {
        ("cert", "issue") if !pending => {
            let root = normalize_domain_name(&x.root)?;
            if x.domains.is_empty() || x.domains.len() > 100 {
                return Err(bad().into());
            }
            for d in &x.domains {
                let base = normalize_domain_name(d.strip_prefix("*.").unwrap_or(d))?;
                if base != root && !base.ends_with(&format!(".{root}")) {
                    return Err(bad().into());
                }
            }
            input["root"] = json!(root);
            input["domains"] = json!(x.domains);
            state = invoke(input).await?;
        }
        ("cert", "finish" | "cancel") if pending => {
            let result = invoke(input).await?;
            if op == "finish" {
                saved["cert"] = result;
            }
            state = json!({"ext":state["ext"]});
        }
        _ => return Err(bad().into()),
    }
    saved["state"] = state.clone();
    repo.plugin_settings(&a, &key, Some((&old, &saved.to_string())))
        .await?;
    data(json!({"records":state["records"],"ready":saved["cert"]["fullchain"].is_string()}))
}
