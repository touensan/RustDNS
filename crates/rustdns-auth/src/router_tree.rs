use rustdns_core::models::{MenuRecord, RouterMetaVo, RouterVo};

fn excluded(path: &str) -> bool {
    let path = path.to_ascii_lowercase().replace(['-', '_'], "").replace('\\', "/");
    let path = path.split('/').filter(|v| !v.is_empty()).collect::<Vec<_>>().join("/");
    ["proxy/","proxylog/","operations/seo","dnsr1/seo/","commerciallicense","monitor/cache","tool/gen","dnsr1/ai/","dnsr1/risk/",
     "accountrisk","rainyun","integrationtest","pages","registration","monitor/druid",
     "tool/swagger","dnsr1/version/update","dnsr1/stage","aiassistant"]
        .iter().any(|key| format!("{path}/").contains(*key))
}

pub fn menu_allowed(path: &str, component: Option<&str>) -> bool {
    !excluded(path) && !component.is_some_and(excluded)
}

pub fn build_routers(menus: &[MenuRecord]) -> Vec<RouterVo> {
    fn children(menus: &[MenuRecord], parent: i64, base: &str, depth: usize) -> Vec<RouterVo> {
        if depth >= 32 { return Vec::new(); }
        let mut items: Vec<_> = menus.iter().filter(|m| m.parent_id == parent && m.menu_id > 0
            && m.status == "0" && matches!(m.menu_type.as_str(), "M" | "C")).collect();
        items.sort_by_key(|m| (m.order_num, m.menu_id));
        items.into_iter().filter_map(|m| {
            let full = format!("{base}/{}", m.path);
            if !menu_allowed(&full, m.component.as_deref()) || excluded(&m.route_name) { return None; }
            let top = parent == 0;
            let dir = m.menu_type == "M";
            let url = m.path.starts_with("https://") || m.path.starts_with("http://");
            let inner = url && m.is_frame == "1";
            let path = if inner {
                m.path.split_once("://")?.1.replace(['.', ':'], "/")
            } else if top && dir && !url {
                format!("/{}", m.path.trim_start_matches('/'))
            } else { m.path.clone() };
            let name = if m.route_name.is_empty() {
                let mut chars = path.trim_start_matches('/').chars();
                chars.next().map(|c| format!("{}{}", c.to_uppercase(), chars.as_str())).unwrap_or_default()
            } else { m.route_name.clone() };
            let component = if inner { "InnerLink" } else if dir && top { "Layout" }
                else { m.component.as_deref().filter(|s| !s.is_empty())
                    .unwrap_or(if dir { "ParentView" } else { "Layout" }) };
            let node = RouterVo {
                name, path, hidden: m.visible == "1", component: component.into(), query: m.query.clone(),
                always_show: dir.then_some(true), redirect: dir.then(|| "noRedirect".into()),
                meta: RouterMetaVo { title: m.menu_name.clone(), icon: m.icon.clone(),
                    no_cache: m.is_cache == "1", link: url.then(|| m.path.clone()) },
                children: if dir { children(menus, m.menu_id, &full, depth+1) } else { Vec::new() },
            };
            if top && !dir && m.is_frame == "1" {
                Some(RouterVo { name: String::new(), path: "/".into(), hidden: node.hidden,
                    redirect: None, component: "Layout".into(), query: None, always_show: None,
                    meta: node.meta.clone(), children: vec![node] })
            } else { Some(node) }
        }).collect()
    }
    children(menus, 0, "", 0)
}
