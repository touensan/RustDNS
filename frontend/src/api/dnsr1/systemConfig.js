import request from '@/utils/request'

export function getSystemConfig() {
  return request({
    url: '/dnsr1/system-config/admin/config',
    method: 'get'
  })
}

export function getUserSystemConfig() {
  return request({
    url: '/dnsr1/system-config/user/config',
    method: 'get'
  })
}

export function saveSystemConfig(data) {
  return request({
    url: '/dnsr1/system-config/admin/config',
    method: 'put',
    headers: { repeatSubmit: false },
    data
  })
}

export function testSystemConfig(type) {
  return request({
    url: '/dnsr1/system-config/admin/config/test/' + type,
    method: 'post'
  })
}

export function runHuanyingCompatImport(data) {
  return request({
    url: '/dnsr1/system-config/admin/compat-import/huanying',
    method: 'post',
    data: data || {}
  })
}

const plugins = '/dnsr1/system-config/admin/plugins'
export function pluginCatalog() {
  return request({ url: plugins, method: 'get' })
}
export function pluginAction(data) {
  return request({ url: plugins, method: 'post', data, timeout: 50000, headers: { repeatSubmit: false } })
}

export function dnsAccounts(catalog) {
  return Object.entries(catalog.accounts || {}).map(([value, name]) => {
    const account = value.startsWith('php:') ? value.slice(4) : ''
    const code = account.split('-')[0]
    const platform = code === 'dnsmgr' ? '彩虹聚合 DNS' : (catalog.plugins.dns[code] || {}).name || ''
    const title = name || platform
    const suffix = account.includes('-') ? ' · ' + account.slice(-6) : ''
    return { value, account, code, name: title, platform, label: (platform && title !== platform ? platform + ' · ' : '') + title + suffix }
  })
}
