import request from '@/utils/request'

export function createUserRiskTask(data) {
  return request({
    url: '/dnsr1/risk/tasks',
    method: 'post',
    data
  })
}

export function queueUserRiskTask(data) {
  return request({
    url: '/dnsr1/risk/tasks/queue',
    method: 'post',
    data
  })
}

export function listUserRiskTask(query) {
  return request({
    url: '/dnsr1/risk/tasks/list',
    method: 'get',
    params: query
  })
}

export function getUserRiskTask(id) {
  return request({
    url: '/dnsr1/risk/tasks/' + id,
    method: 'get'
  })
}

export function pollUserRiskModel(id) {
  return request({
    url: '/dnsr1/risk/tasks/' + id + '/model/poll',
    method: 'post'
  })
}

export function listUserRiskEvidence(query) {
  return request({
    url: '/dnsr1/risk/evidence/list',
    method: 'get',
    params: query
  })
}

export function getUserPauseEvidence(recordId) {
  return request({
    url: '/dnsr1/risk/pause-evidence/' + recordId,
    method: 'get'
  })
}

export function listRiskRule(query) {
  return request({
    url: '/dnsr1/risk/admin/rules/list',
    method: 'get',
    params: query
  })
}

export function getRiskRule(id) {
  return request({
    url: '/dnsr1/risk/admin/rules/' + id,
    method: 'get'
  })
}

export function addRiskRule(data) {
  return request({
    url: '/dnsr1/risk/admin/rules',
    method: 'post',
    data
  })
}

export function updateRiskRule(data) {
  return request({
    url: '/dnsr1/risk/admin/rules',
    method: 'put',
    data
  })
}

export function delRiskRule(id) {
  return request({
    url: '/dnsr1/risk/admin/rules/' + id,
    method: 'delete'
  })
}

export function listRiskTask(query) {
  return request({
    url: '/dnsr1/risk/admin/tasks/list',
    method: 'get',
    params: query
  })
}

export function getRiskTask(id) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id,
    method: 'get'
  })
}

export function addRiskTask(data) {
  return request({
    url: '/dnsr1/risk/admin/tasks',
    method: 'post',
    data
  })
}

export function runRiskRules(id) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id + '/rules/run',
    method: 'post'
  })
}

export function submitRiskModel(id) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id + '/model/submit',
    method: 'post'
  })
}

export function pollRiskModel(id) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id + '/model/poll',
    method: 'post'
  })
}

export function autoDisposeRiskTask(id) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id + '/auto-dispose',
    method: 'post'
  })
}

export function disposeRiskTask(id, data) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id + '/dispose',
    method: 'post',
    data
  })
}

export function reviewRiskTask(id, data) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id + '/review',
    method: 'post',
    data
  })
}

export function delRiskTask(id) {
  return request({
    url: '/dnsr1/risk/admin/tasks/' + id,
    method: 'delete'
  })
}

export function listRiskEvidence(query) {
  return request({
    url: '/dnsr1/risk/admin/evidence/list',
    method: 'get',
    params: query
  })
}

export function getAdminPauseEvidence(recordId) {
  return request({
    url: '/dnsr1/risk/admin/pause-evidence/' + recordId,
    method: 'get'
  })
}

export function previewPauseEvidenceArtifact(evidenceId, resource) {
  return request({
    url: '/dnsr1/risk/admin/pause-evidence/artifacts/' + evidenceId,
    method: 'get',
    params: { resource },
    responseType: 'blob',
    hideErrorMessage: true
  })
}

export function listRiskDispositionLog(query) {
  return request({
    url: '/dnsr1/risk/admin/disposition-logs/list',
    method: 'get',
    params: query
  })
}
