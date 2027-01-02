import request from '@/utils/request'

export function getApiKeyStatus() {
  return request({ url: '/dnsr1/api-key', method: 'get' })
}

export function generateApiKey() {
  return request({ url: '/dnsr1/api-key', method: 'post' })
}

export function resetApiKey() {
  return request({ url: '/dnsr1/api-key/reset', method: 'post' })
}

export function disableApiKey() {
  return request({ url: '/dnsr1/api-key', method: 'delete' })
}

export function listApiKeys() {
  return request({ url: '/dnsr1/api-keys', method: 'get' })
}

export function createApiKey(data) {
  return request({ url: '/dnsr1/api-keys', method: 'post', data })
}

export function updateApiKey(id, data) {
  return request({ url: '/dnsr1/api-keys/' + id, method: 'put', data })
}

export function revokeApiKey(id) {
  return request({ url: '/dnsr1/api-keys/' + id, method: 'delete' })
}
