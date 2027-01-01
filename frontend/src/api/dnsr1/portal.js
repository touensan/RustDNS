import request from '@/utils/request'

export function getPublicPortal(config) {
  return request({
    url: '/dnsr1/public/portal',
    headers: {
      isToken: false
    },
    method: 'get',
    ...(config || {})
  })
}

export function recordPublicVisit(data) {
  return request({
    url: '/dnsr1/public/visit',
    headers: {
      isToken: false,
      repeatSubmit: false
    },
    method: 'post',
    data
  })
}

export function listPublicDomain(params) {
  return request({
    url: '/dnsr1/public/domains',
    headers: {
      isToken: false
    },
    method: 'get',
    params
  })
}
