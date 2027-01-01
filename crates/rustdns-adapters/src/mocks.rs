use super::*;
use serde_json::json;
use std::{collections::VecDeque, sync::{Mutex, MutexGuard}};

#[derive(Default)]
struct Calls {
    history: Vec<String>,
    faults: VecDeque<AppError>,
}

impl Calls {
    fn record(&mut self, action: &str) -> AppResult<()> {
        self.history.push(action.into());
        match self.faults.pop_front() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

macro_rules! mock {
    ($name:ident, $state:ty) => {
        #[derive(Clone, Default)]
        pub struct $name(Arc<Mutex<$state>>);

        impl $name {
            pub fn new() -> Self { Self::default() }

            fn state(&self) -> MutexGuard<'_, $state> {
                self.0.lock().unwrap_or_else(|e| e.into_inner())
            }

            pub fn fail_next(&self) { self.fail_next_with(unavailable()); }

            pub fn fail_next_with(&self, error: AppError) {
                self.state().calls.faults.push_back(error);
            }

            pub fn timeout_next(&self) { self.fail_next_with(timeout()); }

            pub fn calls(&self) -> Vec<String> { self.state().calls.history.clone() }

            pub fn clear_calls(&self) { self.state().calls.history.clear(); }
        }
    };
}

#[derive(Default)]
struct Dns {
    calls: Calls,
    domains: Vec<AggregateDnsDomain>,
    records: BTreeMap<String, Vec<AggregateDnsRecord>>,
    next_id: u64,
    omit: bool,
    omit_total: bool,
    duplicate: bool,
}

mock!(MockAggregateDnsClient, Dns);

impl MockAggregateDnsClient {
    pub fn set_domains(&self, domains: Vec<AggregateDnsDomain>) { self.state().domains = domains; }

    pub fn set_records(&self, domain: &str, records: Vec<AggregateDnsRecord>) {
        self.state().records.insert(domain.into(), records);
    }

    pub fn omit_total_once(&self) { self.state().omit_total = true; }

    pub fn omit_record_id_once(&self) { self.state().omit = true; }

    pub fn duplicate_next_create(&self) { self.state().duplicate = true; }
}

fn mock_record(req: &AggregateDnsRecordReq, record_id: String) -> AggregateDnsRecord {
    AggregateDnsRecord {
        record_id, name: req.host_record.clone(), record_type: req.record_type.clone(),
        line: aggregate::line(req), value: req.record_value.clone(), ttl: req.ttl,
        status: req.status.clone(), raw: json!({}),
    }
}

fn missing() -> AppError { AppError::NotFound("mock entry missing".into()) }

#[async_trait]
impl AggregateDnsClient for MockAggregateDnsClient {
    async fn config_status(&self) -> AdapterConfigStatus {
        status("aggregateDns", true, true, "https://mock.invalid")
    }

    async fn list_domains(&self, offset: usize, limit: usize, extra: &BTreeMap<String,String>) -> AppResult<Vec<AggregateDnsDomain>> {
        let mut s = self.state();
        s.calls.record("list_domains")?;
        Ok(s.domains.iter().filter(|d| extra.get("name").is_none_or(|name| d.name.contains(name.as_str())))
            .skip(offset).take(limit).cloned().collect())
    }

    async fn get_domain(&self, domain_id: &str) -> AppResult<Option<AggregateDnsDomain>> {
        let mut s = self.state();
        s.calls.record("get_domain")?;
        Ok(s.domains.iter().find(|d| d.id == domain_id).cloned())
    }

    async fn list_records(&self, domain_id: &str, subdomain: Option<&str>, offset: usize, limit: usize) -> AppResult<AggregateDnsListPage> {
        let mut s = self.state();
        s.calls.record("list_records")?;
        let total_known = !std::mem::take(&mut s.omit_total);
        let matches = s.records.get(domain_id).into_iter().flatten()
            .filter(|r| subdomain.is_none_or(|name| r.name == name));
        let total = matches.clone().count();
        let rows: Vec<_> = matches.skip(offset).take(limit).cloned().collect();
        Ok(AggregateDnsListPage { total_known, total: if total_known { total } else { rows.len() }, rows })
    }

    async fn create_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult> {
        let mut s = self.state();
        s.calls.record("create_record")?;
        let copies = if std::mem::take(&mut s.duplicate) { 2 } else { 1 };
        let mut record_id = None;
        for _ in 0..copies {
            s.next_id += 1;
            let id = format!("mock-{}", s.next_id);
            s.records.entry(req.domain_id.clone()).or_default().push(mock_record(req, id.clone()));
            record_id.get_or_insert(id);
        }
        if std::mem::take(&mut s.omit) { record_id = None; }
        Ok(AggregateDnsWriteResult { record_id, raw: json!({"code":0}) })
    }

    async fn update_record(&self, req: &AggregateDnsRecordReq) -> AppResult<AggregateDnsWriteResult> {
        let mut s = self.state();
        s.calls.record("update_record")?;
        let id = req.record_id.clone().ok_or_else(missing)?;
        let r = s.records.get_mut(&req.domain_id).into_iter().flatten().find(|r| r.record_id == id).ok_or_else(missing)?;
        *r = mock_record(req, id.clone());
        Ok(AggregateDnsWriteResult { record_id: Some(id), raw: json!({"code":0}) })
    }

    async fn update_record_status(&self, domain_id: &str, record_id: &str, status: &str) -> AppResult<Value> {
        let mut s = self.state();
        s.calls.record("update_record_status")?;
        let r = s.records.get_mut(domain_id).into_iter().flatten().find(|r| r.record_id == record_id).ok_or_else(missing)?;
        r.status = Some(status.into());
        Ok(json!({"code":0}))
    }

    async fn delete_record(&self, domain_id: &str, record_id: &str) -> AppResult<Value> {
        let mut s = self.state();
        s.calls.record("delete_record")?;
        let items = s.records.get_mut(domain_id).ok_or_else(missing)?;
        let index = items.iter().position(|r| r.record_id == record_id).ok_or_else(missing)?;
        items.remove(index);
        Ok(json!({"code":0}))
    }
}

#[derive(Default)]
struct Panel {
    calls: Calls,
    sites: Vec<BtSiteSummary>,
    files: BTreeMap<String,String>,
    domains: BTreeMap<i64,Vec<String>>,
}

mock!(MockBtPanelClient, Panel);

fn ok(body: Value) -> AppResult<BtPanelResponse> {
    Ok(BtPanelResponse { status_code: 200, success: true, message: "OK".into(), body })
}

impl MockBtPanelClient {
    pub fn set_sites(&self, sites: Vec<BtSiteSummary>) { self.state().sites = sites; }

    fn switch(&self, id: i64, name: &str, start: bool) -> AppResult<BtPanelResponse> {
        let mut s = self.state();
        s.calls.record(if start { "start_site" } else { "stop_site" })?;
        let site = s.sites.iter_mut().find(|v| v.id == id && v.name == name).ok_or_else(missing)?;
        site.status = if start { "1" } else { "0" }.into();
        ok(json!({"status":true}))
    }
}

#[async_trait]
impl BtPanelClient for MockBtPanelClient {
    async fn config_status(&self) -> AdapterConfigStatus {
        status("btPanel", true, true, "https://mock.invalid")
    }

    async fn get_network_status(&self) -> AppResult<BtPanelResponse> {
        self.state().calls.record("get_network_status")?;
        ok(json!({"status":true}))
    }

    async fn list_sites(&self, page: u32, limit: u32, search: &str) -> AppResult<Vec<BtSiteSummary>> {
        let mut s = self.state();
        s.calls.record("list_sites")?;
        let offset = page.saturating_sub(1).saturating_mul(limit) as usize;
        Ok(s.sites.iter().filter(|v| v.name.contains(search)).skip(offset).take(limit as usize).cloned().collect())
    }

    async fn add_site(&self, domain: &str, site_path: &str, _: &str, _: &str) -> AppResult<BtPanelResponse> {
        let mut s = self.state();
        s.calls.record("add_site")?;
        let id = s.sites.iter().map(|v| v.id).max().unwrap_or(0) + 1;
        s.sites.push(BtSiteSummary { id, name: domain.into(), path: site_path.into(), status: "1".into() });
        ok(json!({"siteId":id,"siteStatus":true,"status":true}))
    }

    async fn add_domain(&self, site_id: i64, site_name: &str, domain: &str) -> AppResult<BtPanelResponse> {
        let mut s = self.state();
        s.calls.record("add_domain")?;
        if !s.sites.iter().any(|v| v.id == site_id && v.name == site_name) { return Err(missing()) }
        s.domains.entry(site_id).or_default().push(domain.into());
        ok(json!({"status":true}))
    }

    async fn get_file_body(&self, path: &str) -> AppResult<BtPanelResponse> {
        panel::check_path(path)?;
        let mut s = self.state();
        s.calls.record("get_file_body")?;
        ok(json!({"status":true,"data":s.files.get(path).cloned().unwrap_or_default()}))
    }

    async fn save_file_body(&self, path: &str, data: &str) -> AppResult<BtPanelResponse> {
        panel::check_path(path)?;
        let mut s = self.state();
        s.calls.record("save_file_body")?;
        s.files.insert(path.into(), data.into());
        ok(json!({"status":true}))
    }

    async fn reload_nginx(&self) -> AppResult<BtPanelResponse> {
        self.state().calls.record("reload_nginx")?;
        ok(json!({"status":true}))
    }

    async fn start_site(&self, site_id: i64, site_name: &str) -> AppResult<BtPanelResponse> {
        self.switch(site_id, site_name, true)
    }

    async fn stop_site(&self, site_id: i64, site_name: &str) -> AppResult<BtPanelResponse> {
        self.switch(site_id, site_name, false)
    }
}
