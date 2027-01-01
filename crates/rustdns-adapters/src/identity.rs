//! Only deployment configuration can override the endpoints that receive PII.
//! Provider responses and URLs may contain secrets, never propagate them to logs.
use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::{Client, RequestBuilder};
use rustdns_core::{AppError, AppResult};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
use url::Url;

fn invalid() -> AppError {
    AppError::BadRequest("实名认证渠道配置无效".into())
}
fn upstream() -> AppError {
    AppError::ServiceUnavailable("实名服务暂不可用".into())
}

pub fn provider(code: &str) -> AppResult<&'static str> {
    match code.trim().to_ascii_uppercase().as_str() {
        "ALIPAY" | "HUANYING_ALIPAY" | "HUANYING" => Ok("HUANYING"),
        "TENCENT" | "TENCENT_FACEID" => Ok("TENCENT_FACEID"),
        "WHITEYUN_ALIPAY" => Ok("WHITEYUN_ALIPAY"),
        "MANUAL" => Ok("MANUAL"),
        _ => Err(invalid()),
    }
}

fn endpoint(key: &str, default: &str) -> AppResult<Url> {
    let source = std::env::var(key).unwrap_or_else(|_| default.into());
    let url = Url::parse(&source).map_err(|_| invalid())?;
    if !(url.scheme() == "https"
        || (url.scheme() == "http" && matches!(url.host_str(), Some("127.0.0.1" | "[::1]"))))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    Ok(url)
}

fn credentials(raw: &str) -> AppResult<Value> {
    if raw.starts_with('{') {
        return serde_json::from_str(raw).map_err(|_| invalid());
    }
    if ["apiKey=", "apikey=", "secretId=", "secretKey="]
        .iter()
        .any(|k| raw.starts_with(k))
    {
        let mut v = json!({});
        for part in raw.split([';', '\n']).filter(|p| !p.trim().is_empty()) {
            let (key, value) = part.split_once('=').ok_or_else(invalid)?;
            v[key.trim()] = Value::String(value.trim().to_owned());
        }
        Ok(v)
    } else {
        Ok(json!({"apiKey":raw}))
    }
}

fn secret(conf: &Value, keys: &[&str], env: &str) -> AppResult<String> {
    let raw = keys
        .iter()
        .find_map(|k| conf[*k].as_str())
        .ok_or_else(invalid)?
        .trim();
    let value = if let Some(var) = raw.strip_prefix("env:") {
        // A reference for one provider must never send another provider's
        // credential to the selected endpoint.
        if var != env && !var.starts_with(&format!("RUSTDNS_IDENTITY_{env}_")) {
            return Err(invalid());
        }
        std::env::var(var).map_err(|_| invalid())?
    } else {
        raw.into()
    };
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(invalid());
    }
    Ok(value)
}

fn client() -> AppResult<Client> {
    Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| upstream())
}

async fn send(request: RequestBuilder) -> AppResult<Value> {
    let mut response = request.send().await.map_err(|_| upstream())?;
    if !response.status().is_success() {
        return Err(upstream());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| upstream())? {
        if chunk.len() + bytes.len() > 128 * 1024 {
            return Err(upstream());
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| upstream())
}

pub(super) fn tc_mac(key: &[u8], message: &str) -> AppResult<Vec<u8>> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_| invalid())?;
    mac.update(message.as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

fn tencent(conf: &Value, action: &str, body: Value) -> AppResult<RequestBuilder> {
    let id = secret(
        conf,
        &["secretId", "secret_id", "tencentSecretId"],
        "TENCENT_SECRET_ID",
    )?;
    let key = secret(
        conf,
        &["secretKey", "secret_key", "tencentSecretKey"],
        "TENCENT_SECRET_KEY",
    )?;
    let now = Utc::now();
    let date = now.format("%Y-%m-%d").to_string();
    let ts = now.timestamp();
    let body = body.to_string();
    let content_type = "application/json; charset=utf-8";
    let host = "faceid.tencentcloudapi.com";
    let request = format!(
        "POST\n/\n\ncontent-type:{content_type}\nhost:{host}\n\ncontent-type;host\n{}",
        hex::encode(Sha256::digest(body.as_bytes()))
    );
    let scope = format!("{date}/faceid/tc3_request");
    let signing = format!(
        "TC3-HMAC-SHA256\n{ts}\n{scope}\n{}",
        hex::encode(Sha256::digest(request.as_bytes()))
    );
    let date_key = tc_mac(format!("TC3{key}").as_bytes(), &date)?;
    let sign_key = tc_mac(&tc_mac(&date_key, "faceid")?, "tc3_request")?;
    let signature = hex::encode(tc_mac(&sign_key, &signing)?);
    let auth = format!(
        "TC3-HMAC-SHA256 Credential={id}/{scope}, SignedHeaders=content-type;host, Signature={signature}"
    );
    Ok(client()?
        .post(format!("https://{host}/"))
        .header("Authorization", auth)
        .header("Content-Type", content_type)
        .header("X-TC-Action", action)
        .header("X-TC-Timestamp", ts.to_string())
        .header("X-TC-Version", "2018-03-01")
        .header(
            "X-TC-Region",
            conf["region"].as_str().unwrap_or("ap-guangzhou"),
        )
        .body(body))
}

enum Operation<'a> {
    Start {
        name: &'a str,
        card: &'a str,
        meta: Option<&'a str>,
        user: i64,
    },
    Query(&'a str),
}

fn data(provider: &str, body: Value) -> AppResult<Value> {
    let value = match provider {
        "HUANYING" if body["code"] == 200 || body["code"] == "200" => &body["data"],
        "WHITEYUN_ALIPAY" if body["result"] == "VALID" => &body["data"],
        "TENCENT_FACEID" if body["Response"]["Error"].is_null() => &body["Response"],
        _ => return Err(upstream()),
    };
    if !value.is_object() {
        return Err(upstream());
    }
    Ok(value.clone())
}

async fn call(provider: &str, raw: &str, op: Operation<'_>) -> AppResult<Value> {
    let conf = credentials(raw)?;
    let mut credential = None;
    let req = match provider {
        "HUANYING" => {
            let key = secret(&conf, &["apikey", "apiKey"], "HY_REALNAME_APIKEY")?;
            let url = endpoint(
                "RUSTDNS_REALNAME_HUANYING_URL",
                "https://api.52hyjs.com/api/zfb/",
            )?;
            let mut url = url;
            {
                let mut q = url.query_pairs_mut();
                q.append_pair("apikey", &key);
                match op {
                    Operation::Start { name, card, .. } => q
                        .append_pair("action", "getAuthUrl")
                        .append_pair("user_name", name)
                        .append_pair("cert_no", card),
                    Operation::Query(id) => q
                        .append_pair("action", "query")
                        .append_pair("verify_id", id),
                };
            }
            credential = Some(key);
            client()?.get(url)
        }
        "WHITEYUN_ALIPAY" => {
            let key = secret(
                &conf,
                &["apiKey", "apikey"],
                "DNSR1_WHITEYUN_REALNAME_API_KEY",
            )?;
            credential = Some(key.clone());
            let base = endpoint(
                "RUSTDNS_REALNAME_WHITEYUN_URL",
                "https://apiauth.whiteyun.com/api/realname/v1",
            )?;
            let (path, body) = match op {
                Operation::Start { name, card, .. } => (
                    "start",
                    json!({"protocol_version":1,"real_name":name,"id_card":card}),
                ),
                Operation::Query(id) => ("query", json!({"protocol_version":1,"verify_id":id})),
            };
            client()?
                .post(format!("{}/{path}", base.as_str().trim_end_matches('/')))
                .header("Authorization", format!("WhiteyunAPI {key}"))
                .json(&body)
        }
        "TENCENT_FACEID" => match op {
            Operation::Start {
                name,
                card,
                meta,
                user,
            } => {
                let mut body = json!({"CompareLib":conf["compareLib"].as_str().unwrap_or("BUSINESS"),"IdCard":card,"Name":name,
                    "Extra":format!("dnsr1:{user}:{}",Utc::now().timestamp_millis())});
                if let Some(meta) = meta.filter(|s| !s.is_empty()) {
                    body["Meta"] = json!(meta);
                }
                if let Some(rule) = conf["ruleId"].as_str().filter(|s| !s.is_empty()) {
                    body["RuleId"] = json!(rule);
                }
                tencent(&conf, "GetFaceIdToken", body)?
            }
            Operation::Query(id) => tencent(
                &conf,
                "GetFaceIdResult",
                json!({"FaceIdToken":id,"IsNeedVideo":false,"IsNeedBestFrame":false}),
            )?,
        },
        _ => return Err(invalid()),
    };
    let body = data(provider, send(req).await?)?;
    if let Some(key) = credential {
        for field in ["auth_url", "authurl", "verify_id", "RequestId"] {
            if let Some(value) = body[field].as_str() {
                let decoded = percent_encoding::percent_decode_str(value).decode_utf8_lossy();
                if decoded.contains(key.as_str()) {
                    return Err(upstream());
                }
            }
        }
    }
    Ok(body)
}

pub struct Started {
    pub token: Option<String>,
    pub url: Option<String>,
    pub request_id: Option<String>,
}

pub async fn start(
    provider: &str,
    raw: &str,
    user: i64,
    name: &str,
    card: &str,
    meta: Option<&str>,
) -> AppResult<Started> {
    if provider == "MANUAL" {
        return Ok(Started {
            token: None,
            url: None,
            request_id: None,
        });
    }
    let data = call(
        provider,
        raw,
        Operation::Start {
            name,
            card,
            user,
            meta,
        },
    )
    .await?;
    let tc = provider == "TENCENT_FACEID";
    let token = data[if tc { "FaceIdToken" } else { "verify_id" }]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 2048)
        .ok_or_else(upstream)?;
    let url = if tc {
        None
    } else {
        let text = data["auth_url"]
            .as_str()
            .or_else(|| data["authurl"].as_str())
            .ok_or_else(upstream)?;
        let url = Url::parse(text).map_err(|_| upstream())?;
        if !matches!(url.scheme(), "https" | "alipays" | "alipay")
            || url.password().is_some()
            || !url.username().is_empty()
            || url.query_pairs().any(|(k, _)| {
                matches!(
                    k.to_ascii_lowercase().as_str(),
                    "apikey" | "api_key" | "cert_no" | "id_card"
                )
            })
            || text.len() > 8192
            || text.chars().any(char::is_control)
        {
            return Err(upstream());
        }
        Some(text.into())
    };
    Ok(Started {
        token: Some(token.into()),
        url,
        request_id: data["RequestId"].as_str().map(String::from),
    })
}

fn status(provider: &str, data: &Value) -> i32 {
    match provider {
        "WHITEYUN_ALIPAY" => match data["status"].as_str() {
            Some("PASSED") => 1,
            Some("REJECTED") => 2,
            _ => 0,
        },
        "HUANYING" if data["code"] == 0 || data["code"] == "0" => 1,
        "HUANYING" if data["code"] == 1 || data["code"] == "1" => 2,
        "TENCENT_FACEID" if data["Result"] == 0 || data["Result"] == "0" => 1,
        "TENCENT_FACEID"
            if data["Result"].as_i64().is_some()
                || data["Result"].as_str().is_some_and(|s| !s.is_empty()) =>
        {
            2
        }
        _ => 0,
    }
}

pub async fn query(provider: &str, raw: &str, token: &str) -> AppResult<(i32, Option<String>)> {
    let data = call(provider, raw, Operation::Query(token)).await?;
    if data["verify_id"]
        .as_str()
        .or_else(|| data["FaceIdToken"].as_str())
        .is_some_and(|id| id != token)
    {
        return Err(upstream());
    }
    Ok((
        status(provider, &data),
        data["RequestId"].as_str().map(String::from),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn credentials_are_scoped_to_the_provider() {
        let c = json!({"apikey":"env:TENCENT_SECRET_KEY"});
        assert!(secret(&c, &["apikey"], "HY_REALNAME_APIKEY").is_err());
    }

    #[test]
    fn response_status_requires_provider_success() {
        assert!(
            data(
                "WHITEYUN_ALIPAY",
                json!({"result":"INVALID","data":{"status":"PASSED"}})
            )
            .is_err()
        );
        assert!(
            data(
                "TENCENT_FACEID",
                json!({"Response":{"Error":{},"Result":0}})
            )
            .is_err()
        );
        assert!(data("HUANYING", json!({"code":500,"data":{"code":"0"}})).is_err());
        assert_eq!(status("TENCENT_FACEID", &json!({"Result":0})), 1);
        assert_eq!(status("HUANYING", &json!({"code":"1"})), 2);
        assert_eq!(status("WHITEYUN_ALIPAY", &json!({"status":"PASSED"})), 1);
        assert_eq!(status("WHITEYUN_ALIPAY", &json!({})), 0);
        assert_eq!(status("HUANYING", &json!({"code":false})), 0);
    }
}
