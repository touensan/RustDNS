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
        "TENCENT_ID2" => Ok("TENCENT_ID2"),
        "ALIYUN_ID2" => Ok("ALIYUN_ID2"),
        "ALIYUN_FACE" => Ok("ALIYUN_FACE"),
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
    if ["apiKey=", "apikey=", "secretId=", "secretKey=", "accessKeyId="]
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
    let success = response.status().is_success();
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| upstream())? {
        if chunk.len() + bytes.len() > 128 * 1024 {
            return Err(upstream());
        }
        bytes.extend_from_slice(&chunk);
    }
    let body: Value = serde_json::from_slice(&bytes).map_err(|_| upstream())?;
    // Only the vendor's error code is safe to log. Messages may repeat the identity.
    let code = body["Response"]["Error"]["Code"].as_str().or_else(|| body["Code"].as_str());
    if let Some(code) = code.filter(|c| {
        *c != "200" && c.len() <= 80 && c.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    }) {
        tracing::warn!(code, "identity provider returned an error");
    }
    if !success {
        return Err(upstream());
    }
    Ok(body)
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
        .post(endpoint("RUSTDNS_REALNAME_TENCENT_URL", "https://faceid.tencentcloudapi.com/")?)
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

/// Unique per request. Signed requests use it as a nonce, so it need not be secret.
fn unique() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let seed = format!(
        "{}:{}:{}",
        std::process::id(),
        Utc::now().timestamp_nanos_opt().unwrap_or_default(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    hex::encode(&Sha256::digest(seed.as_bytes())[..16])
}

fn encode(fields: &[(&str, &str)]) -> String {
    use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
    const SET: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');
    let mut fields = fields.to_vec();
    fields.sort_unstable();
    fields
        .iter()
        .map(|(k, v)| format!("{}={}", utf8_percent_encode(k, SET), utf8_percent_encode(v, SET)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Alibaba Cloud V3 signature. Headers must be sorted by name.
fn acs3(id: &str, key: &str, query: &str, headers: &[(&str, &str)], digest: &str) -> AppResult<String> {
    let names = headers.iter().map(|h| h.0).collect::<Vec<_>>().join(";");
    let lines: String = headers.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
    let request = format!("POST\n/\n{query}\n{lines}\n{names}\n{digest}");
    let signing = format!(
        "ACS3-HMAC-SHA256\n{}",
        hex::encode(Sha256::digest(request.as_bytes()))
    );
    let signature = hex::encode(tc_mac(key.as_bytes(), &signing)?);
    Ok(format!(
        "ACS3-HMAC-SHA256 Credential={id},SignedHeaders={names},Signature={signature}"
    ))
}

fn aliyun(conf: &Value, action: &str, query: &[(&str, &str)], form: &[(&str, &str)]) -> AppResult<RequestBuilder> {
    let id = secret(conf, &["accessKeyId"], "ALIYUN_ACCESS_KEY_ID")?;
    let key = secret(conf, &["accessKeySecret"], "ALIYUN_ACCESS_KEY_SECRET")?;
    let (query, body) = (encode(query), encode(form));
    let digest = hex::encode(Sha256::digest(body.as_bytes()));
    let (date, nonce) = (Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(), unique());
    let headers = [
        ("content-type", "application/x-www-form-urlencoded"),
        ("host", "cloudauth.aliyuncs.com"),
        ("x-acs-action", action),
        ("x-acs-content-sha256", digest.as_str()),
        ("x-acs-date", date.as_str()),
        ("x-acs-signature-nonce", nonce.as_str()),
        ("x-acs-version", "2019-03-07"),
    ];
    let auth = acs3(&id, &key, &query, &headers, &digest)?;
    let mut url = endpoint("RUSTDNS_REALNAME_ALIYUN_URL", "https://cloudauth.aliyuncs.com/")?;
    url.set_query(Some(&query).filter(|q| !q.is_empty()).map(String::as_str));
    // An empty POST carries no length by default, which gateways may reject with 411.
    let mut request = client()?
        .post(url)
        .header("Authorization", auth)
        .header("Content-Length", body.len())
        .body(body);
    for (name, value) in headers.into_iter().filter(|h| h.0 != "host") {
        request = request.header(name, value);
    }
    Ok(request)
}

fn field<'a>(conf: &'a Value, name: &str) -> AppResult<&'a str> {
    conf[name].as_str().map(str::trim).filter(|s| !s.is_empty()).ok_or_else(invalid)
}

/// Report missing fields while saving, before a visitor runs into them.
pub fn validate(provider: &str, raw: &str) -> AppResult<()> {
    let required: &[&str] = match provider {
        "TENCENT_ID2" => &["secretId", "secretKey"],
        "TENCENT_FACEID" => &["secretId", "secretKey", "ruleId"],
        "ALIYUN_ID2" => &["accessKeyId", "accessKeySecret"],
        "ALIYUN_FACE" => &["accessKeyId", "accessKeySecret", "sceneId"],
        _ => return Ok(()),
    };
    let conf = credentials(raw)?;
    for name in required {
        field(&conf, name).map_err(|_| AppError::BadRequest(format!("接口授权缺少 {name}")))?;
    }
    Ok(())
}

enum Operation<'a> {
    Start {
        name: &'a str,
        card: &'a str,
        meta: Option<&'a str>,
        user: i64,
        back: Option<&'a str>,
    },
    Query(&'a str),
}

fn data(provider: &str, body: Value) -> AppResult<Value> {
    let value = match provider {
        "HUANYING" if body["code"] == 200 || body["code"] == "200" => &body["data"],
        "WHITEYUN_ALIPAY" if body["result"] == "VALID" => &body["data"],
        "TENCENT_ID2" | "TENCENT_FACEID" if body["Response"]["Error"].is_null() => &body["Response"],
        "ALIYUN_ID2" | "ALIYUN_FACE" if body["Code"] == "200" => &body["ResultObject"],
        // 403 and 424: the visitor has not finished the face check yet.
        "ALIYUN_FACE" if body["Code"] == "403" || body["Code"] == "424" => return Ok(json!({})),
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
        "TENCENT_ID2" => match op {
            Operation::Start { name, card, .. } => {
                tencent(&conf, "IdCardVerification", json!({"IdCard":card,"Name":name}))?
            }
            Operation::Query(_) => return Err(invalid()),
        },
        "ALIYUN_ID2" => match op {
            Operation::Start { name, card, .. } => aliyun(
                &conf,
                "Id2MetaVerify",
                &[],
                &[("ParamType", "normal"), ("IdentifyNum", card), ("UserName", name)],
            )?,
            Operation::Query(_) => return Err(invalid()),
        },
        // Hosted pages. GetFaceIdToken only serves native SDKs, a browser cannot use its token.
        "TENCENT_FACEID" => {
            let rule = field(&conf, "ruleId")?;
            match op {
                Operation::Start { name, card, user, back, .. } => {
                    let mut body = json!({"RuleId":rule,"IdCard":card,"Name":name,
                        "Extra":format!("rustdns:{user}:{}",Utc::now().timestamp_millis())});
                    if let Some(back) = back {
                        body["RedirectUrl"] = json!(back);
                    }
                    tencent(&conf, "DetectAuth", body)?
                }
                Operation::Query(id) => tencent(
                    &conf,
                    "GetDetectInfoEnhanced",
                    json!({"BizToken":id,"RuleId":rule,"InfoType":"1"}),
                )?,
            }
        }
        "ALIYUN_FACE" => {
            let scene = field(&conf, "sceneId")?;
            match op {
                Operation::Start { name, card, meta, back, .. } => {
                    let meta = meta.filter(|s| !s.is_empty()).ok_or_else(|| {
                        AppError::BadRequest("没有取到浏览器信息，请刷新页面后重试".into())
                    })?;
                    let back = back.ok_or_else(|| {
                        AppError::ServiceUnavailable("站点没有设置访问地址，请联系管理员".into())
                    })?;
                    aliyun(
                        &conf,
                        "InitFaceVerify",
                        &[
                            ("SceneId", scene),
                            ("OuterOrderNo", &unique()),
                            ("ProductCode", "ID_PRO"),
                            ("CertType", "IDENTITY_CARD"),
                            ("CertName", name),
                            ("CertNo", card),
                            ("MetaInfo", meta),
                            ("ReturnUrl", back),
                        ],
                        &[("Model", "MOVE_ACTION")],
                    )?
                }
                Operation::Query(id) => aliyun(
                    &conf,
                    "DescribeFaceVerify",
                    &[("SceneId", scene), ("CertifyId", id)],
                    &[],
                )?,
            }
        }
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
    /// Nonzero when the provider answers at once, without a page for the visitor.
    pub status: i32,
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
    back: Option<&str>,
) -> AppResult<Started> {
    if provider == "MANUAL" {
        return Ok(Started {
            status: 0,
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
            back,
        },
    )
    .await?;
    if matches!(provider, "TENCENT_ID2" | "ALIYUN_ID2") {
        let request_id = data["RequestId"].as_str().map(String::from);
        return Ok(Started {
            status: matched(provider, &data)?,
            token: Some(request_id.clone().unwrap_or_else(unique)),
            url: None,
            request_id,
        });
    }
    let (token, link) = match provider {
        "TENCENT_FACEID" => ("BizToken", "Url"),
        "ALIYUN_FACE" => ("CertifyId", "CertifyUrl"),
        _ => ("verify_id", "auth_url"),
    };
    let token = data[token]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 2048)
        .ok_or_else(upstream)?;
    let url = {
        let text = data[link]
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
        status: 0,
        token: Some(token.into()),
        url,
        request_id: data["RequestId"].as_str().map(String::from),
    })
}

/// Name and number comparison. Unusable input never becomes a rejection record.
fn matched(provider: &str, data: &Value) -> AppResult<i32> {
    let code = data[if provider == "TENCENT_ID2" { "Result" } else { "BizCode" }].as_str();
    match (provider, code) {
        ("TENCENT_ID2", Some("0")) | ("ALIYUN_ID2", Some("1")) => Ok(1),
        ("TENCENT_ID2", Some("-1")) | ("ALIYUN_ID2", Some("2")) => Ok(2),
        ("TENCENT_ID2", Some("-2" | "-3" | "-5")) | ("ALIYUN_ID2", Some("3")) => Err(
            AppError::BadRequest("没有查到这条身份信息，请核对姓名和身份证号".into()),
        ),
        ("TENCENT_ID2", Some("-7")) => Err(AppError::TooManyRequests(
            "今天的核验次数已用完，请明天再试".into(),
        )),
        _ => Err(upstream()),
    }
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
        "TENCENT_FACEID" => match data["Text"]["ErrCode"].as_i64() {
            Some(0) => 1,
            Some(_) => 2,
            None => 0,
        },
        "ALIYUN_FACE" if data["Passed"] == "T" => 1,
        "ALIYUN_FACE"
            if data["Passed"] == "F"
                && data["SubCode"].as_str().and_then(|s| s.parse::<u16>().ok()).is_some_and(|n| n > 200) =>
        {
            2
        }
        _ => 0,
    }
}

pub async fn query(provider: &str, raw: &str, token: &str) -> AppResult<(i32, Option<String>)> {
    if matches!(provider, "TENCENT_ID2" | "ALIYUN_ID2") {
        // Answered at submission. An interrupted one is simply submitted again.
        return Ok((0, None));
    }
    let data = call(provider, raw, Operation::Query(token)).await?;
    if data["verify_id"]
        .as_str()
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
                json!({"Response":{"Error":{},"Text":{"ErrCode":0}}})
            )
            .is_err()
        );
        assert!(data("HUANYING", json!({"code":500,"data":{"code":"0"}})).is_err());
        assert_eq!(status("TENCENT_FACEID", &json!({"Text":{"ErrCode":0}})), 1);
        assert_eq!(status("TENCENT_FACEID", &json!({"Text":{"ErrCode":1004}})), 2);
        assert_eq!(status("TENCENT_FACEID", &json!({"Text":{"ErrCode":null}})), 0);
        assert_eq!(status("TENCENT_FACEID", &json!({"Text":null})), 0);
        assert_eq!(status("ALIYUN_FACE", &json!({"Passed":"T","SubCode":"200"})), 1);
        assert_eq!(status("ALIYUN_FACE", &json!({"Passed":"F","SubCode":"204"})), 2);
        assert_eq!(status("ALIYUN_FACE", &json!({"Passed":"F"})), 0);
        assert_eq!(data("ALIYUN_FACE", json!({"Code":"424"})).unwrap(), json!({}));
        assert!(data("ALIYUN_ID2", json!({"Code":"412","ResultObject":{"BizCode":"1"}})).is_err());
        assert_eq!(status("HUANYING", &json!({"code":"1"})), 2);
        assert_eq!(status("WHITEYUN_ALIPAY", &json!({"status":"PASSED"})), 1);
        assert_eq!(status("WHITEYUN_ALIPAY", &json!({})), 0);
        assert_eq!(status("HUANYING", &json!({"code":false})), 0);
    }

    #[test]
    fn two_factor_answers() {
        for (provider, field, pass, reject, unknown) in
            [("TENCENT_ID2", "Result", "0", "-1", "-5"), ("ALIYUN_ID2", "BizCode", "1", "2", "3")]
        {
            assert_eq!(matched(provider, &json!({field:pass})).unwrap(), 1);
            assert_eq!(matched(provider, &json!({field:reject})).unwrap(), 2);
            assert!(matches!(matched(provider, &json!({field:unknown})), Err(AppError::BadRequest(_))));
            assert!(matches!(matched(provider, &json!({})), Err(AppError::ServiceUnavailable(_))));
        }
    }

    #[test]
    fn saving_requires_every_field() {
        assert!(validate("TENCENT_ID2", "secretId=a;secretKey=b").is_ok());
        assert!(validate("TENCENT_FACEID", "secretId=a;secretKey=b").is_err());
        assert!(validate("ALIYUN_FACE", r#"{"accessKeyId":"a","accessKeySecret":"b","sceneId":"1"}"#).is_ok());
        assert!(validate("ALIYUN_ID2", r#"{"accessKeyId":"a","accessKeySecret":" "}"#).is_err());
    }

    // Worked example from https://help.aliyun.com/zh/sdk/product-overview/v3-request-structure-and-signature
    #[test]
    fn aliyun_signature_matches_the_documented_example() {
        let digest = hex::encode(Sha256::digest(b""));
        let query = encode(&[
            ("RegionId", "cn-shanghai"),
            ("ImageId", "win2019_1809_x64_dtc_zh-cn_40G_alibase_20230811.vhd"),
        ]);
        let headers = [
            ("host", "ecs.cn-shanghai.aliyuncs.com"),
            ("x-acs-action", "RunInstances"),
            ("x-acs-content-sha256", digest.as_str()),
            ("x-acs-date", "2023-10-26T10:22:32Z"),
            ("x-acs-signature-nonce", "3156853299f313e23d1673dc12e1703d"),
            ("x-acs-version", "2014-05-26"),
        ];
        let auth = acs3("YourAccessKeyId", "YourAccessKeySecret", &query, &headers, &digest).unwrap();
        assert!(auth.ends_with("Signature=06563a9e1b43f5dfe96b81484da74bceab24a1d853912eee15083a6f0f3283c0"));
        assert_eq!(encode(&[("n", "张 三*~")]), "n=%E5%BC%A0%20%E4%B8%89%2A~");
    }
}
