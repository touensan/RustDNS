import request from '@/utils/request'

export function getStage() {
  return request({
    url: '/dnsr1/stage',
    method: 'get'
  })
}
