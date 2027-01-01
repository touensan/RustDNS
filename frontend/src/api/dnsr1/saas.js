import request from '@/utils/request'

export function listSaasSites() {
  return request({ url: '/dnsr1/saas/admin/sites', method: 'get' })
}

export function getSaasSite(id) {
  return request({ url: `/dnsr1/saas/admin/sites/${id}`, method: 'get' })
}

export function updateSaasSite(id, data) {
  return request({ url: `/dnsr1/saas/admin/sites/${id}`, method: 'put', data })
}

export function listSaasLogs(params) {
  return request({ url: '/dnsr1/saas/admin/logs', method: 'get', params })
}

export function createSaasCommand(siteId, data) {
  return request({ url: `/dnsr1/saas/admin/sites/${siteId}/commands`, method: 'post', data })
}

export function listSaasCommands(siteId) {
  return request({ url: `/dnsr1/saas/admin/sites/${siteId}/commands`, method: 'get' })
}
