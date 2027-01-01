import request from '@/utils/request'

export function getAdminDashboardOverview(params) {
  return request({
    url: '/dnsr1/dashboard/admin/overview',
    method: 'get',
    params
  })
}
