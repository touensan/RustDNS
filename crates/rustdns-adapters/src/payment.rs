//! Epay page submission and notification verification. Never derive the signing
//! algorithm or the callback origin from unauthenticated request headers.
use base64::{Engine, engine::general_purpose::STANDARD};
use md5::{Digest, Md5};
use rsa::{
    RsaPrivateKey, RsaPublicKey,
    pkcs1::{DecodeRsaPrivateKey, DecodeRsaPublicKey},
    pkcs1v15::{Signature, SigningKey, VerifyingKey},
    pkcs8::{DecodePrivateKey, DecodePublicKey},
    rand_core::OsRng,
    signature::{RandomizedSigner, SignatureEncoding, Verifier},
    traits::PublicKeyParts,
};
use rustdns_core::{AppError, AppResult};
use sha2::Sha256;
use std::collections::BTreeMap;
use subtle::ConstantTimeEq;
use url::Url;

pub type Fields = BTreeMap<String, String>;

fn invalid() -> AppError {
    AppError::BadRequest("支付通道配置或签名无效".into())
}

fn required<'a>(fields: &'a Fields, key: &str) -> AppResult<&'a str> {
    fields
        .get(key)
        .map(String::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(invalid)
}

fn canonical(fields: &Fields) -> AppResult<String> {
    let mut parts = Vec::new();
    for (key, value) in fields {
        if key.is_empty() || value.is_empty() || matches!(key.as_str(), "sign" | "sign_type") {
            continue;
        }
        // Epay signs decoded values without escaping, so an embedded separator
        // would make two different parameter sets indistinguishable.
        if !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || value.contains('&')
            || value.chars().any(char::is_control)
        {
            return Err(invalid());
        }
        parts.push(format!("{key}={value}"));
    }
    Ok(parts.join("&"))
}

fn v1_digest(message: &str, config: &Fields) -> AppResult<[u8; 16]> {
    Ok(Md5::new()
        .chain_update(message)
        .chain_update(required(config, "epay.v1Key")?)
        .finalize()
        .into())
}

fn der(text: &str) -> AppResult<Vec<u8>> {
    let text = text
        .lines()
        .filter(|line| !line.trim().starts_with("-----"))
        .flat_map(str::split_whitespace)
        .collect::<String>();
    STANDARD.decode(text).map_err(|_| invalid())
}

fn platform_key(config: &Fields) -> AppResult<VerifyingKey<Sha256>> {
    let bytes = der(required(config, "epay.v2PlatformPublicKey")?)?;
    let key = RsaPublicKey::from_public_key_der(&bytes)
        .or_else(|_| RsaPublicKey::from_pkcs1_der(&bytes))
        .map_err(|_| invalid())?;
    if !(2048..=4096).contains(&key.n().bits()) {
        return Err(invalid());
    }
    Ok(VerifyingKey::new(key))
}

fn endpoint(value: &str) -> AppResult<Url> {
    let url = Url::parse(value).map_err(|_| invalid())?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || (local && url.scheme() == "http"))
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    Ok(url)
}

fn callback_url(config: &Fields, action: &str) -> AppResult<String> {
    let key = if action == "notify" {
        "epay.notifyUrl"
    } else {
        "epay.returnUrl"
    };
    let value = config
        .get(key)
        .filter(|s| !s.is_empty())
        .or_else(|| config.get("epay.notifyUrl").filter(|s| !s.is_empty()))
        .or_else(|| config.get("epay.notifyUrlHint"))
        .ok_or_else(invalid)?;
    let mut url = endpoint(value)?;
    url.set_path(&format!("/prod-api/dnsr1/payment/{action}/epay"));
    Ok(url.into())
}

pub struct Submission<'a> {
    pub order_no: &'a str,
    pub method: &'a str,
    pub subject: &'a str,
    pub money: String,
    pub user_id: i64,
    pub device: &'a str,
    pub ip: &'a str,
}

pub fn submit(config: &Fields, request: Submission<'_>) -> AppResult<String> {
    let mode = config.get("epay.mode").map_or("V1", String::as_str);
    let mut fields = Fields::from([
        ("pid".into(), required(config, "epay.pid")?.to_owned()),
        ("type".into(), request.method.to_owned()),
        ("out_trade_no".into(), request.order_no.to_owned()),
        ("name".into(), request.subject.to_owned()),
        ("notify_url".into(), callback_url(config, "notify")?),
        ("return_url".into(), callback_url(config, "return")?),
        ("param".into(), request.user_id.to_string()),
        ("money".into(), request.money),
    ]);
    let (api, signature, kind) = match mode {
        "V1" => {
            if !request.ip.is_empty() {
                fields.insert("clientip".into(), request.ip.to_string());
            }
            fields.insert("device".into(), request.device.to_owned());
            let base = required(config, "epay.apiUrl")?.trim_end_matches('/');
            let api = if base.ends_with("/submit.php") {
                base.to_owned()
            } else {
                format!("{base}/submit.php")
            };
            (
                api,
                hex::encode(v1_digest(&canonical(&fields)?, config)?),
                "MD5",
            )
        }
        "V2" => {
            // Validate both halves of the integration before issuing an order.
            platform_key(config)?;
            let bytes = der(required(config, "epay.v2MerchantPrivateKey")?)?;
            let key = RsaPrivateKey::from_pkcs8_der(&bytes)
                .or_else(|_| RsaPrivateKey::from_pkcs1_der(&bytes))
                .map_err(|_| invalid())?;
            if !(2048..=4096).contains(&key.n().bits()) {
                return Err(invalid());
            }
            let api = match config.get("epay.v2ApiUrl").filter(|s| !s.is_empty()) {
                Some(endpoint) => endpoint.clone(),
                None => format!(
                    "{}/api/pay/submit",
                    required(config, "epay.apiUrl")?.trim_end_matches('/')
                ),
            };
            fields.insert(
                "timestamp".into(),
                chrono::Utc::now().timestamp().to_string(),
            );
            let signature = SigningKey::<Sha256>::new(key)
                .try_sign_with_rng(&mut OsRng, canonical(&fields)?.as_bytes())
                .map_err(|_| invalid())?;
            (api, STANDARD.encode(signature.to_bytes()), "RSA")
        }
        _ => return Err(invalid()),
    };
    fields.insert("sign".into(), signature);
    fields.insert("sign_type".into(), kind.into());
    let mut url = endpoint(&api)?;
    url.query_pairs_mut().extend_pairs(&fields);
    Ok(url.into())
}

pub fn verify(config: &Fields, fields: &Fields, now: i64) -> AppResult<()> {
    let mode = config.get("epay.mode").map_or("V1", String::as_str);
    let expected = match mode {
        "V1" => "MD5",
        "V2" => "RSA",
        _ => return Err(invalid()),
    };
    if fields
        .get("sign_type")
        .is_some_and(|s| !s.eq_ignore_ascii_case(expected))
        || required(fields, "pid")? != required(config, "epay.pid")?
        || !matches!(
            required(fields, "trade_status")?
                .to_ascii_uppercase()
                .as_str(),
            "TRADE_SUCCESS" | "TRADE_FINISHED"
        )
    {
        return Err(invalid());
    }
    if mode == "V2" || fields.contains_key("timestamp") {
        let ts = required(fields, "timestamp")?
            .parse::<i64>()
            .map_err(|_| invalid())?;
        if now.abs_diff(ts) > 300 {
            return Err(invalid());
        }
    }
    let signature = required(fields, "sign")?;
    let message = canonical(fields)?;
    if mode == "V1" {
        let digest = v1_digest(&message, config)?;
        let bytes = hex::decode(signature).map_err(|_| invalid())?;
        if !bool::from(digest.as_slice().ct_eq(&bytes)) {
            return Err(invalid());
        }
        Ok(())
    } else {
        let bytes = STANDARD.decode(signature).map_err(|_| invalid())?;
        let sig = Signature::try_from(bytes.as_slice()).map_err(|_| invalid())?;
        platform_key(config)?
            .verify(message.as_bytes(), &sig)
            .map_err(|_| invalid())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_exact_values_and_algorithm_binding() {
        let config = Fields::from([
            ("epay.pid".into(), "17".into()),
            ("epay.v1Key".into(), "test".into()),
        ]);
        let mut fields = Fields::from([
            ("trade_status".into(), "TRADE_SUCCESS".into()),
            ("pid".into(), "17".into()),
            ("money".into(), "1.00".into()),
            ("name".into(), "".into()),
        ]);
        assert_eq!(
            canonical(&fields).unwrap(),
            "money=1.00&pid=17&trade_status=TRADE_SUCCESS"
        );
        let digest = Md5::digest(b"money=1.00&pid=17&trade_status=TRADE_SUCCESStest");
        fields.insert("sign".into(), hex::encode_upper(digest));
        assert!(verify(&config, &fields, 0).is_ok());
        fields.insert("sign_type".into(), "RSA".into());
        assert!(verify(&config, &fields, 0).is_err());
        fields.remove("sign_type");
        fields.insert("money".into(), "1".into());
        assert!(verify(&config, &fields, 0).is_err());
        fields.insert("name".into(), "x&money=2".into());
        assert!(canonical(&fields).is_err());
    }

    #[test]
    fn urls_cannot_supply_extra_parameters() {
        for url in [
            "https://example.org/?pid=2",
            "javascript:alert(1)",
            "https://a@b",
            "http://example.org",
        ] {
            assert!(endpoint(url).is_err());
        }
    }
}
