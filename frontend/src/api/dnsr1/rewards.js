import request from '@/utils/request'

export function getRainyunRewardSummary() {
  return request({ url: '/dnsr1/rewards/rainyun/summary', method: 'get' })
}

export function bindRainyunUid(data) {
  return request({ url: '/dnsr1/rewards/rainyun/bind', method: 'post', data })
}

export function syncRainyunRewards() {
  return request({ url: '/dnsr1/rewards/rainyun/sync', method: 'post' })
}

export function testRainyunRewardConfig() {
  return request({ url: '/dnsr1/rewards/rainyun/admin/test', method: 'post' })
}
