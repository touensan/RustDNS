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
