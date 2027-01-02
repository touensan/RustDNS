import { visibleRoutes } from '@/utils/featureFlags'
import { accountServiceRoutes } from '@/utils/accountServices'
import auth from '@/plugins/auth'
import router, { constantRoutes, dynamicRoutes } from '@/router'
import { getRouters } from '@/api/menu'
import Layout from '@/layout/index'
import ParentView from '@/components/ParentView'
import InnerLink from '@/layout/components/InnerLink'

// Move only server-granted children. Keep old deep links as hidden redirects.
function organize(routes, roles, id) {
  // Administrators issue codes but cannot redeem them; the page would send them back to the console.
  const account = routes.find(r => r.path === '/account')
  if ((roles || []).includes('admin') && account && account.children) {
    account.children.filter(r => r.path === 'rewards').forEach(r => { r.hidden = true })
  }
  const finance = routes.find(r => r.path === '/finance')
  if (!finance || !finance.children) return routes
  const children = finance.children
  const site = children.find(r => r.component === 'dnsr1/config/site')
  const identity = children.find(r => r.component === 'dnsr1/realname/config')
  if (!site && !identity) return routes
  const config = { ...(site || identity), path: 'settings', name: 'SiteSettings',
    component: 'dnsr1/config/site', query: undefined,
    meta: { title: '站点配置', icon: 'system', allowSite: !!site, allowIdentity: !!identity } }
  finance.children = children.filter(r => r !== site && r !== identity)
  const links = [site, identity].filter(Boolean).map(r => ({
    path: r.path, hidden: true, redirect: { path: '/site/settings', query: r === identity ? { tab: 'identity' } : {} }
  }))
  finance.children.push(...links)
  if (finance.children.every(r => r.hidden)) finance.hidden = true
  if (site) {
    const index = routes.findIndex(r => r.path === '/dns-config')
    const dns = index >= 0 ? routes.splice(index, 1)[0] : { path: '/dns-config', component: 'Layout', children: [] }
    dns.meta = { ...dns.meta, title: 'DNS 管理', icon: 'international' }
    dns.alwaysShow = true
    const entries = [
      ['accounts', 'DNS 供应商', 'lock', 'dns'],
      ['cert-accounts', 'SSL 证书账户', 'lock', 'cert'],
      ['orders', 'SSL 证书订单', 'list', 'cert'],
    ]
    const plugins = (roles || []).includes('admin') || Number(id) === 1
      ? entries.map(([path, title, icon, family]) => ({
        path, name: 'DnsPanel-' + path, component: 'dnsr1/config/PluginPanel',
        meta: { title, icon, family, account: path.endsWith('accounts'), noCache: true }
      })) : []
    const original = dns.children || []
    dns.children = [
      ...original.filter(c => c.path === 'domain-list'), ...plugins.slice(0, 1),
      ...(plugins.length ? [{ path: 'interfaces', hidden: true, redirect: '/dns-config/accounts' }] : []),
      ...original.filter(c => c.path !== 'domain-list'), ...plugins.slice(1)
    ]
    routes.unshift(dns)
  }
  routes.unshift({ path: '/site', component: 'Layout', children: [config] })
  return routes
}

const permission = {
  state: {
    routes: [],
    addRoutes: [],
    defaultRoutes: [],
    topbarRouters: [],
    sidebarRouters: []
  },
  mutations: {
    SET_ROUTES: (state, routes) => {
      state.addRoutes = routes
      state.routes = constantRoutes.concat(routes)
    },
    SET_DEFAULT_ROUTES: (state, routes) => {
      state.defaultRoutes = constantRoutes.concat(routes)
    },
    SET_TOPBAR_ROUTES: (state, routes) => {
      state.topbarRouters = routes
    },
    SET_SIDEBAR_ROUTERS: (state, routes) => {
      state.sidebarRouters = routes
    },
  },
  actions: {
    FetchRoutes() {
      return getRouters()
    },
    // 生成路由
    GenerateRoutes({ commit, rootGetters }, response) {
      return (response ? Promise.resolve(response) : getRouters()).then(res => {
        const sdata = accountServiceRoutes(organize(JSON.parse(JSON.stringify(visibleRoutes(res.data))), rootGetters.roles, rootGetters.id), rootGetters.roles, rootGetters.id)
        const rdata = accountServiceRoutes(organize(JSON.parse(JSON.stringify(visibleRoutes(res.data))), rootGetters.roles, rootGetters.id), rootGetters.roles, rootGetters.id)
        const sidebarRoutes = filterAsyncRouter(sdata)
        const rewriteRoutes = filterAsyncRouter(rdata, false, true)
        const asyncRoutes = filterDynamicRoutes(visibleRoutes(dynamicRoutes))
        rewriteRoutes.push({ path: '*', redirect: '/404', hidden: true })
        router.addRoutes(asyncRoutes)
        commit('SET_ROUTES', rewriteRoutes)
        commit('SET_SIDEBAR_ROUTERS', constantRoutes.concat(sidebarRoutes))
        commit('SET_DEFAULT_ROUTES', sidebarRoutes)
        commit('SET_TOPBAR_ROUTES', sidebarRoutes)
        return rewriteRoutes
      })
    }
  }
}

// 遍历后台传来的路由字符串，转换为组件对象
function filterAsyncRouter(asyncRouterMap, lastRouter = false, type = false) {
  return asyncRouterMap.filter(route => {
    if (type && route.children) {
      route.children = filterChildren(route.children)
    }
    if (route.component) {
      // Layout ParentView 组件特殊处理
      if (route.component === 'Layout') {
        route.component = Layout
      } else if (route.component === 'ParentView') {
        route.component = ParentView
      } else if (route.component === 'InnerLink') {
        route.component = InnerLink
      } else {
        route.component = loadView(route.component)
      }
    }
    if (route.children != null && route.children && route.children.length) {
      route.children = filterAsyncRouter(route.children, route, type)
    } else {
      delete route['children']
      if (route.component) delete route['redirect']
    }
    return true
  })
}

function filterChildren(childrenMap, lastRouter = false) {
  var children = []
  childrenMap.forEach(el => {
    el.path = lastRouter ? lastRouter.path + '/' + el.path : el.path
    if (el.children && el.children.length && el.component === 'ParentView') {
      children = children.concat(filterChildren(el.children, el))
    } else {
      children.push(el)
    }
  })
  return children
}

// 动态路由遍历，验证是否具备权限
export function filterDynamicRoutes(routes) {
  const res = []
  routes.forEach(route => {
    if (route.permissions) {
      if (auth.hasPermiOr(route.permissions)) {
        res.push(route)
      }
    } else if (route.roles) {
      if (auth.hasRoleOr(route.roles)) {
        res.push(route)
      }
    }
  })
  return res
}

export const loadView = (view) => {
  if (process.env.NODE_ENV === 'development') {
    return (resolve) => require([`@/views/${view}`], resolve)
  } else {
    // 使用 import 实现生产环境的路由懒加载
    return () => import(`@/views/${view}`)
  }
}

export default permission
