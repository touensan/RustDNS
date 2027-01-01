use super::*;

pub(super) fn signature(uid: &str, timestamp: &str, secret: &str) -> String {
    digest(&format!("{uid}{timestamp}{secret}"))
}

pub(super) fn line(req: &AggregateDnsRecordReq) -> String {
    let code = req.provider_code.as_deref().unwrap_or("").to_ascii_lowercase();
    if req.record_line.eq_ignore_ascii_case("default")
        && (code == "cf" || code.contains("cloudflare") || code.contains("dnspod")) {
        "0".into()
    } else {
        req.record_line.clone()
    }
}

fn domain(v: &Value) -> AppResult<AggregateDnsDomain> {
    Ok(AggregateDnsDomain {
        id: text(v, &["id","domain_id","domainId"]).ok_or_else(invalid_response)?,
        name: text(v, &["name","domain","domain_name","domainName"]).ok_or_else(invalid_response)?,
        provider_code: text(v, &["provider_code","providerCode","provider","dns","type"]).unwrap_or_default(),
        provider_type: text(v, &["provider_type","providerType","dns_type"]),
        raw: v.clone(),
    })
}

fn record_id(v: &Value) -> Option<String> {
    text(v, &["record_id","recordId","RecordId","recordid","id"])
}

fn record(v: &Value) -> AppResult<AggregateDnsRecord> {
    Ok(AggregateDnsRecord {
        record_id: record_id(v).ok_or_else(invalid_response)?,
        name: text(v, &["name","Name","sub_domain","subdomain","host","rr","RR"]).ok_or_else(invalid_response)?,
        record_type: text(v, &["type","record_type","recordType","Type"]).ok_or_else(invalid_response)?,
        line: text(v, &["line","record_line","recordLine","Line"]).unwrap_or_else(|| "default".into()),
        value: text(v, &["value","record_value","recordValue","Value"]).ok_or_else(invalid_response)?,
        ttl: text(v, &["ttl","TTL"]).and_then(|n| n.parse().ok()),
        status: text(v, &["status","Status"]),
        raw: v.clone(),
    })
}

fn page(offset: usize, limit: usize) -> BTreeMap<String,String> {
    BTreeMap::from([("offset".into(), offset.to_string()), ("limit".into(), limit.to_string())])
}

#[derive(Clone)]
pub struct HttpAggregateDnsClient {
    pub(super) config: Arc<dyn IntegrationConfigSource>,
}

impl HttpAggregateDnsClient {
    pub fn new(config: Arc<dyn IntegrationConfigSource>) -> AppResult<Self> {
        Ok(Self { config })
    }

    async fn prepare(
        &self,
        path: &'static str,
        id: Option<&str>,
        mut form: BTreeMap<String, String>,
    ) -> AppResult<(reqwest::Client, reqwest::Request)> {
        let cfg = self.config.aggregate_dns_config().await?;
        if !cfg.is_ready() || self.config.external_calls_paused().await? { return Err(unavailable()) }
        let mut url = base_url(&cfg.base_url)?;
        {
            let mut segments = url.path_segments_mut().map_err(|_| unavailable())?;
            segments.pop_if_empty().extend(path.split('/'));
            if let Some(id) = id {
                if id.is_empty() || matches!(id, "." | "..") || id.contains(['/', '\\']) || id.chars().any(char::is_control) {
                    return Err(AppError::BadRequest("域名编号无效".into()));
                }
                segments.push(id);
            }
        }
        let http = client(cfg.connect_timeout_secs, cfg.read_timeout_secs)?;
        let now = chrono::Utc::now().timestamp().to_string();
        form.insert("uid".into(), cfg.uid.clone());
        form.insert("sign".into(), signature(&cfg.uid, &now, &cfg.secret_key));
        form.insert("timestamp".into(), now);
        let request = http.post(url).form(&form).build().map_err(transport)?;
        Ok((http, request))
    }

    async fn execute(&self, http: &reqwest::Client, request: reqwest::Request) -> Result<Value, reqwest::Error> {
        http.execute(request).await?.error_for_status()?.json::<Value>().await
    }

    fn parse_business(v: Value) -> AppResult<Value> {
        if let Some(code) = text(&v, &["code"]) && code != "0" {
            return Err(AppError::ServiceUnavailable("聚合 DNS 请求失败".into()));
        }
        Ok(v)
    }

    async fn post(&self, path: &'static str, id: Option<&str>, form: BTreeMap<String,String>) -> AppResult<Value> {
        let mut retry = matches!(path, "api/domain" | "api/record/data");
        loop {
            let (http, request) = self.prepare(path, id, form.clone()).await?;
            match self.execute(&http, request).await {
                Err(e) if retry && e.is_timeout() => retry = false,
                Err(e) => return Err(transport(e)),
                Ok(v) => return Self::parse_business(v),
            }
        }
    }

    fn write_form(req: &AggregateDnsRecordReq, update: bool) -> AppResult<(&'static str, BTreeMap<String, String>)> {
        let mut form = BTreeMap::from([
            ("name".into(), req.host_record.clone()), ("type".into(), req.record_type.clone()),
            ("line".into(), line(req)), ("value".into(), req.record_value.clone()),
        ]);
        if let Some(ttl) = req.ttl { form.insert("ttl".into(), ttl.to_string()); }
        if let Some(s) = &req.status { form.insert("status".into(), s.clone()); }
        let path = if update {
            let id = req.record_id.as_ref().filter(|s| !s.is_empty())
                .ok_or_else(|| AppError::BadRequest("缺少上游记录编号".into()))?;
            form.insert("recordid".into(), id.clone());
            "api/record/update"
        } else { "api/record/add" };
        Ok((path, form))
    }

    fn write_result(raw: Value) -> AggregateDnsWriteResult {
        let record_id = record_id(&raw["data"]).or_else(|| record_id(&raw))
            .or_else(|| text(&raw, &["data"]));
        AggregateDnsWriteResult { record_id, raw }
    }

    async fn write(&self, req: &AggregateDnsRecordReq, update: bool) -> AppResult<AggregateDnsWriteResult> {
        if req.domain_id.starts_with("php:"){return self.php_write(req,update,None).await;}
        if req.domain_id.starts_with("rd:"){return self.native_write(req,update,None).await;}
        let (path, form) = Self::write_form(req, update)?;
        let raw = self.post(path, Some(&req.domain_id), form).await?;
        Ok(Self::write_result(raw))
    }
}

pub(super) fn record_page(v: &Value) -> AppResult<AggregateDnsListPage> {
    let items = rows(v)?;
    let totals: Vec<usize> = [&v["total"], &v["count"], &v["data"]["total"], &v["data"]["count"]]
        .into_iter().filter(|value| !value.is_null()).map(|value| match value {
            Value::String(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => s.parse::<usize>().ok(),
            _ => value.as_u64().and_then(|n| usize::try_from(n).ok()),
        }).collect::<Option<Vec<_>>>().unwrap_or_default();
    let total = totals.first().copied().filter(|first| totals.iter().all(|n| n == first));
    Ok(AggregateDnsListPage {
        total_known: total.is_some(),
        total: total.unwrap_or(items.len()),
        rows: items.iter().map(record).collect::<AppResult<_>>()?,
    })
}

#[async_trait]
impl AggregateDnsClient for HttpAggregateDnsClient {
    async fn certificates_for_zone(&self, zone:&str, offset:usize)->AppResult<Vec<Value>> { self.certificates(zone,offset).await }
    async fn config_status(&self) -> AdapterConfigStatus {
        let Ok(c) = self.config.aggregate_dns_config().await else { return config_failure("aggregateDns") };
        status("aggregateDns", c.enabled, c.is_ready(), &c.base_url)
    }

    async fn list_domains(&self, offset: usize, limit: usize, extra: &BTreeMap<String,String>) -> AppResult<Vec<AggregateDnsDomain>> {
        if let Some(p)=extra.get("provider"){if let Some(provider)=p.strip_prefix("php:"){return self.php_domains(provider,offset,limit,None).await;} return self.native_domains(p,offset,limit).await;}
        let mut form = extra.clone();
        form.extend(page(offset, limit));
        let v = self.post("api/domain", None, form).await?;
        rows(&v)?.iter().map(domain).collect()
    }

    async fn get_domain(&self, domain_id: &str) -> AppResult<Option<AggregateDnsDomain>> {
        if domain_id.starts_with("php:"){return self.php_zone(domain_id).await;}
        if domain_id.starts_with("rd:"){return self.native_zone(domain_id).await.map(Some);}
        let v = self.post("api/domain", Some(domain_id), BTreeMap::new()).await?;
        match v.get("data") {
            Some(Value::Null) => Ok(None),
            Some(data) if data.is_array() => data[0].as_object().map(|_| domain(&data[0])).transpose(),
            Some(data) => domain(data).map(Some),
            None => domain(&v).map(Some),
        }
    }

    async fn list_records(&self, domain_id: &str, subdomain: Option<&str>, offset: usize, limit: usize) -> AppResult<AggregateDnsListPage> {
        if domain_id.starts_with("php:"){return self.php_records(domain_id,subdomain,offset,limit).await;}
        if domain_id.starts_with("rd:"){return self.native_records(domain_id,subdomain,offset,limit).await;}
        let mut form = page(offset, limit);
        if let Some(name) = subdomain { form.insert("subdomain".into(), name.into()); }
        let v = self.post("api/record/data", Some(domain_id), form).await?;
        record_page(&v)
    }

    async fn create_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult> {
        self.write(req, false).await
    }

    async fn create_record_fenced(
        &self,
        req: &AggregateDnsRecordReq,
        before_send: BeforeSendHook<'_>,
    ) -> AppResult<AggregateDnsWriteResult> {
        if req.domain_id.starts_with("php:"){return self.php_write(req,false,Some(before_send)).await;}
        if req.domain_id.starts_with("rd:"){return self.native_write(req,false,Some(before_send)).await;}
        let (path, form) = Self::write_form(req, false)?;
        let (http, request) = self.prepare(path, Some(&req.domain_id), form).await?;
        before_send().await?;
        let raw = self.execute(&http, request).await.map_err(transport)?;
        Ok(Self::write_result(Self::parse_business(raw)?))
    }

    async fn update_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult> {
        self.write(req, true).await
    }

    async fn update_record_status(&self, domain_id: &str, record_id: &str, status: &str) -> AppResult<Value> {
        if domain_id.starts_with("php:"){return self.php_change(domain_id,record_id,Some(status)).await;}
        if domain_id.starts_with("rd:"){return self.native_change(domain_id,record_id,Some(status)).await;}
        self.post("api/record/status", Some(domain_id), BTreeMap::from([
            ("recordid".into(), record_id.into()), ("status".into(), status.into()),
        ])).await
    }

    async fn delete_record(&self, domain_id: &str, record_id: &str) -> AppResult<Value> {
        if domain_id.starts_with("php:"){return self.php_change(domain_id,record_id,None).await;}
        if domain_id.starts_with("rd:"){return self.native_change(domain_id,record_id,None).await;}
        self.post("api/record/delete", Some(domain_id), BTreeMap::from([("recordid".into(), record_id.into())])).await
    }
}
