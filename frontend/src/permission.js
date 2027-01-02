import { Message } from 'element-ui'
import { isRoutePathBlocked } from '@/utils/featureFlags'
import router from './router'
import store from './store'
import NProgress from 'nprogress'
import 'nprogress/nprogress.css'
import { getToken } from '@/utils/auth'
import { isPathMatch } from '@/utils/validate'
import { isRelogin, redirectToLogin } from '@/utils/request'
import { applySeoForRoute } from '@/utils/seo'

NProgress.configure({ showSpinner: false })

const whiteList = ['/', '/portal', '/login', '/register', '/forgot', '/maintenance', '/api-docs', '/payment/return', '/realname/return']
const authEntryPaths = ['/login', '/register', '/forgot']

const isWhiteList = (path) => {
  return whiteList.some(pattern => isPathMatch(pattern, path))
}

router.beforeEach((to, from, next) => {
  NProgress.start()
  const requested = to.redirectedFrom || to.path
  if (isRoutePathBlocked(requested) || isRoutePathBlocked(to.path) ||
      ['pages', 'registration', 'risk', 'selfCheck'].includes(to.query.tab) ||
      ['rank', 'talent'].includes(to.query.panel) || to.query.section === 'cli') {
    Message.info('当前版本未开放此功能，已返回控制台')
    NProgress.done()
    return next({ path: getToken() ? '/account/console' : '/login', replace: true })
  }
  to.meta.title && store.dispatch('settings/setTitle', to.meta.title)
  if (to.path === '/404' && to.query && to.query.out_trade_no) {
    next({ path: '/payment/return', query: to.query, replace: true })
    NProgress.done()
    return
  }
  if (getToken()) {
    const isLock = store.getters.isLock
    /* has token*/
    if (authEntryPaths.includes(to.path)) {
      next({ path: '/account/console' })
      NProgress.done()
    } else if (isWhiteList(to.path)) {
      next()
    } else if (isLock && to.path !== '/lock') {
      next({ path: '/lock' })
      NProgress.done()
    } else if (!isLock && to.path === '/lock') {
      next({ path: '/' })
      NProgress.done()
    } else {
      if (store.getters.roles.length === 0) {
        isRelogin.show = true
        // 判断当前用户是否已拉取完user_info信息
        Promise.all([store.dispatch('GetInfo'), store.dispatch('FetchRoutes')]).then(([, routes]) => {
          return store.dispatch('GenerateRoutes', routes)
        }).then(accessRoutes => {
          isRelogin.show = false
          router.addRoutes(accessRoutes)
          next({ ...to, replace: true })
        }).catch(() => {
          store.dispatch('FedLogOut').then(() => {
            isRelogin.show = false
            next(false)
            redirectToLogin(to.fullPath)
            NProgress.done()
          })
        })
      } else {
        next()
      }
    }
  } else {
    // 没有token
    if (isWhiteList(to.path)) {
      // 在免登录白名单，直接进入
      next()
    } else {
      next(`/login?redirect=${encodeURIComponent(to.fullPath)}`) // 否则全部重定向到登录页
      NProgress.done()
    }
  }
})

router.afterEach((to) => {
  applySeoForRoute(to, store.state.settings)
  NProgress.done()
})
