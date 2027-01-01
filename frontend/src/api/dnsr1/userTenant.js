import request from '@/utils/request'

export function getUserContext() {
  return request({
    url: '/dnsr1/user-tenant/context',
    method: 'get'
  })
}

export function dismissNewUserGuide() {
  return request({
    url: '/dnsr1/user-tenant/guide/dismiss',
    method: 'post'
  })
}

export function dismissExchangeSpotlight() {
  return request({
    url: '/dnsr1/user-tenant/rewards/spotlight/dismiss',
    method: 'post'
  })
}

export function listUserMessage(query) {
  return request({
    url: '/dnsr1/user-tenant/messages/list',
    method: 'get',
    params: query
  })
}

export function readUserMessage(id) {
  return request({
    url: '/dnsr1/user-tenant/messages/' + id + '/read',
    method: 'post'
  })
}

export function latestUserRealname() {
  return request({
    url: '/dnsr1/user-tenant/realname/latest',
    method: 'get'
  })
}

export function startUserRealname(data) {
  return request({
    url: '/dnsr1/user-tenant/realname/start',
    method: 'post',
    // The provider has a 20-second deadline; allow time for the server response.
    timeout: 30000,
    hideErrorMessage: true,
    headers: { repeatSubmit: false },
    data
  })
}

export function queryUserRealname(data) {
  return request({
    url: '/dnsr1/user-tenant/realname/query',
    method: 'post',
    // The provider has a 20-second deadline; allow time for the server response.
    timeout: 30000,
    hideErrorMessage: true,
    headers: { repeatSubmit: false },
    data
  })
}

export function getSubstationCapabilities() {
  return request({
    url: '/dnsr1/user-tenant/substation/capabilities',
    method: 'get'
  })
}

export function checkSubstationCapability(capability) {
  return request({
    url: '/dnsr1/user-tenant/substation/capabilities/' + capability + '/check',
    method: 'get'
  })
}

export function listTenant(query) {
  return request({
    url: '/dnsr1/user-tenant/admin/tenants/list',
    method: 'get',
    params: query
  })
}

export function addTenant(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/tenants',
    method: 'post',
    data
  })
}

export function updateTenant(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/tenants',
    method: 'put',
    data
  })
}

export function delTenant(id) {
  return request({
    url: '/dnsr1/user-tenant/admin/tenants/' + id,
    method: 'delete'
  })
}

export function listUserProfile(query) {
  return request({
    url: '/dnsr1/user-tenant/admin/profiles/list',
    method: 'get',
    params: query
  })
}

export function listUserSelect(query) {
  return request({
    url: '/dnsr1/user-tenant/admin/users/select',
    method: 'get',
    params: query
  })
}

export function quickCreateUserProfile(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/profiles/quick-create',
    method: 'post',
    data
  })
}

export function updateUserProfile(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/profiles',
    method: 'put',
    data
  })
}

export function resetUserPassword(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/profiles/reset-password',
    method: 'put',
    data
  })
}

export function delUserProfile(userId) {
  return request({
    url: '/dnsr1/user-tenant/admin/profiles/' + userId,
    method: 'delete'
  })
}

export function listMemberGroup(query) {
  return request({
    url: '/dnsr1/user-tenant/admin/member-groups/list',
    method: 'get',
    params: query
  })
}

export function addMemberGroup(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/member-groups',
    method: 'post',
    data
  })
}

export function updateMemberGroup(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/member-groups',
    method: 'put',
    data
  })
}

export function delMemberGroup(id) {
  return request({
    url: '/dnsr1/user-tenant/admin/member-groups/' + id,
    method: 'delete'
  })
}

export function listUserMember(query) {
  return request({
    url: '/dnsr1/user-tenant/admin/user-members/list',
    method: 'get',
    params: query
  })
}

export function assignUserMember(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/user-members/assign',
    method: 'post',
    data
  })
}

export function listRealnameConfig(query) {
  return request({
    url: '/dnsr1/user-tenant/admin/realname-config/list',
    method: 'get',
    params: query
  })
}

export function saveRealnameConfig(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/realname-config',
    method: 'post',
    data
  })
}

export function listSiteMessage(query) {
  return request({
    url: '/dnsr1/user-tenant/admin/messages/list',
    method: 'get',
    params: query
  })
}

export function sendSiteMessage(data) {
  return request({
    url: '/dnsr1/user-tenant/admin/messages',
    method: 'post',
    data
  })
}
