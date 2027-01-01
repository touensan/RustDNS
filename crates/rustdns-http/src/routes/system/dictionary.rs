use super::*;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/system/dict/type/optionselect", get(type_options))
        .route("/system/dict/type/refreshCache", delete(refresh_dict))
        .route("/system/dict/data/type/{key}", get(values))
        .route("/system/config/configKey/{key}", get(config_key))
        .route("/system/config/refreshCache", delete(refresh_config))
        .route("/system/dict/type/list", get(list_dict_types))
        .route("/system/dict/type/{id}", get(dict_type).delete(delete_dict_types))
        .route("/system/dict/type", post(add_dict_type).put(edit_dict_type))
        .route("/system/dict/data/list", get(list_dict_data))
        .route("/system/dict/data/{id}", get(dict_data).delete(delete_dict_data))
        .route("/system/dict/data", post(add_dict_data).put(edit_dict_data))
        .route("/system/config/list", get(list_configs))
        .route("/system/config/{id}", get(config).delete(delete_configs))
        .route("/system/config", post(add_config).put(edit_config))
}

async fn values(State(s): Shared, _: RequireAuth, Param(key): Param<String>) -> Api {
    data(s.system.get_dict_data_by_type(&key).await?)
}

async fn type_options(State(s): Shared, _: RequireAuth) -> Api {
    data(s.system.list_dict_types(&DictTypeQuery::default(), &options()).await?.0)
}

async fn config_key(State(s): Shared, RequireAuth(a): RequireAuth, Param(key): Param<String>) -> Api {
    if !matches!(key.as_str(), "sys.index.skinName" | "sys.index.sideTheme"
        | "sys.account.captchaEnabled" | "sys.account.registerUser") {
        require_perm(&a, "system:config:query")?;
        // Fold separators as well as case so api_key and api-key are both protected.
        let compact: String = key.to_ascii_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
        if ["password", "secret", "token", "apikey", "private", "blacklist", "blackiplist"]
            .iter().any(|part| compact.contains(*part)) {
            return Err(forbidden().into());
        }
    }
    data(s.system.get_config_value_by_key(&key).await?.unwrap_or_default())
}

// All reads are live. No out-of-process cache to invalidate.
async fn refresh_dict(RequireAuth(a): RequireAuth) -> Api {
    global(&a,"system:dict:remove")?;
    ok()
}

async fn refresh_config(RequireAuth(a): RequireAuth) -> Api {
    global(&a,"system:config:remove")?;
    ok()
}

async fn list_dict_types(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<DictTypeQuery>, Page(p): Page) -> Api {
    require_perm(&a,"system:dict:list")?;
    table(s.system.list_dict_types(&q, &p).await?)
}

async fn dict_type(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:dict:query")?;
    data(found(s.system.get_dict_type(id).await?)?)
}

async fn add_dict_type(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(mut c): JsonBody<UpsertDictType>) -> Api {
    global(&a,"system:dict:add")?;
    c.dict_id = None;
    s.system.create_dict_type(c.command(a.user_name)).await?;
    ok()
}

async fn edit_dict_type(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<UpsertDictType>) -> Api {
    global(&a,"system:dict:edit")?;
    c.dict_id.ok_or_else(bad)?;
    s.system.update_dict_type(c.command(a.user_name)).await?;
    ok()
}

async fn delete_dict_types(State(s): Shared, RequireAuth(a): RequireAuth, Param(raw): Param<String>) -> Api {
    global(&a,"system:dict:remove")?;
    s.system.delete_dict_types(&ids(&raw)?).await?;
    ok()
}

async fn list_dict_data(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<DictDataQuery>, Page(p): Page) -> Api {
    require_perm(&a,"system:dict:list")?;
    table(s.system.list_dict_data(&q, &p).await?)
}

async fn dict_data(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:dict:query")?;
    // The frozen repository only exposes paged dictionary rows.
    let mut p = options();
    loop {
        let (rows,total) = s.system.list_dict_data(&DictDataQuery::default(), &p).await?;
        if rows.is_empty() { break; }
        if let Some(row) = rows.into_iter().find(|r| r.dict_code == id) { return data(row); }
        if p.offset() + p.page_size >= total { break; }
        p.page_num += 1;
    }
    Err(missing().into())
}

async fn add_dict_data(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(mut c): JsonBody<UpsertDictData>) -> Api {
    global(&a,"system:dict:add")?;
    c.dict_code = None;
    s.system.create_dict_data(c.command(a.user_name)).await?;
    ok()
}

async fn edit_dict_data(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<UpsertDictData>) -> Api {
    global(&a,"system:dict:edit")?;
    c.dict_code.ok_or_else(bad)?;
    s.system.update_dict_data(c.command(a.user_name)).await?;
    ok()
}

async fn delete_dict_data(State(s): Shared, RequireAuth(a): RequireAuth, Param(raw): Param<String>) -> Api {
    global(&a,"system:dict:remove")?;
    s.system.delete_dict_data(&ids(&raw)?).await?;
    ok()
}

async fn list_configs(State(s): Shared, RequireAuth(a): RequireAuth, Q(q): Q<ConfigQuery>, Page(p): Page) -> Api {
    require_perm(&a,"system:config:list")?;
    table(s.system.list_configs(&q, &p).await?)
}

async fn config(State(s): Shared, RequireAuth(a): RequireAuth, Param(id): Param<i64>) -> Api {
    require_perm(&a,"system:config:query")?;
    data(found(s.system.get_config_by_id(id).await?)?)
}

async fn add_config(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(mut c): JsonBody<UpsertConfig>) -> Api {
    global(&a,"system:config:add")?;
    c.config_id = None;
    s.system.create_config(c.command(a.user_name)).await?;
    ok()
}

async fn edit_config(State(s): Shared, RequireAuth(a): RequireAuth, JsonBody(c): JsonBody<UpsertConfig>) -> Api {
    global(&a,"system:config:edit")?;
    c.config_id.ok_or_else(bad)?;
    s.system.update_config(c.command(a.user_name)).await?;
    ok()
}

async fn delete_configs(State(s): Shared, RequireAuth(a): RequireAuth, Param(raw): Param<String>) -> Api {
    global(&a,"system:config:remove")?;
    s.system.delete_configs(&ids(&raw)?).await?;
    ok()
}
