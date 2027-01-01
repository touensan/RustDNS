// Direct providers. Zone IDs are namespaced so legacy dnsmgr IDs keep their meaning.
use super::*;
use chrono::Utc;
use identity::tc_mac as mac;
use reqwest::{Method, RequestBuilder};
use serde_json::json;
use sha2::Sha256;

fn invalid() -> AppError {
    AppError::BadRequest("供应商不支持此操作或参数无效".into())
}
fn hash(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}
fn encode(s: &str) -> String {
    const SET: percent_encoding::AsciiSet = percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    percent_encoding::utf8_percent_encode(s, &SET).to_string()
}
fn zone(id: &str) -> AppResult<(&str, &str)> {
    let (p, z) = id
        .strip_prefix("rd:")
        .and_then(|v| v.split_once(':'))
        .ok_or_else(invalid)?;
    let valid = match p {
        "cf" => z.len() == 32 && z.bytes().all(|b| b.is_ascii_hexdigit()),
        "ali" | "tx" => {
            z.len() <= 248
                && z.split('.').all(|label| {
                    !label.is_empty()
                        && label
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
        }
        _ => false,
    };
    if !valid {
        return Err(invalid());
    }
    Ok((p, z))
}
fn domain(p: &str, v: &Value) -> AppResult<AggregateDnsDomain> {
    let name = text(v, &["DomainName", "Name", "Domain", "name"]).ok_or_else(invalid_response)?;
    let key = if p == "cf" {
        text(v, &["id"]).ok_or_else(invalid_response)?
    } else {
        name.clone()
    };
    let id = format!("rd:{p}:{key}");
    zone(&id)?;
    Ok(AggregateDnsDomain {
        id,
        name,
        provider_code: match p {
            "cf" => "cloudflare",
            "tx" => "dnspod",
            _ => "aliyun",
        }
        .into(),
        provider_type: None,
        raw: Value::Null,
    })
}
fn tc(
    http: &reqwest::Client,
    c: &AggregateDnsConfig,
    action: &str,
    body: &Value,
) -> AppResult<RequestBuilder> {
    let now = Utc::now();
    let date = now.format("%Y-%m-%d").to_string();
    let ts = now.timestamp();
    let body = body.to_string();
    let (service, version) = if action == "DescribeCertificates" {
        ("ssl", "2019-12-05")
    } else {
        ("dnspod", "2021-03-23")
    };
    let host = format!("{service}.tencentcloudapi.com");
    let ct = "application/json; charset=utf-8";
    let canonical = format!(
        "POST\n/\n\ncontent-type:{ct}\nhost:{host}\n\ncontent-type;host\n{}",
        hash(&body)
    );
    let scope = format!("{date}/{service}/tc3_request");
    let signing = format!("TC3-HMAC-SHA256\n{ts}\n{scope}\n{}", hash(&canonical));
    let dk = mac(format!("TC3{}", c.secret_key).as_bytes(), &date)?;
    let key = mac(&mac(&dk, service)?, "tc3_request")?;
    let sig = hex::encode(mac(&key, &signing)?);
    Ok(http.post(format!("https://{host}/")).header("Content-Type",ct)
        .header("X-TC-Action",action).header("X-TC-Timestamp",ts.to_string()).header("X-TC-Version",version)
        .header("Authorization",format!("TC3-HMAC-SHA256 Credential={}/{scope}, SignedHeaders=content-type;host, Signature={sig}",c.uid)).body(body))
}
fn ali(
    http: &reqwest::Client,
    c: &AggregateDnsConfig,
    action: &str,
    body: &Value,
) -> AppResult<RequestBuilder> {
    let now = Utc::now();
    let date = now.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let nonce = now.timestamp_nanos_opt().ok_or_else(invalid)?.to_string();
    let query = body
        .as_object()
        .ok_or_else(invalid)?
        .iter()
        .map(|(k, v)| {
            format!(
                "{k}={}",
                encode(
                    &v.as_str()
                        .map(String::from)
                        .unwrap_or_else(|| v.to_string())
                )
            )
        })
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join("&");
    let payload = hash("");
    let signed =
        "host;x-acs-action;x-acs-content-sha256;x-acs-date;x-acs-signature-nonce;x-acs-version";
    let canonical = format!(
        "POST\n/\n{query}\nhost:alidns.aliyuncs.com\nx-acs-action:{action}\nx-acs-content-sha256:{payload}\nx-acs-date:{date}\nx-acs-signature-nonce:{nonce}\nx-acs-version:2015-01-09\n\n{signed}\n{payload}"
    );
    let sig = hex::encode(mac(
        c.secret_key.as_bytes(),
        &format!("ACS3-HMAC-SHA256\n{}", hash(&canonical)),
    )?);
    Ok(http
        .post(format!("https://alidns.aliyuncs.com/?{query}"))
        .header("x-acs-action", action)
        .header("x-acs-content-sha256", payload)
        .header("x-acs-date", date)
        .header("x-acs-signature-nonce", nonce)
        .header("x-acs-version", "2015-01-09")
        .header(
            "Authorization",
            format!(
                "ACS3-HMAC-SHA256 Credential={},SignedHeaders={signed},Signature={sig}",
                c.uid
            ),
        ))
}
impl HttpAggregateDnsClient {
    async fn call(
        &self,
        p: &str,
        method: Method,
        action: &str,
        body: Value,
        hook: Option<BeforeSendHook<'_>>,
    ) -> AppResult<Value> {
        let c = self.config.zone_config(&format!("rd:{p}:")).await?;
        if !c.is_ready() {
            return Err(AppError::BadRequest(
                "请先在站点配置中保存供应商凭据".into(),
            ));
        }
        if self.config.external_calls_paused().await? {
            return Err(unavailable());
        }
        let http = client(c.connect_timeout_secs, c.read_timeout_secs)?;
        let builder = match p {
            "cf" => {
                let r = http
                    .request(
                        method.clone(),
                        format!("https://api.cloudflare.com/client/v4/zones{action}"),
                    )
                    .bearer_auth(&c.secret_key);
                if method == Method::GET {
                    r.query(&body)
                } else if method == Method::DELETE {
                    r
                } else {
                    r.json(&body)
                }
            }
            "tx" => tc(&http, &c, action, &body)?,
            "ali" => ali(&http, &c, action, &body)?,
            _ => return Err(invalid()),
        };
        let request = builder.build().map_err(transport)?;
        if let Some(f) = hook {
            f().await?;
        }
        let mut r = http
            .execute(request)
            .await
            .map_err(transport)?
            .error_for_status()
            .map_err(transport)?;
        let mut bytes = Vec::new();
        while let Some(chunk) = r.chunk().await.map_err(transport)? {
            if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
                return Err(invalid_response());
            }
            bytes.extend_from_slice(&chunk);
        }
        let mut v: Value = serde_json::from_slice(&bytes).map_err(|_| invalid_response())?;
        match p {
            "cf" if v["success"] == true => Ok(v),
            "tx" if action == "DescribeRecordList"
                && v["Response"]["Error"]["Code"] == "ResourceNotFound.NoDataOfRecord" =>
            {
                Ok(json!({"RecordList":[],"RecordCountInfo":{"TotalCount":0}}))
            }
            "tx" if v["Response"]["RequestId"].is_string() && v["Response"]["Error"].is_null() => {
                Ok(v["Response"].take())
            }
            "ali" if v["RequestId"].is_string() && v["Code"].is_null() => Ok(v),
            _ => Err(unavailable()),
        }
    }
    pub(super) async fn native_domains(
        &self,
        p: &str,
        offset: usize,
        limit: usize,
    ) -> AppResult<Vec<AggregateDnsDomain>> {
        if limit == 0 || limit > 50 || offset % limit != 0 {
            return Err(invalid());
        }
        let page = offset / limit + 1;
        let (action, args, path) = match p {
            "cf" => ("", json!({"page":page,"per_page":limit}), "/result"),
            "ali" => (
                "DescribeDomains",
                json!({"PageNumber":page,"PageSize":limit}),
                "/Domains/Domain",
            ),
            "tx" => (
                "DescribeDomainList",
                json!({"Offset":offset,"Limit":limit}),
                "/DomainList",
            ),
            _ => return Err(invalid()),
        };
        let v = self.call(p, Method::GET, action, args, None).await?;
        v.pointer(path)
            .and_then(Value::as_array)
            .ok_or_else(invalid_response)?
            .iter()
            .map(|x| domain(p, x))
            .collect()
    }
    pub(super) async fn native_zone(&self, id: &str) -> AppResult<AggregateDnsDomain> {
        let (p, z) = zone(id)?;
        let (action, args, path) = match p {
            "cf" => (format!("/{z}"), json!({}), "/result"),
            "ali" => ("DescribeDomainInfo".into(), json!({"DomainName":z}), ""),
            _ => ("DescribeDomain".into(), json!({"Domain":z}), "/DomainInfo"),
        };
        let v = self.call(p, Method::GET, &action, args, None).await?;
        let d = domain(p, v.pointer(path).ok_or_else(invalid_response)?)?;
        if !d.id.eq_ignore_ascii_case(id) {
            return Err(invalid_response());
        }
        Ok(d)
    }
    pub(super) async fn native_records(
        &self,
        id: &str,
        host: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> AppResult<AggregateDnsListPage> {
        let (p, z) = zone(id)?;
        if limit == 0 || limit > 100 || offset % limit != 0 {
            return Err(invalid());
        }
        let page = offset / limit + 1;
        let name = if p == "cf" {
            self.native_zone(id).await?.name
        } else {
            z.into()
        };
        let (action, mut args, key, path, count) = match p {
            "cf" => (
                format!("/{z}/dns_records"),
                json!({"page":page,"per_page":limit}),
                "name",
                "/result",
                "/result_info/total_count",
            ),
            "ali" => (
                "DescribeDomainRecords".into(),
                json!({"DomainName":z,"PageNumber":page,"PageSize":limit,"SearchMode":"EXACT"}),
                "RRKeyWord",
                "/DomainRecords/Record",
                "/TotalCount",
            ),
            _ => (
                "DescribeRecordList".into(),
                json!({"Domain":z,"Offset":offset,"Limit":limit}),
                "Subdomain",
                "/RecordList",
                "/RecordCountInfo/TotalCount",
            ),
        };
        if let Some(h) = host {
            args[key] = json!(if p == "cf" {
                format!("{h}.{name}")
            } else {
                h.to_string()
            });
        }
        let v = self.call(p, Method::GET, &action, args, None).await?;
        let total = v
            .pointer(count)
            .and_then(Value::as_u64)
            .ok_or_else(invalid_response)? as usize;
        let mut rows = Vec::new();
        for r in v
            .pointer(path)
            .and_then(Value::as_array)
            .ok_or_else(invalid_response)?
        {
            let mut rr = text(r, &["RR", "Name", "name"]).ok_or_else(invalid_response)?;
            if p == "cf" {
                rr = rr
                    .strip_suffix(&format!(".{name}"))
                    .unwrap_or("@")
                    .to_owned();
            }
            let line = text(r, &["Line"]).unwrap_or_default();
            rows.push(AggregateDnsRecord {
                record_id: text(r, &["RecordId", "id"]).ok_or_else(invalid_response)?,
                name: rr,
                record_type: text(r, &["Type", "type"]).ok_or_else(invalid_response)?,
                value: text(r, &["Value", "content"]).ok_or_else(invalid_response)?,
                ttl: text(r, &["TTL", "ttl"]).and_then(|s| s.parse().ok()),
                line: if line.is_empty() || line == "默认" {
                    "default".into()
                } else {
                    line
                },
                status: Some(
                    if matches!(r["Status"].as_str(), Some("DISABLE" | "DISABLED")) {
                        "0"
                    } else {
                        "1"
                    }
                    .into(),
                ),
                raw: Value::Null,
            });
        }
        Ok(AggregateDnsListPage {
            total_known: true,
            total,
            rows,
        })
    }
    async fn check_id(&self, p: &str, z: &str, rid: &str) -> AppResult<()> {
        if p == "cf" {
            zone(&format!("rd:cf:{rid}"))?;
        } else if rid.is_empty() || !rid.bytes().all(|b| b.is_ascii_digit()) {
            return Err(invalid());
        }
        if p == "ali" {
            let v = self
                .call(
                    p,
                    Method::GET,
                    "DescribeDomainRecordInfo",
                    json!({"RecordId":rid}),
                    None,
                )
                .await?;
            if !v["DomainName"]
                .as_str()
                .is_some_and(|s| s.eq_ignore_ascii_case(z))
            {
                return Err(invalid());
            }
        }
        Ok(())
    }
    pub(super) async fn native_write(
        &self,
        r: &AggregateDnsRecordReq,
        update: bool,
        hook: Option<BeforeSendHook<'_>>,
    ) -> AppResult<AggregateDnsWriteResult> {
        let (p, z) = zone(&r.domain_id)?;
        if !matches!(
            r.record_type.as_str(),
            "A" | "AAAA" | "CNAME" | "TXT" | "MX"
        ) || (!update && r.status.as_deref() == Some("0"))
        {
            return Err(invalid());
        }
        let rid = r.record_id.as_deref().unwrap_or_default();
        if update {
            self.check_id(p, z, rid).await?;
        }
        let default = matches!(r.record_line.as_str(), "default" | "默认" | "0");
        let (method, action, mut args) = match p {
            "cf" => {
                if !default {
                    return Err(invalid());
                }
                let name = self.native_zone(&r.domain_id).await?.name;
                let data = json!({"name":format!("{}.{name}",r.host_record),"type":r.record_type,"content":r.record_value,"ttl":r.ttl.unwrap_or(1)});
                if update {
                    (Method::PATCH, format!("/{z}/dns_records/{rid}"), data)
                } else {
                    (Method::POST, format!("/{z}/dns_records"), data)
                }
            }
            "ali" => {
                let mut data = json!({"RR":r.host_record,"Type":r.record_type,"Value":r.record_value,"TTL":r.ttl.unwrap_or(600),"Line":if default{"default"}else{&r.record_line}});
                if update {
                    data["RecordId"] = json!(rid);
                    (Method::POST, "UpdateDomainRecord".into(), data)
                } else {
                    data["DomainName"] = json!(z);
                    (Method::POST, "AddDomainRecord".into(), data)
                }
            }
            _ => {
                let mut data = json!({"Domain":z,"SubDomain":r.host_record,"RecordType":r.record_type,"Value":r.record_value,"TTL":r.ttl.unwrap_or(600),"RecordLine":if default{"默认"}else{&r.record_line}});
                if update {
                    data["RecordId"] = json!(rid.parse::<u64>().map_err(|_| invalid())?);
                    (Method::POST, "ModifyRecord".into(), data)
                } else {
                    (Method::POST, "CreateRecord".into(), data)
                }
            }
        };
        if r.record_type == "MX" {
            args[match p {
                "cf" => "priority",
                "ali" => "Priority",
                _ => "MX",
            }] = json!(10);
        }
        let v = self.call(p, method, &action, args, hook).await?;
        let record_id = text(
            if p == "cf" { &v["result"] } else { &v },
            &["RecordId", "id"],
        )
        .or_else(|| update.then(|| rid.to_string()));
        Ok(AggregateDnsWriteResult {
            record_id,
            raw: Value::Null,
        })
    }
    pub(super) async fn native_change(
        &self,
        id: &str,
        rid: &str,
        status: Option<&str>,
    ) -> AppResult<Value> {
        let (p, z) = zone(id)?;
        self.check_id(p, z, rid).await?;
        let enabled = match status {
            Some("1") => true,
            Some("0") | None => false,
            _ => return Err(invalid()),
        };
        let (method, action, args) = match (p, status) {
            ("cf", Some(_)) => {
                return Err(AppError::BadRequest(
                    "Cloudflare 不支持暂停解析，请在供应商核实记录状态".into(),
                ));
            }
            ("cf", None) => (Method::DELETE, format!("/{z}/dns_records/{rid}"), json!({})),
            ("ali", Some(_)) => (
                Method::POST,
                "SetDomainRecordStatus".into(),
                json!({"RecordId":rid,"Status":if enabled{"Enable"}else{"Disable"}}),
            ),
            ("ali", None) => (
                Method::POST,
                "DeleteDomainRecord".into(),
                json!({"RecordId":rid}),
            ),
            _ => {
                let mut data =
                    json!({"Domain":z,"RecordId":rid.parse::<u64>().map_err(|_|invalid())?});
                if status.is_some() {
                    data["Status"] = json!(if enabled { "ENABLE" } else { "DISABLE" });
                    (Method::POST, "ModifyRecordStatus".into(), data)
                } else {
                    (Method::POST, "DeleteRecord".into(), data)
                }
            }
        };
        self.call(p, method, &action, args, None).await?;
        Ok(Value::Null)
    }
    pub(super) async fn certificates(&self, id: &str, offset: usize) -> AppResult<Vec<Value>> {
        let (p, z) = zone(id)?;
        let (action, args, path) = match p {
            "cf" => (
                format!("/{z}/ssl/certificate_packs"),
                json!({"status":"all"}),
                "/result",
            ),
            "tx" => (
                "DescribeCertificates".into(),
                json!({"SearchKey":z,"Offset":offset,"Limit":20}),
                "/Certificates",
            ),
            _ => return Err(invalid()),
        };
        let v = self.call(p, Method::GET, &action, args, None).await?;
        Ok(v.pointer(path).and_then(Value::as_array).ok_or_else(invalid_response)?.iter().map(|r|{
            let cert=&r["certificates"][0];
            json!({"domain":text(r,&["Domain"]).or_else(||text(cert,&["hosts"]).or_else(||r["hosts"][0].as_str().map(String::from))),
              "issuer":text(r,&["CertTypeName","certificate_authority"]).or_else(||text(cert,&["issuer"])),
              "expires":text(r,&["CertEndTime"]).or_else(||text(cert,&["expires_on"])),
              "status":text(r,&["StatusName","status","Status"])})
        }).collect())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_namespace() {
        for id in [
            "rd:cf:../zones",
            "rd:ali:foo/bar",
            "rd:tx:..",
            "rd:any:x",
            "rd:tx:x?key=1",
        ] {
            assert!(zone(id).is_err());
        }
        assert_eq!(
            domain("tx", &json!({"Name":"example.org"})).unwrap().id,
            "rd:tx:example.org"
        );
        assert_eq!(encode("a b+c=~"), "a%20b%2Bc%3D~");
    }
}
