import request from '@/utils/request'

export function listAvailableDomain(query) {
  return request({
    url: '/dnsr1/domain/available',
    method: 'get',
    params: query
  })
}

export function listActiveDomainPlan(domainId) {
  return request({
    url: '/dnsr1/domain/plans/active/' + domainId,
    method: 'get'
  })
}

export function listRecordType() {
  return request({
    url: '/dnsr1/domain/record-types',
    method: 'get'
  })
}

export function listAdminRecordType() {
  return request({ url: '/dnsr1/domain/admin/record-types/list', method: 'get', params: { pageSize: 200 } })
}
export function addRecordType(data) {
  return request({ url: '/dnsr1/domain/admin/record-types', method: 'post', data })
}
export function deleteRecordType(id) {
  return request({ url: '/dnsr1/domain/admin/record-types/' + id, method: 'delete' })
}

export function updateRecordType(data) {
  return request({
    url: '/dnsr1/domain/admin/record-types',
    method: 'put',
    data
  })
}

export function listUserDnsRecord(query) {
  return request({
    url: '/dnsr1/domain/records/list',
    method: 'get',
    params: query
  })
}

export function getUserDnsRecord(id) {
  return request({
    url: '/dnsr1/domain/records/' + id,
    method: 'get'
  })
}

export function addUserDnsRecord(data) {
  return request({
    url: '/dnsr1/domain/records',
    method: 'post',
    data
  })
}

export function updateUserDnsRecord(id, data) {
  return request({
    url: '/dnsr1/domain/records/' + id,
    method: 'put',
    data
  })
}

export function renewUserDnsRecord(id, data) {
  return request({
    url: '/dnsr1/domain/records/' + id + '/renew',
    method: 'post',
    data
  })
}

export function pauseUserDnsRecord(id) {
  return request({
    url: '/dnsr1/domain/records/' + id + '/pause',
    method: 'post'
  })
}

export function resumeUserDnsRecord(id) {
  return request({
    url: '/dnsr1/domain/records/' + id + '/resume',
    method: 'post'
  })
}

export function delUserDnsRecord(id) {
  return request({
    url: '/dnsr1/domain/records/' + id,
    method: 'delete'
  })
}

export function listDomain(query) {
  return request({
    url: '/dnsr1/domain/admin/domains/list',
    method: 'get',
    params: query
  })
}

export function addDomain(data) {
  return request({
    url: '/dnsr1/domain/admin/domains',
    method: 'post',
    data
  })
}

export function updateDomain(data) {
  return request({
    url: '/dnsr1/domain/admin/domains',
    method: 'put',
    data
  })
}

export function batchUpdateDomain(data) {
  return request({
    url: '/dnsr1/domain/admin/domains/batch',
    method: 'put',
    data
  })
}

export function delDomain(id) {
  return request({
    url: '/dnsr1/domain/admin/domains/' + id,
    method: 'delete'
  })
}

export function listDiscountTemplate(query) {
  return request({
    url: '/dnsr1/domain/admin/discount-templates/list',
    method: 'get',
    params: query
  })
}

export function addDiscountTemplate(data) {
  return request({
    url: '/dnsr1/domain/admin/discount-templates',
    method: 'post',
    data
  })
}

export function updateDiscountTemplate(data) {
  return request({
    url: '/dnsr1/domain/admin/discount-templates',
    method: 'put',
    data
  })
}

export function delDiscountTemplate(id) {
  return request({
    url: '/dnsr1/domain/admin/discount-templates/' + id,
    method: 'delete'
  })
}

export function fetchAggregateDomainList(data) {
  return request({
    url: '/dnsr1/domain/admin/domains/aggregate/list',
    method: 'post',
    data: data || {}
  })
}

export function syncAggregateDomainList(data) {
  return request({
    url: '/dnsr1/domain/admin/domains/aggregate/sync',
    method: 'post',
    data: data || {}
  })
}

export function listDomainPlan(query) {
  return request({
    url: '/dnsr1/domain/admin/plans/list',
    method: 'get',
    params: query
  })
}

export function addDomainPlan(data) {
  return request({
    url: '/dnsr1/domain/admin/plans',
    method: 'post',
    data
  })
}

export function updateDomainPlan(data) {
  return request({
    url: '/dnsr1/domain/admin/plans',
    method: 'put',
    data
  })
}

export function delDomainPlan(id) {
  return request({
    url: '/dnsr1/domain/admin/plans/' + id,
    method: 'delete'
  })
}

export function listDomainTag(query) {
  return request({
    url: '/dnsr1/domain/admin/domain-tags/list',
    method: 'get',
    params: query
  })
}

export function addDomainTag(data) {
  return request({
    url: '/dnsr1/domain/admin/domain-tags',
    method: 'post',
    data
  })
}

export function updateDomainTag(data) {
  return request({
    url: '/dnsr1/domain/admin/domain-tags',
    method: 'put',
    data
  })
}

export function delDomainTag(id) {
  return request({
    url: '/dnsr1/domain/admin/domain-tags/' + id,
    method: 'delete'
  })
}

export function listAdminDnsRecord(query) {
  return request({
    url: '/dnsr1/domain/admin/records/list',
    method: 'get',
    params: query
  })
}

export function listDeletedAdminDnsRecord(query) {
  return request({
    url: '/dnsr1/domain/admin/records/deleted/list',
    method: 'get',
    params: query
  })
}

export function addAdminDnsRecord(data) {
  return request({
    url: '/dnsr1/domain/admin/records',
    method: 'post',
    data
  })
}

export function updateAdminDnsRecord(data) {
  return request({
    url: '/dnsr1/domain/admin/records',
    method: 'put',
    data
  })
}

export function pauseAdminDnsRecord(id, data) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/pause',
    method: 'post',
    data
  })
}

export function resumeAdminDnsRecord(id, data) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/resume',
    method: 'post',
    data
  })
}

export function getAdminDnsRecordManualPolicy(id) {
  return request({ url: '/dnsr1/domain/admin/records/' + id + '/manual-policy', method: 'get' })
}

export function setAdminDnsRecordManualPolicy(id, policy) {
  return request({ url: '/dnsr1/domain/admin/records/' + id + '/manual-policy', method: 'post', data: policy })
}

export function updateAdminDnsRecordRisk(id, data) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/risk-detection',
    method: 'put',
    data
  })
}

export function updateAdminDnsRecordReview(id, data) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/review-enabled',
    method: 'put',
    data
  })
}

export function syncAdminDnsRecordState(id) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/sync-state',
    method: 'post'
  })
}

export function syncDeletedAdminDnsRecord(id) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/deleted-sync',
    method: 'post'
  })
}

export function previewAdminDnsRecordSsl(id) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/ssl',
    method: 'get'
  })
}

export function updateAdminDnsRecordSsl(id, data) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/ssl',
    method: 'put',
    data
  })
}

export function delAdminDnsRecord(id) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id,
    method: 'delete'
  })
}

export function softDeleteAdminDnsRecord(id) {
  return request({
    url: '/dnsr1/domain/admin/records/' + id + '/soft-delete',
    method: 'post'
  })
}

export function listProviderCertificates(data) {
  return request({ url: '/dnsr1/domain/admin/domains/aggregate/certificates', method: 'post', data })
}
