use crate::{AppResult, bad, required};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use url::Url;

pub fn normalize_domain_name(value: &str) -> AppResult<String> {
    if value.len() > 253 || !value.split('.').all(|label| {
        (1..=63).contains(&label.len()) && !label.starts_with('-') && !label.ends_with('-')
            && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    }) { return Err(bad()); }
    Ok(value.to_ascii_lowercase())
}

pub fn normalize_host_record(value: &str) -> AppResult<String> {
    normalize_domain_name(value)
}

pub fn normalize_record_type(value: &str) -> AppResult<String> {
    if !(1..=16).contains(&value.len()) || !value.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(bad());
    }
    Ok(value.to_ascii_uppercase())
}

pub fn normalize_record_line(value: Option<&str>) -> AppResult<String> {
    required(value.filter(|v| !v.is_empty()).unwrap_or("default"), 64)
}

pub fn normalize_record_value(kind: &str, value: &str) -> AppResult<String> {
    if value.chars().count() > 512 { return Err(bad()); }
    let v = required(value, 512)?;
    match kind.to_ascii_uppercase().as_str() {
        "A" => v.parse::<Ipv4Addr>().map(|ip| ip.to_string()).map_err(|_| bad()),
        "AAAA" => v.parse::<Ipv6Addr>().map(|ip| ip.to_string()).map_err(|_| bad()),
        "CNAME" | "NS" => normalize_domain_name(&v),
        _ => Ok(v),
    }
}

pub fn normalize_ttl(ttl: Option<i32>) -> AppResult<i32> {
    let ttl = ttl.unwrap_or(600);
    (60..=86400).contains(&ttl).then_some(ttl).ok_or_else(bad)
}

fn prefixes(value: &str) -> impl Iterator<Item=&str> {
    value.split(|c: char| c.is_whitespace() || ",，;；".contains(c)).filter(|v| !v.is_empty())
}

pub fn normalize_blocked_prefixes(value: &str) -> AppResult<String> {
    let mut list = Vec::new();
    for p in prefixes(value) {
        let p = normalize_host_record(p)?;
        if !list.contains(&p) { list.push(p); }
    }
    Ok(list.join(","))
}

pub fn is_blocked_prefix(host: &str, blocked: Option<&str>) -> bool {
    let host = host.to_ascii_lowercase();
    prefixes(blocked.unwrap_or_default()).any(|p| {
        let p = p.to_ascii_lowercase();
        host == p || host.starts_with(&format!("{p}.")) || host.ends_with(&format!(".{p}"))
    })
}

pub(crate) fn restricted_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            v.is_private() || v.is_loopback() || v.is_link_local() || v.is_documentation()
                || a == 0 || a >= 224 || (a == 100 && (64..=127).contains(&b))
                || (a == 198 && matches!(b, 18 | 19)) || (a == 192 && b == 0 && c == 0)
        }
        IpAddr::V6(v) => {
            let [a, b, ..] = v.segments();
            // Only native global unicast. Exclude mapped/compatible IPv4 and tunnels.
            a & 0xe000 != 0x2000 || a == 0x2002
                || (a == 0x2001 && (b < 0x200 || b == 0xdb8))
                || a & 0xfff0 == 0x3ff0
        }
    }
}

fn allowed(host: &str, allowlist: &str) -> bool {
    allowlist.split(',').map(str::trim).any(|entry| {
        entry.eq_ignore_ascii_case(host) || entry.parse::<IpAddr>().is_ok_and(|ip| {
            host.trim_matches(['[', ']']).parse::<IpAddr>().ok() == Some(ip)
        })
    })
}

pub fn validate_origin_host_safety(host: &str, allowlist: &str) -> AppResult<()> {
    if let Ok(ip) = host.trim_matches(['[', ']']).parse::<IpAddr>() {
        if restricted_ip(ip) && !allowed(host, allowlist) { return Err(bad()); }
    } else {
        let host = normalize_domain_name(host)?;
        if !allowed(&host, allowlist) && (!host.contains('.') || host == "home.arpa"
            || [".localhost", ".local", ".internal", ".home.arpa"].iter().any(|suffix| host.ends_with(*suffix))) {
            return Err(bad());
        }
    }
    Ok(())
}

fn lookup_target(url: &Url) -> AppResult<Option<(String, u16)>> {
    let allowlist = std::env::var("RUSTDNS_PROXY_ALLOWED_ORIGINS").unwrap_or_default();
    let host = url.host_str().ok_or_else(bad)?;
    validate_origin_host_safety(host, &allowlist)?;
    if matches!(url.host(), Some(url::Host::Domain(_))) && !allowed(host, &allowlist) {
        return Ok(Some((host.to_owned(), url.port_or_known_default().ok_or_else(bad)?)));
    }
    Ok(None)
}

fn parse_http_url(value: &str) -> AppResult<Url> {
    let rest = value.strip_prefix("https://").or_else(|| value.strip_prefix("http://")).ok_or_else(bad)?;
    let authority = rest.split(['/', '?']).next().ok_or_else(bad)?;
    if authority.is_empty() || authority.contains(['@', '%']) || authority.ends_with(':')
        || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b":/[]-._~?&=+%@,".contains(&b)) {
        return Err(bad());
    }
    let url = Url::parse(value).map_err(|_| bad())?;
    if !url.has_host() || !url.username().is_empty() || url.password().is_some() || url.port() == Some(0) {
        return Err(bad());
    }
    // Avoid different interpretations of octal/abbreviated IPv4 by URL and proxy parsers.
    if let Some(url::Host::Ipv4(ip)) = url.host() {
        if authority.split(':').next() != Some(ip.to_string().as_str()) { return Err(bad()); }
    }
    Ok(url)
}

/// Validates a platform-administrator Baota Panel management URL (may legitimately use loopback or VPC IP).
pub fn normalize_panel_node_url(value: &str) -> AppResult<String> {
    let url = parse_http_url(value)?;
    if url.query().is_some() || url.fragment().is_some() { return Err(bad()); }
    Ok(value.to_owned())
}

pub fn normalize_origin_url(value: &str) -> AppResult<String> {
    origin_lookup(value)?;
    Ok(value.to_owned())
}

pub(crate) fn origin_lookup(value: &str) -> AppResult<Option<(String, u16)>> {
    let url = parse_http_url(value)?;
    lookup_target(&url)
}

pub fn normalize_proxy_path(value: &str) -> AppResult<String> {
    if !value.starts_with('/') || value.contains("..")
        || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b"/_-~.".contains(&b)) {
        return Err(bad());
    }
    Ok(value.to_owned())
}

pub fn normalize_proxy_host_header(value: &str) -> AppResult<String> {
    if value == "$host" { return Ok(value.into()); }
    if let Some((host, port)) = value.split_once(':') {
        if !port.bytes().all(|b| b.is_ascii_digit()) || port.parse::<u16>().unwrap_or(0) == 0 {
            return Err(bad());
        }
        return Ok(format!("{}:{port}", normalize_domain_name(host)?));
    }
    normalize_domain_name(value)
}

pub fn site_name_from_domain(domain: &str) -> AppResult<String> { normalize_domain_name(domain) }
pub fn site_root_path(domain: &str) -> AppResult<String> {
    Ok(format!("/www/wwwroot/{}", site_name_from_domain(domain)?))
}
pub fn rewrite_config_path(domain: &str) -> AppResult<String> {
    Ok(format!("/www/server/panel/vhost/rewrite/nginx/{}.conf", site_name_from_domain(domain)?))
}

pub fn build_nginx_proxy_config(origin: &str, path: &str, host: &str, timeout: i32) -> AppResult<String> {
    let origin = normalize_origin_url(origin)?;
    let path = normalize_proxy_path(path)?;
    let host = normalize_proxy_host_header(host)?;
    if !(1..=3600).contains(&timeout) { return Err(bad()); }
    Ok(format!("location ^~ {path} {{
    proxy_pass {origin};
    proxy_set_header Host {host};
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_ssl_server_name on;
    proxy_connect_timeout {timeout}s;
    proxy_read_timeout {timeout}s;
}}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_boundaries() {
        assert_eq!(normalize_host_record("A-b.C").unwrap(), "a-b.c");
        for s in ["", "@", ".abc", "abc.", "a..b", "-a", "a-", "a_b", "文", "*", "a b"] {
            assert!(normalize_host_record(s).is_err());
        }
        let max = format!("{}abc", "a.".repeat(125));
        assert!(normalize_domain_name(&max).is_ok());
        assert!(normalize_domain_name(&(max+"x")).is_err());
        assert!(normalize_domain_name(&"a".repeat(64)).is_err());
        assert_eq!(normalize_record_type("aaaa").unwrap(), "AAAA");
        assert!(normalize_record_type("A B").is_err());
        assert!(normalize_record_type(&"a".repeat(17)).is_err());
        assert_eq!(normalize_record_line(None).unwrap(), "default");
        assert_eq!(normalize_ttl(None).unwrap(), 600);
        for n in [59, 86401] { assert!(normalize_ttl(Some(n)).is_err()); }
        for n in [60, 86400] { assert_eq!(normalize_ttl(Some(n)).unwrap(), n); }
        assert_eq!(normalize_blocked_prefixes("WWW, mail；www").unwrap(), "www,mail");
        assert!(is_blocked_prefix("x.WWW", Some("www")));
        assert!(!is_blocked_prefix("www2", Some("www")));
    }

    #[test]
    fn values() {
        for (t,v) in [("A","::1"),("AAAA","192.0.2.1"),("CNAME","a..b"),("NS","@"),
            ("TXT","x\n"),("TXT"," "),("TXT","x\0")] {
            assert!(normalize_record_value(t,v).is_err());
        }
        assert!(normalize_record_value("TXT",&"文".repeat(513)).is_err());
        assert!(normalize_record_value("TXT",&"文".repeat(512)).is_ok());
        assert!(normalize_record_value("AAAA","::1").is_ok());
        assert!(normalize_record_value("A","192.0.2.1").is_ok());
    }

    #[test]
    fn restricted_origins_require_an_exact_override() {
        for origin in ["http://127.0.0.1:8080", "http://169.254.169.254/latest", "http://10.0.0.1",
            "http://[::ffff:127.0.0.1]", "http://localhost", "http://2130706433", "http://127.1",
            "http://[fe80::1]", "http://[fc00::1]", "http://[::]", "http://[::1]", "http://100.64.0.1",
            "http://0.0.0.0", "http://224.0.0.1", "http://255.255.255.255", "http://a.home.arpa",
            "http://a.internal", "http://a.local", "http://a.localhost", "http://intranet"] {
            assert!(normalize_origin_url(origin).is_err(), "{origin}");
        }
        assert!(validate_origin_host_safety("a.internal", " A.INTERNAL,localhost").is_ok());
        assert!(validate_origin_host_safety("a.internal", "internal").is_err());
        assert!(validate_origin_host_safety("127.0.0.1", "127.0.0.1").is_ok());
        assert!(normalize_origin_url("https://[2606:4700:4700::1111]").is_ok());
        assert!(normalize_panel_node_url("http://127.0.0.1:8888").is_ok());
        assert!(normalize_panel_node_url("https://10.0.0.5:8888/bt").is_ok());
        for bad_node in ["ftp://127.0.0.1", "http://u:p@127.0.0.1:8888", "http://127.1:8888",
            "http://127.0.0.1:8888?k=v", "http://127.0.0.1:8888#frag", "http://127.0.0.1:8888/\n"] {
            assert!(normalize_panel_node_url(bad_node).is_err(), "{bad_node}");
        }
    }

    #[test]
    fn nginx_arguments_are_validated_at_emission() {
        for c in ["\r","\n","\0",";","{","}"," ","\t","$","\\","\"","'","#"] {
            assert!(build_nginx_proxy_config(&format!("https://a.org/{c}x"),"/","$host",60).is_err());
            assert!(build_nginx_proxy_config("http://a.org",&format!("/{c}x"),"$host",60).is_err());
            assert!(build_nginx_proxy_config("http://a.org","/",&format!("a{c}x"),60).is_err());
        }
        for s in ["http://","http:///a","ftp://x","http://u:p@x","https://@x","https://a:70000"] {
            assert!(normalize_origin_url(s).is_err());
        }
        for s in ["a","/../x","/%2e%2e"] { assert!(normalize_proxy_path(s).is_err()); }
        for s in ["$http_host","a:0","a:65536","a:b"] { assert!(normalize_proxy_host_header(s).is_err()); }
        assert!(rewrite_config_path("../x").is_err());
        assert_eq!(rewrite_config_path("A.org").unwrap(), "/www/server/panel/vhost/rewrite/nginx/a.org.conf");
        assert!(build_nginx_proxy_config("https://a.org:443","/v1/","b.org:80",30).unwrap()
            .contains("proxy_set_header Host b.org:80;"));
    }
}
