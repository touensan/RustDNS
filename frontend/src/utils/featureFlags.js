export const LOCKED_DISABLED_FEATURES = Object.freeze([
  'commercialLicense', 'redisCache', 'pagesHosting', 'domainRegistration',
  'localAiDetection', 'riskControl', 'accountRisk', 'manualTrafficPolicy',
  'aiAssistant', 'rainyunRewards', 'codeGenerator', 'integrationTest', 'legacyUpdater'
])

export function isFeatureEnabled(key, store) {
  if (LOCKED_DISABLED_FEATURES.includes(key)) return false
  if (!['proRiskSaas', 'proCdnSaas'].includes(key)) return false
  const flags = store && store.getters && store.getters.features
  return !!flags && flags[key] === true
}

export function isRoutePathBlocked(path) {
  let value = String(path || '').split(/[?#]/)[0]
  try { value = decodeURIComponent(value) } catch (_) { return true }
  value = '/' + value.toLowerCase().replace(/\\/g, '/').replace(/\/+/g, '/').replace(/\.vue$/, '')
  return /\/(proxy|proxy-log|operations|seo|commercial-?license|license|redis|cache|cachelist|pages|whiteyun-?pages|hosting-admin|registration|registration-admin|domain-?registration|domain-register|ai|ai-detection|ai-?assistant|risk[^/]*|account-?risk[^/]*|manual-?traffic-?policy|rainyun[^/]*|talent|gen|gen-edit|integration-?test|stage|druid|swagger|legacy-?updater)(\/|$)/.test(value) ||
    /\/version\/update(\/|$)/.test(value)
}

export function isComponentBlocked(component) {
  return typeof component === 'string' && (isRoutePathBlocked(component) ||
    /WhiteyunPages|DomainRegistration|ManualTrafficPolicy|RainyunRewardCenter|GenEdit|AccountRisk|IntegrationTest|CommercialLicense|RedisCache|AiAssistant/i.test(component))
}

// Kept out of the menu: duplicates of daily screens, or settings a single site never needs.
// The pages stay reachable by address for accounts that already have permission.
const sparePaths = [
  '/system/user', // same accounts as /users/list
  '/system/menu', '/system/dept', '/system/post', '/system/dict',
  '/system/config', // registration and captcha live in the site settings
  '/monitor/server', // same charts as the dashboard
  '/monitor/job'
]

// Older RustDNS menus use "#" when no SVG was configured.
export const menuIcons = {
  '/system': 'system', '/system/user': 'user', '/system/role': 'peoples',
  '/system/menu': 'tree-table', '/system/dept': 'tree', '/system/post': 'post',
  '/system/dict': 'dict', '/system/config': 'tool',
  '/monitor': 'monitor', '/monitor/online': 'online', '/monitor/server': 'server', '/monitor/job': 'job',
  '/logs': 'log', '/logs/operlog': 'edit', '/logs/logininfor': 'logininfor',
  '/dns-config': 'international', '/dns-config/domain-list': 'international', '/dns-config/record-type': 'dict',
  '/dns-config/domain-plan': 'shopping', '/dns-config/domain-tag': 'tab',
  '/record-admin': 'list', '/record-admin/record-list': 'list', '/record-admin/deleted-records': 'edit',
  '/users': 'user', '/users/list': 'peoples', '/users/member-group': 'star',
  '/messages': 'message', '/messages/notice': 'bell',
  '/finance': 'money', '/finance/ledger': 'list', '/finance/packages': 'shopping',
  '/finance/orders': 'documentation', '/finance/codes': 'money',
  '/finance/identity': 'people', '/finance/settings': 'system',
  '/operations': 'chart', '/operations/seo': 'documentation',
  '/account': 'people', '/account/console': 'dashboard', '/account/records': 'list',
  '/account/records/domains': 'international', '/account/records/list': 'list',
  '/account/notifications': 'bell', '/account/profile': 'user', '/account/points': 'shopping',
  '/account/ledger': 'log', '/account/rewards': 'star', '/account/realname': 'identity-card'
}

export function visibleRoutes(routes, parent = '') {
  return routes.reduce((out, route) => {
    const path = (route.path || '').startsWith('/') ? route.path : parent + '/' + (route.path || '')
    if (isRoutePathBlocked(path) || isComponentBlocked(route.component) || isComponentBlocked(route.name) ||
        (route.meta && (route.meta.ops || ['registration', 'pages'].includes(route.meta.service)))) return out
    const copy = { ...route }
    if (sparePaths.includes(path)) copy.hidden = true
    if (route.meta && (path === '/account/realname' || !route.meta.icon || route.meta.icon === '#') && menuIcons[path]) {
      copy.meta = { ...route.meta, icon: menuIcons[path] }
    }
    if (route.children && route.children.length) {
      copy.children = visibleRoutes(route.children, path)
      if (!copy.children.length) return out
    }
    if (typeof copy.redirect === 'string' && isRoutePathBlocked(copy.redirect)) delete copy.redirect
    out.push(copy)
    return out
  }, [])
}
