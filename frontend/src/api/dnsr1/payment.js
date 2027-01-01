import request from '@/utils/request'

export function listUserPackages() {
  return request({
    url: '/dnsr1/payment/packages',
    method: 'get'
  })
}

export function createPaymentOrder(data) {
  return request({
    url: '/dnsr1/payment/orders',
    method: 'post',
    data
  })
}

export function getPaymentOrder(orderNo, config) {
  return request({
    url: '/dnsr1/payment/orders/' + orderNo,
    method: 'get',
    ...(config || {})
  })
}

export function listPointPackage(query) {
  return request({
    url: '/dnsr1/payment/admin/packages/list',
    method: 'get',
    params: query
  })
}

export function addPointPackage(data) {
  return request({
    url: '/dnsr1/payment/admin/packages',
    method: 'post',
    data
  })
}

export function updatePointPackage(data) {
  return request({
    url: '/dnsr1/payment/admin/packages',
    method: 'put',
    data
  })
}

export function delPointPackage(id) {
  return request({
    url: '/dnsr1/payment/admin/packages/' + id,
    method: 'delete'
  })
}

export function listPaymentOrder(query) {
  return request({
    url: '/dnsr1/payment/admin/orders/list',
    method: 'get',
    params: query
  })
}

export function supplementPaymentOrder(orderNo, data) {
  return request({
    url: '/dnsr1/payment/admin/orders/' + orderNo + '/supplement',
    method: 'post',
    data
  })
}
