import request from '@/utils/request'

export function getMyExchangeCodes() {
  return request({ url: '/dnsr1/exchange/my-codes', method: 'get' })
}

export function redeemExchangeCode(data) {
  return request({ url: '/dnsr1/exchange/redeem', headers: { repeatSubmit: false }, method: 'post', data })
}

export function listExchangeCodes(query) {
  return request({ url: '/dnsr1/exchange/admin/codes/list', method: 'get', params: query })
}

export function generateExchangeCodes(data) {
  return request({ url: '/dnsr1/exchange/admin/codes/generate', method: 'post', data })
}

export function getExchangeSettings() {
  return request({ url: '/dnsr1/exchange/admin/settings', method: 'get' })
}

export function saveExchangeSettings(data) {
  return request({ url: '/dnsr1/exchange/admin/settings', method: 'put', data })
}

export function testRainyunExchangeConfig() {
  return request({ url: '/dnsr1/exchange/admin/rainyun/test', method: 'post' })
}

export function syncRainyunSubusers() {
  return request({ url: '/dnsr1/exchange/admin/rainyun/subusers/sync', method: 'post' })
}

export function listRainyunSubusers(query) {
  return request({ url: '/dnsr1/exchange/admin/rainyun/subusers/list', method: 'get', params: query })
}

export function listRewardTasks(query) {
  return request({ url: '/dnsr1/exchange/tasks/admin/list', method: 'get', params: query })
}

export function getEnabledRewardTasks() {
  return request({ url: '/dnsr1/exchange/tasks', method: 'get' })
}

export function saveRewardTask(data) {
  return request({ url: '/dnsr1/exchange/tasks/admin/save', method: 'post', data })
}
