import request from '@/utils/request'

export function getVersionOverview() {
  return request({
    url: '/dnsr1/version/overview',
    method: 'get'
  })
}

export function getUpdateStatus() {
  return request({ url: '/dnsr1/version/update/status', method: 'get' })
}

export function checkOnlineUpdate() {
  return request({ url: '/dnsr1/version/update/check', method: 'post' })
}

export function prepareOnlineUpdate() {
  return request({ url: '/dnsr1/version/update/online', method: 'post', timeout: 15 * 60 * 1000 })
}

export function prepareLocalUpdate(file) {
  const data = new FormData()
  data.append('file', file)
  return request({
    url: '/dnsr1/version/update/local',
    method: 'post',
    data,
    headers: { 'Content-Type': 'multipart/form-data' },
    timeout: 15 * 60 * 1000
  })
}

export function applyPreparedUpdate() {
  return request({ url: '/dnsr1/version/update/apply', method: 'post', timeout: 15 * 60 * 1000 })
}
