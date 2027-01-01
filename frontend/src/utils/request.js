import { isFeatureEnabled } from '@/utils/featureFlags'
import axios from 'axios'
import { Notification, Message, Loading } from 'element-ui'
import store from '@/store'
import router from '@/router'
import { getToken } from '@/utils/auth'
import errorCode from '@/utils/errorCode'
import { tansParams, blobValidate } from "@/utils/ruoyi"
import cache from '@/plugins/cache'
import { saveAs } from 'file-saver'
import { friendlyErrorMessage } from '@/utils/friendlyError'

let downloadLoadingInstance
let intentionalNavigationUntil = 0
// 是否显示重新登录
export let isRelogin = { show: false }

const publicRedirectPaths = ['/', '/portal', '/login', '/register', '/forgot', '/maintenance']

export function markIntentionalNavigation(durationMs = 15000) {
  const safeDuration = Math.min(Math.max(Number(durationMs) || 0, 1000), 30000)
  intentionalNavigationUntil = Date.now() + safeDuration
}

function isIntentionalNavigationNetworkError(error) {
  return Date.now() <= intentionalNavigationUntil
    && !error.response
    && String(error.message || '') === 'Network Error'
}

function currentFullPath() {
  const route = router.currentRoute
  if (route && route.fullPath) {
    return route.fullPath
  }
  return window.location.pathname + window.location.search + window.location.hash
}

function normalizeLoginRedirect(fullPath) {
  let redirect = fullPath || ''
  try {
    redirect = decodeURIComponent(redirect)
  } catch (e) {
    void e
  }
  const path = redirect.split('?')[0]
  if (!redirect || publicRedirectPaths.includes(path)) {
    return '/account/console'
  }
  if (path === '/payment/return') {
    return '/account/points'
  }
  return redirect
}

export function redirectToLogin(fullPath) {
  const redirect = normalizeLoginRedirect(fullPath || currentFullPath())
  if (router.currentRoute && router.currentRoute.path === '/login') {
    return
  }
  router.replace({ path: '/login', query: { redirect } }).catch(() => {})
}

function handleUnauthorized() {
  if (isRelogin.show) {
    return
  }
  isRelogin.show = true
  const redirect = currentFullPath()
  store.dispatch('FedLogOut').finally(() => {
    Message({ message: '登录状态已过期，请重新登录。', type: 'warning' })
    redirectToLogin(redirect)
    setTimeout(() => {
      isRelogin.show = false
    }, 800)
  })
}

axios.defaults.headers['Content-Type'] = 'application/json;charset=utf-8'
// 创建axios实例
const service = axios.create({
  // axios中请求配置有baseURL选项，表示请求URL公共部分
  baseURL: process.env.VUE_APP_BASE_API,
  // 超时
  timeout: 10000
})

function shouldRetrySafeRequest(error) {
  const config = error && error.config
  if (!config || String(config.method || 'get').toLowerCase() !== 'get') {
    return false
  }
  if (Number(config.__dnsr1RetryCount || 0) >= 1) {
    return false
  }
  const status = error.response && error.response.status
  const message = String(error.message || '')
  return message === 'Network Error' || message.includes('timeout') || [502, 503, 504].includes(status)
}

// request拦截器
service.interceptors.request.use(config => {
  const path = String(config.url || '').split(/[?#]/)[0]
  if ((!isFeatureEnabled('riskControl') && /\/dnsr1\/risk(\/|$)/i.test(path)) ||
      (!isFeatureEnabled('rainyunRewards') && /\/dnsr1\/rewards\/rainyun(\/|$)/i.test(path))) {
    return Promise.reject(new Error('当前版本未开放此功能'))
  }
  // 是否需要设置 token
  const isToken = (config.headers || {}).isToken === false
  // 是否需要防止数据重复提交
  const isRepeatSubmit = (config.headers || {}).repeatSubmit === false
  // 间隔时间(ms)，小于此时间视为重复提交
  const interval = (config.headers || {}).interval || 1000
  if (getToken() && !isToken) {
    config.headers['Authorization'] = 'Bearer ' + getToken() // 让每个请求携带自定义token 请根据实际情况自行修改
  }
  // get请求映射params参数
  if (config.method === 'get' && config.params) {
    let url = config.url + '?' + tansParams(config.params)
    url = url.slice(0, -1)
    config.params = {}
    config.url = url
  }
  if (!isRepeatSubmit && (config.method === 'post' || config.method === 'put')) {
    const requestObj = {
      url: config.url,
      data: typeof config.data === 'object' ? JSON.stringify(config.data) : config.data,
      time: new Date().getTime()
    }
    const requestSize = Object.keys(JSON.stringify(requestObj)).length // 请求数据大小
    const limitSize = 5 * 1024 * 1024 // 限制存放数据5M
    if (requestSize >= limitSize) {
      console.warn(`[${config.url}]: ` + '请求数据大小超出允许的5M限制，无法进行防重复提交验证。')
      return config
    }
    const sessionObj = cache.session.getJSON('sessionObj')
    if (sessionObj === undefined || sessionObj === null || sessionObj === '') {
      cache.session.setJSON('sessionObj', requestObj)
    } else {
      const s_url = sessionObj.url                  // 请求地址
      const s_data = sessionObj.data                // 请求数据
      const s_time = sessionObj.time                // 请求时间
      if (s_data === requestObj.data && requestObj.time - s_time < interval && s_url === requestObj.url) {
        const message = '数据正在处理，请勿重复提交'
        console.warn(`[${s_url}]: ` + message)
        return Promise.reject(new Error(message))
      } else {
        cache.session.setJSON('sessionObj', requestObj)
      }
    }
  }
  return config
}, error => {
    console.log(error)
    Promise.reject(error)
})

// 响应拦截器
service.interceptors.response.use(res => {
    // 未设置状态码则默认成功状态
    const code = res.data.code || 200
    // 获取错误信息
    // Prefer the backend's actionable business message. In particular, a
    // commercial-license freeze also uses HTTP-style code 403; replacing it
    // with the generic "no permission" text sends the operator in the wrong
    // direction and hides the recovery instructions returned by the server.
    const msg = friendlyErrorMessage(res.data.msg || errorCode[code] || errorCode['default'])
    // 二进制数据则直接返回
    if (res.request.responseType ===  'blob' || res.request.responseType ===  'arraybuffer') {
      return res.data
    }
    const hideErrorMessage = res.config && res.config.hideErrorMessage
    if (code === 401) {
      handleUnauthorized()
      return Promise.reject('无效的会话，或者会话已过期，请重新登录。')
    } else if (code === 500) {
      if (!hideErrorMessage) Message({ message: msg, type: 'error' })
      return Promise.reject(new Error(msg))
    } else if (code === 601) {
      if (!hideErrorMessage) Message({ message: msg, type: 'warning' })
      return Promise.reject('error')
    } else if (code !== 200) {
      if (!hideErrorMessage) Notification.error({ title: msg })
      return Promise.reject('error')
    } else {
      return res.data
    }
  },
  error => {
    // 离开当前页跳转第三方支付时，浏览器会主动中止尚未结束的 XHR。
    // 这不是后端断线，不应重试，也不应向用户显示“后端接口连接异常”。
    if (isIntentionalNavigationNetworkError(error)) {
      return Promise.reject(error)
    }
    if (shouldRetrySafeRequest(error)) {
      error.config.__dnsr1RetryCount = Number(error.config.__dnsr1RetryCount || 0) + 1
      return service(error.config)
    }
    console.log('err' + error)
    if (error && error.response && error.response.status === 401) {
      handleUnauthorized()
      return Promise.reject('无效的会话，或者会话已过期，请重新登录。')
    }
    const message = friendlyErrorMessage(error && error.message)
    if (!error.config || !error.config.hideErrorMessage) {
      Message({ message: message, type: 'error', duration: 5 * 1000 })
    }
    return Promise.reject(error)
  }
)

// 通用下载方法
export function download(url, params, filename, config) {
  downloadLoadingInstance = Loading.service({ text: "正在下载数据，请稍候", spinner: "el-icon-loading", background: "rgba(246, 247, 248, .72)", })
  return service.post(url, params, {
    transformRequest: [(params) => { return tansParams(params) }],
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    responseType: 'blob',
    ...config
  }).then(async (data) => {
    const isBlob = blobValidate(data)
    if (isBlob) {
      const blob = new Blob([data])
      saveAs(blob, filename)
    } else {
      const resText = await data.text()
      const rspObj = JSON.parse(resText)
      const errMsg = friendlyErrorMessage(errorCode[rspObj.code] || rspObj.msg || errorCode['default'])
      Message.error(errMsg)
    }
    downloadLoadingInstance.close()
  }).catch((r) => {
    console.error(r)
    Message.error('下载文件出现错误，请联系管理员！')
    downloadLoadingInstance.close()
  })
}

export default service
