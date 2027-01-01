import axios from 'axios'
import { getToken } from '../utils/auth'

const base = '/dnsr1/account-risk/admin'
let redirecting = false

// Keep this entry independent of the historical application's router/store.
// Authentication is the existing same-origin Admin-Token contract.
const request = axios.create({ baseURL: process.env.VUE_APP_BASE_API || '/prod-api', timeout: 30000 })
request.interceptors.request.use(config => {
  const token = getToken()
  if (token) config.headers.Authorization = 'Bearer ' + token
  config.headers['Content-Type'] = 'application/json;charset=utf-8'
  return config
})

function unauthorized() {
  if (!redirecting) {
    redirecting = true
    window.location.replace('/login?redirect=' + encodeURIComponent(window.location.pathname + window.location.search))
  }
  return new Error('登录已过期，请重新登录。')
}

function responseError(code, message) {
  if (Number(code) === 401) return unauthorized()
  if (Number(code) === 403) return new Error('当前账号没有执行此操作的权限。')
  if ([409, 412].includes(Number(code))) return new Error('记录已被其他管理员更新，请刷新详情后重新操作。')
  const clean = String(message || '')
  const error = new Error(clean && clean.length < 200 && !/(?:Exception|SQL|Bearer|token|cookie|password|\b(?:\d{1,3}\.){3}\d{1,3}\b)/i.test(clean)
    ? clean : '操作未完成，请刷新查看当前状态后重试。')
  error.code = Number(code)
  return error
}

request.interceptors.response.use(response => {
  const payload = response.data || {}
  if (Number(payload.code === undefined ? 200 : payload.code) !== 200) throw responseError(payload.code, payload.msg)
  return payload
}, error => {
  const status = error.response && error.response.status
  if (status) return Promise.reject(responseError(status, error.response.data && error.response.data.msg))
  return Promise.reject(new Error('请求暂未完成，请刷新确认结果；写入操作不会自动重试。'))
})

export const getPermissions = () => request.get('/getInfo')
export const listAccounts = params => request.get(base + '/list', { params })
export const getAccount = userId => request.get(base + '/users/' + encodeURIComponent(userId))
export const getLabels = userIds => request.get(base + '/labels', { params: { userIds: userIds.join(',') } })
export const recalculate = data => request.post(base + '/recalculate', data)
export const setControl = (userId, data) => request.put(base + '/users/' + encodeURIComponent(userId) + '/control', data)
export const runAction = (userId, data) => request.post(base + '/users/' + encodeURIComponent(userId) + '/actions', data)
export const reviewAssociation = (userId, associationId, data) => request.put(base + '/users/' + encodeURIComponent(userId) + '/associations/' + encodeURIComponent(associationId), data)
export const getPolicy = () => request.get(base + '/policy')
export const savePolicy = data => request.put(base + '/policy', data)
export const listNetworks = params => request.get(base + '/networks', { params })
export const addNetwork = data => request.post(base + '/networks', data)
export const removeNetwork = (id, data) => request.delete(base + '/networks/' + encodeURIComponent(id), { data })
export const getRecordEvidence = recordId => request.get('/dnsr1/risk/admin/pause-evidence/' + encodeURIComponent(recordId))
export const getEvidenceImage = (id, resource) => request.get('/dnsr1/risk/admin/pause-evidence/artifacts/' + encodeURIComponent(id), { params: { resource }, responseType: 'blob' })

export function requestId() {
  if (window.crypto && window.crypto.randomUUID) return window.crypto.randomUUID()
  if (window.crypto && window.crypto.getRandomValues) {
    const bytes = new Uint8Array(16)
    window.crypto.getRandomValues(bytes)
    return Array.from(bytes).map(n => n.toString(16).padStart(2, '0')).join('')
  }
  return 'review-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2)
}
