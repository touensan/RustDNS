// The server grants the existing account entries. Only expand entries present in that response.
import { isFeatureEnabled } from '@/utils/featureFlags'
export const accountServices = {
  pages: {
    title: '静态托管',
    items: [
      ['sites', '托管域名', 'monitor', 'monitor'],
      ['publish', '发布网站', 'upload', 'upload2'],
      ['files', '文件管理', 'tree-table', 'folder-opened'],
      ['storage', '空间用量', 'chart', 'pie-chart'],
      ['guide', '部署指南', 'guide', 'reading']
    ]
  },
  registration: {
    title: '一级域名',
    items: [
      ['search', '域名注册', 'search', 'search'],
      ['prices', '后缀价格', 'money', 'price-tag'],
      ['domains', '我的域名', 'international', 'connection'],
      ['orders', '注册订单', 'shopping', 'tickets'],
      ['template', '注册模板', 'form', 'user'],
      ['whois', 'WHOIS 查询', 'documentation', 'document']
    ]
  }
}

export const adminServices = [
  { path: 'registration-admin', label: '域名注册管理', icon: 'international', items: [
    ['queue','注册订单','shopping','tickets'], ['catalog','后缀定价','money','coin'], ['supplier','注册商设置','component','setting']
  ] },
  { path: 'hosting-admin', label: '静态托管管理', icon: 'code', items: [
    ['projects','全部站点','monitor','monitor'], ['nodes','节点配置','server','connection'],
    ['limits','发布限制','edit','set-up'], ['install','搭建指南','guide','reading']
  ] }
]

function operatorRoutes(routes, id, roles) {
  if (Number(id) !== 1 || (roles || []).includes('restricted')) return
  const payment = routes.findIndex(g => !g.hidden && (g.children || []).some(c => !c.hidden && c.component === 'dnsr1/payment/order'))
  if (payment < 0) return
  routes.splice(payment, 0, ...adminServices.map(group => ({
    path: '/' + group.path, name: 'Dnsr1Ops' + group.items[0][0], component: 'Layout', alwaysShow: true,
    redirect: '/' + group.path + '/' + group.items[0][0], meta: { title: group.label, icon: group.icon },
    children: group.items.map(([path, title, icon]) => ({
      path, name: 'Dnsr1Service_' + path, component: 'dnsr1/payment/order', meta: { title, icon, ops: path, noCache: true }
    }))
  })))
}

export function accountServiceRoutes(routes, roles, id) {
  if (!isFeatureEnabled('pagesHosting') && !isFeatureEnabled('domainRegistration')) return routes
  operatorRoutes(routes, id, roles)
  const account = routes.find(r => r.path === '/account' && !r.hidden)
  if (!account || !account.children) return routes
  const groups = []
  for (const service of Object.keys(accountServices)) {
    const index = account.children.findIndex(c => c.path === service && !c.hidden &&
      c.component === 'dnsr1/center/index' && !(c.children && c.children.length))
    if (index < 0) continue
    const [entry] = account.children.splice(index, 1)
    if ((roles || []).includes('restricted')) continue
    const { title, items } = accountServices[service]
    const base = '/account/' + service
    const children = items.map(([path, label, icon], i) => ({
      ...entry, path, name: entry.name + '_' + path, query: JSON.stringify({ tab: service }),
      meta: { ...entry.meta, title: label, icon, service, servicePage: path, noCache: true },
      // Preserve bookmarks, guide links and signed payment returns from the original single page.
      ...(i === 0 ? {
        alias: base,
        beforeEnter(to, from, next) {
          if (to.path !== base) return next()
          const page = service === 'registration' && to.query.registrationOrder ? 'orders' : path
          next({ path: base + '/' + page, query: to.query, hash: to.hash, replace: true })
        }
      } : {})
    }))
    groups.push({ path: service, name: entry.name, component: 'ParentView', alwaysShow: true,
      meta: { ...entry.meta, title }, redirect: base + '/' + items[0][0], children })
  }
  const after = account.children.findIndex(c => c.path === 'profile')
  account.children.splice(after === -1 ? account.children.length : after + 1, 0, ...groups)
  return routes
}
