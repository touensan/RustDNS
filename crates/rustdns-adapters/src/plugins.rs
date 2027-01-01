// Pinned CLI adapter. Pass request bytes through stdin only, never shell arguments or environment.
use super::*;
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as URL64},
};
use serde_json::json;
use std::{
    io::Write,
    os::unix::fs::DirBuilderExt,
    process::{Command, Stdio},
    sync::OnceLock,
};
const SOURCE: &str = include_str!(concat!(env!("OUT_DIR"), "/plugins.php"));
static CATALOG: OnceLock<Value> = OnceLock::new();
static LIMIT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);
fn missing() -> AppError {
    AppError::ServiceUnavailable(
        "请检查 PHP CLI 8.1+ 以及 curl、openssl、intl、mbstring、zip、DOM、SimpleXML 扩展".into(),
    )
}
fn bad() -> AppError {
    AppError::BadRequest("插件或参数无效".into())
}
struct Temp(std::path::PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn run(input: Value) -> AppResult<Value> {
    let php = [
        "/opt/rustdns-cli/php",
        "/usr/bin/php",
        "/www/server/php/84/bin/php",
        "/www/server/php/83/bin/php",
        "/www/server/php/82/bin/php",
        "/www/server/php/81/bin/php",
        "/usr/local/bin/php",
    ]
    .into_iter()
    .find(|p| std::path::Path::new(p).is_file())
    .ok_or_else(missing)?;
    let dir = std::env::temp_dir().join(format!(
        "rustdns-php-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .map_err(|_| missing())?;
    let temp = Temp(dir);
    let mut child=Command::new("/usr/bin/timeout").args(["-k","2","45",php,"-d","display_errors=0","-d","log_errors=0","-d","memory_limit=96M","-d","allow_url_fopen=0","-d","allow_url_include=0","-d","disable_functions=exec,system,passthru,shell_exec,popen,proc_open,pcntl_exec,putenv,dl,mail","-d"])
        .arg(format!("open_basedir={}",temp.0.display())).env_clear().env("TMPDIR",&temp.0).current_dir(&temp.0)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_|missing())?;
    let result = write!(
        child.stdin.take().ok_or_else(missing)?,
        "{SOURCE}\nnamespace {{rd_main('{}');}}",
        STANDARD.encode(input.to_string())
    );
    let output = child.wait_with_output().map_err(|_| missing())?;
    if result.is_err() || !output.status.success() || output.stdout.len() > 4 * 1024 * 1024 {
        return Err(missing());
    }
    let mut v: Value = serde_json::from_slice(&output.stdout).map_err(|_| missing())?;
    if v["ok"] != true {
        return Err(AppError::ServiceUnavailable(
            "插件调用未完成，请检查账号权限、HTTPS、扩展和供应商状态".into(),
        ));
    }
    Ok(v["data"].take())
}
pub async fn invoke(input: Value) -> AppResult<Value> {
    let permit = LIMIT.acquire().await.map_err(|_| unavailable())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        run(input)
    })
    .await
    .map_err(|_| unavailable())?
}
pub async fn catalog() -> AppResult<&'static Value> {
    if let Some(v) = CATALOG.get() {
        return Ok(v);
    }
    let v = invoke(json!({"action":"catalog"})).await?;
    for (family, n) in [("dns", 23), ("cert", 9)] {
        if v["plugins"][family].as_object().map(|m| m.len()) != Some(n) {
            return Err(missing());
        }
    }
    let _ = CATALOG.set(v);
    CATALOG.get().ok_or_else(missing)
}
pub async fn validate(family: &str, p: &str) -> AppResult<()> {
    if !catalog().await?["plugins"][family][p].is_object() {
        return Err(bad());
    }
    Ok(())
}
pub fn dns_provider(account: &str) -> AppResult<&str> {
    let (provider,id) = account.split_once('-').unwrap_or((account,""));
    if provider.is_empty() || !provider.bytes().all(|b| b.is_ascii_alphanumeric())
        || (account != provider && (id.len()!=32 || !id.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))) {
        return Err(bad());
    }
    Ok(provider)
}
pub fn zone_id(id: &str) -> AppResult<String> { Ok(split(id)?.2) }
fn split(id: &str) -> AppResult<(&str, &str, String)> {
    let mut it = id.splitn(4, ':');
    if it.next() != Some("php") {
        return Err(bad());
    }
    let p = it.next().ok_or_else(bad)?;
    let name = it.next().ok_or_else(bad)?;
    let zone = String::from_utf8(
        URL64
            .decode(it.next().ok_or_else(bad)?)
            .map_err(|_| bad())?,
    )
    .map_err(|_| bad())?;
    if name.is_empty() || zone.chars().any(char::is_control) {
        return Err(bad());
    }
    Ok((p, name, zone))
}
impl HttpAggregateDnsClient {
    async fn php_input(&self, p: &str, mut req: Value) -> AppResult<Value> {
        let provider = dns_provider(p)?;
        validate("dns", provider).await?;
        let c = self.config.zone_config(&format!("php:{p}:")).await?;
        if !c.is_ready() || self.config.external_calls_paused().await? {
            return Err(unavailable());
        }
        req["family"] = json!("dns");
        req["provider"] = json!(provider);
        req["config"] = serde_json::from_str(&c.secret_key).map_err(|_| bad())?;
        Ok(req)
    }
    pub(super) async fn php_domains(
        &self,
        p: &str,
        offset: usize,
        limit: usize,
        keyword: Option<&str>,
    ) -> AppResult<Vec<AggregateDnsDomain>> {
        if limit == 0 || offset % limit != 0 {
            return Err(bad());
        }
        let v = invoke(
            self.php_input(
                p,
                json!({"action":"domains","page":offset/limit+1,"limit":limit,"keyword":keyword}),
            )
            .await?,
        )
        .await?;
        let all=rows(&v)?;
        let slice=if all.len()>limit && keyword.is_none(){all.get(offset..all.len().min(offset+limit)).unwrap_or_default()}else{all};
        slice.iter()
            .map(|r| {
                let name = text(r, &["Domain"])
                    .ok_or_else(invalid_response)?
                    .trim_end_matches('.')
                    .to_ascii_lowercase();
                let zone = text(r, &["DomainId"]).unwrap_or_else(|| name.clone());
                Ok(AggregateDnsDomain {
                    id: format!("php:{p}:{name}:{}", URL64.encode(zone)),
                    name,
                    provider_code: p.into(),
                    provider_type: None,
                    raw: Value::Null,
                })
            })
            .collect()
    }
    pub(super) async fn php_zone(&self, id: &str) -> AppResult<Option<AggregateDnsDomain>> {
        let (p, name, _) = split(id)?;
        Ok(self
            .php_domains(p, 0, 100, Some(name))
            .await?
            .into_iter()
            .find(|r| r.id == id))
    }
    async fn php_request(
        &self,
        id: &str,
        mut req: Value,
        hook: Option<BeforeSendHook<'_>>,
    ) -> AppResult<Value> {
        let (p, name, zone) = split(id)?;
        req["domain"] = json!(name);
        req["zone"] = json!(zone);
        let input = self.php_input(p, req).await?;
        if let Some(f) = hook {
            f().await?;
        }
        invoke(input).await
    }
    pub(super) async fn php_records(
        &self,
        id: &str,
        host: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> AppResult<AggregateDnsListPage> {
        if limit == 0 || offset % limit != 0 {
            return Err(bad());
        }
        let mut v = self
            .php_request(
                id,
                json!({"action":"records","host":host,"page":offset/limit+1,"limit":limit}),
                None,
            )
            .await?;
        if let Some(list) = v["list"].as_array_mut() {
            for row in list {
                if let Some(line) = text(row, &["Line"]) {
                    row["line"] = json!(line);
                }
            }
        }
        aggregate::record_page(&v)
    }
    pub(super) async fn php_write(
        &self,
        r: &AggregateDnsRecordReq,
        update: bool,
        hook: Option<BeforeSendHook<'_>>,
    ) -> AppResult<AggregateDnsWriteResult> {
        if update && r.record_id.as_deref().unwrap_or("").is_empty() {
            return Err(bad());
        }
        let v=self.php_request(&r.domain_id,json!({"action":if update{"update"}else{"add"},"recordId":r.record_id,"host":r.host_record,"type":r.record_type,"value":r.record_value,"line":r.record_line,"ttl":r.ttl}),hook).await?;
        let record_id = if update {
            r.record_id.clone()
        } else {
            match v {
                Value::String(s) => Some(s),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            }
        };
        Ok(AggregateDnsWriteResult {
            record_id,
            raw: Value::Null,
        })
    }
    pub(super) async fn php_change(
        &self,
        id: &str,
        rid: &str,
        status: Option<&str>,
    ) -> AppResult<Value> {
        self.php_request(id,json!({"action":if status.is_some(){"status"}else{"delete"},"recordId":rid,"status":status}),None).await
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn separate_accounts() {
        for p in ["aliyun", "cloudflare-0123456789abcdef0123456789abcdef"] {
            let zone = format!("php:{p}:example.org:Nw");
            assert_eq!(super::split(&zone).unwrap().0,p);
            assert_eq!(super::dns_provider(p).unwrap(),p.split('-').next().unwrap());
        }
        for p in ["","cf-","cf:other","cf-123","cf.x"] {assert!(super::dns_provider(p).is_err());}
    }
    #[tokio::test]
    async fn environment() {
        if std::env::var_os("RUSTDNS_TEST_PHP").is_some() {
            let v = super::catalog().await.unwrap();
            assert!(v["plugins"]["cert"]["huoshan"].is_object());
            assert!(
                super::invoke(
                    serde_json::json!({"family":"dns","provider":"../","action":"check"})
                )
                .await
                .is_err()
            );
        }
    }
}
