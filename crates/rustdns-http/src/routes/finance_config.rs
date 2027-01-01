use super::*;
use std::collections::BTreeMap;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dnsr1/system-config/user/config",get(user))
        .route("/dnsr1/system-config/admin/config/test/{kind}",post(test))
        .route("/dnsr1/system-config/admin/config", get(read).put(save))
}
async fn read(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    data(
        s.billing
            .as_ref()
            .ok_or_else(missing)?
            .finance_settings(&a, None)
            .await?,
    )
}
async fn save(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    JsonBody(input): JsonBody<BTreeMap<String, Box<serde_json::value::RawValue>>>,
) -> Api {
    let changes = input
        .into_iter()
        .map(|(key, v)| {
            let text =
                serde_json::from_str::<String>(v.get()).unwrap_or_else(|_| v.get().to_owned());
            (key, text.trim().to_owned())
        })
        .collect();
    data(
        s.billing
            .as_ref()
            .ok_or_else(missing)?
            .finance_settings(&a, Some(changes))
            .await?,
    )
}

async fn user(State(s):Shared,RequireAuth(a):RequireAuth)->Api {
    data(s.billing.as_ref().ok_or_else(missing)?.public_settings(a.tenant_id).await?)
}

// Only the saved platform gateway may be probed. Never follow a redirect
// or transmit merchant credentials, payment orders or user information.
async fn epay(s:&AppState,a:&AuthContext)->AppResult<()> {
    let value=s.billing.as_ref().ok_or_else(missing)?.epay_probe_url(a).await?;
    let mut url=url::Url::parse(&value).map_err(|_|bad())?;
    if !url.has_host() || !url.username().is_empty() || url.password().is_some()
        || url.query().is_some() || url.fragment().is_some()
        || !(url.scheme()=="https" || (url.scheme()=="http" && matches!(url.host_str(),Some("127.0.0.1"|"[::1]")))) {
        return Err(bad());
    }
    url.set_fragment(None);
    let response=reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(5)).build().map_err(|_|bad())?
        .head(url).send().await.map_err(|_|bad())?;
    if !response.status().is_success() {return Err(bad());}
    Ok(())
}

async fn test(State(s):Shared,RequireAuth(a):RequireAuth,Param(kind):Param<String>)->Api {
    require_perm(&a,"dnsr1:system:config:test")?;
    platform(&a)?;
    if a.impersonator_user_id.is_some(){ return Err(AppError::Forbidden("代登不可测试通道".into()).into()); }
    let kind=kind.to_ascii_lowercase();
    let result=match kind.as_str() {
        "mail"=>super::mail::test(&s,&a).await,
        "dns"|"aggregate-dns"|"aggregatedns"=>s.aggregate_dns.list_domains(0,1,&Default::default()).await.map(|_|()),
        "epay"=>epay(&s,&a).await,
        _=>return Err(missing().into()),
    };
    let success=result.is_ok();
    data(json!({"success":success,"ok":success,"message":if success {"通道连接成功"} else {"连接失败，请核对已保存的配置和服务状态"}}))
}
