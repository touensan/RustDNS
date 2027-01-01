use super::*;
use chrono::Utc;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/captchaImage", get(captcha))
        .route("/login", post(login))
        .route("/register", post(register))
        .route("/getInfo", get(info))
        .route("/getRouters", get(routers))
        .route("/logout", post(logout))
        .route("/unlockscreen", post(unlock))
        .route("/dnsr1/version/overview", get(version))
}

#[derive(Deserialize)]
struct Scene { scene: Option<String> }

async fn captcha(State(s): Shared, Q(q): Q<Scene>) -> Api {
    let mut payload=s.auth.generate_captcha(q.scene.as_deref().unwrap_or("login")).await?;
    let cfg=mail::settings(&s).await?;
    payload["registerEmailCodeEnabled"]=json!(cfg.register());
    payload["mailAllowedEmailSuffixes"]=json!(cfg.suffixes().join(","));
    payload["mailEmailSuffixTip"]=json!(cfg.tip());
    extra(payload)
}

#[derive(Deserialize)]
struct Credentials {
    #[serde(alias="userName")]
    username: String,
    password: String,
    #[serde(default)]
    email: String,
    #[serde(default,rename="emailCode")]
    email_code: String,
    #[serde(default)]
    code: String,
    #[serde(default)]
    uuid: String,
}

async fn login(State(s): Shared, Peer(ip,ua): Peer, JsonBody(c): JsonBody<Credentials>) -> Api {
    let token = s.auth.login(&c.username, &c.password, &c.code, &c.uuid, &ip, &ua).await?;
    extra(json!({"token":token}))
}

async fn register(State(s): Shared, JsonBody(c): JsonBody<Credentials>) -> Api {
    if let Some(db)=&s.billing {
        mail::registration(&s).await?;
        let name=c.username.trim();
        rustdns_auth::AuthService::validate_username(name)?;
        if name.chars().count()>20 || !(5..=20).contains(&c.password.chars().count()){return Err(bad().into());}
        let settings=mail::settings(&s).await?;
        let email=if !settings.register() && c.email.trim().is_empty(){String::new()}else{settings.normalize(&c.email,true)?};
        let proof=if settings.register() {
            Some(mail::checked(&s,"register",0,&email,&c.email_code).await?)
        }else{
            s.auth.mail_captcha(&c.uuid,&c.code).await?;
            None
        };
        let hash=rustdns_auth::AuthService::hash_async(c.password).await?;
        db.register_with_mail(name,&email,&hash,proof).await?;
    }else{
        s.auth.register(&c.username, &c.password, &c.email, &c.code, &c.uuid).await?;
    }
    ok()
}

pub(super) async fn user_view(s: &AppState, id: i64) -> AppResult<UserView> {
    let user = found(s.system.find_user_by_id(id).await?.filter(|u| u.del_flag == "0"))?;
    let dept = match user.dept_id {
        Some(id) => s.system.get_dept(id).await?,
        None => None,
    };
    Ok(user.to_view(dept, s.system.get_user_roles(id).await?))
}

async fn info(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let user = user_view(&s, a.user_id).await?;
    let modify = s.system.get_config_value_by_key("sys.account.initPasswordModify").await?;
    let days = s.system.get_config_value_by_key("sys.account.passwordValidateDays").await?
        .and_then(|v| v.parse::<i64>().ok()).unwrap_or_default();
    let expired = days > 0 && user.pwd_update_date.is_none_or(|d| (Utc::now()-d).num_days() > days);
    extra(json!({"user":user, "roles":a.roles, "permissions":a.permissions, "features":s.features,
        "isDefaultModifyPwd":modify.as_deref() == Some("1") && user.pwd_update_date.is_none(),
        "isPasswordExpired":expired}))
}

async fn routers(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    let mut menus = s.system.get_user_menus(a.user_id, a.is_admin()).await?;
    let issuer = a.has_permission("dnsr1:exchange:code:add");
    menus.retain(|m| match m.menu_id {
        3300 | 3301 => false,
        2313 => !issuer,
        3204 => issuer,
        _ => true,
    });
    for menu in &mut menus {
        match menu.menu_id {
            3204 => menu.menu_name = "生成兑换码".into(),
            2313 => menu.menu_name = "兑换积分".into(),
            3206 => { menu.menu_name = "站点配置".into(); menu.query = None; }
            _ => (),
        }
    }
    data(rustdns_auth::build_routers(&menus))
}

async fn logout(State(s): Shared, RequireAuth(a): RequireAuth) -> Api {
    s.auth.logout(&a).await?;
    Ok(Json(json!(AjaxResult::ok_msg("退出成功"))))
}

#[derive(Deserialize)]
struct Unlock { password: String }

async fn unlock(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<Unlock>) -> Api {
    s.auth.unlock_screen(&a, &c.password).await?;
    ok()
}


async fn version(RequireAuth(a): RequireAuth) -> Api {
    require_perm(&a, "dnsr1:system:config:list")?;
    data(json!({"name":"RustDNS", "version":env!("CARGO_PKG_VERSION"), "updateMode":"bt-plugin"}))
}
