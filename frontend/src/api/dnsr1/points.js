import request from '@/utils/request'

export function getPointBalance() {
  return request({
    url: '/dnsr1/points/balance',
    method: 'get'
  })
}

export function listUserPointLedger(query) {
  return request({
    url: '/dnsr1/points/ledger/list',
    method: 'get',
    params: query
  })
}

export function listPointLedger(query) {
  return request({
    url: '/dnsr1/points/admin/ledger/list',
    method: 'get',
    params: query
  })
}

export function adjustUserPoints(data) {
  return request({
    url: '/dnsr1/points/admin/adjust',
    method: 'post',
    data
  })
}
