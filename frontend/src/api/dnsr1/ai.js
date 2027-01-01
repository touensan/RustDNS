import request from '@/utils/request'

function jsonPayload(data) {
  return JSON.stringify(data || {})
}

export function getAiOverview() {
  return request({
    url: '/dnsr1/ai/admin/overview',
    method: 'get',
    timeout: 20000
  })
}

export function listAiTask(query) {
  return request({
    url: '/dnsr1/ai/admin/tasks/list',
    method: 'get',
    params: query,
    timeout: 20000
  })
}

export function listAiTaskDomain(query) {
  return request({
    url: '/dnsr1/ai/admin/tasks/domain-list',
    method: 'get',
    params: query
  })
}

export function listAiDomain(query) {
  return request({
    url: '/dnsr1/ai/admin/domains/list',
    method: 'get',
    params: query,
    timeout: 30000
  })
}

export function listAiDomainUrl(query) {
  return request({
    url: '/dnsr1/ai/admin/domains/urls',
    method: 'get',
    params: query,
    timeout: 30000
  })
}

export function updateAiDomainReviewEnabled(data) {
  return request({
    url: '/dnsr1/ai/admin/domains/review-enabled',
    method: 'put',
    data: jsonPayload(data)
  })
}

export function deleteAiDomain(host) {
  return request({
    url: '/dnsr1/ai/admin/domains',
    method: 'delete',
    params: { host }
  })
}

export function listAiSnapshot(query) {
  return request({
    url: '/dnsr1/ai/admin/snapshots/list',
    method: 'get',
    params: query,
    timeout: 30000
  })
}

export function listAiSnapshotDomain(query) {
  return request({
    url: '/dnsr1/ai/admin/snapshots/domain-list',
    method: 'get',
    params: query,
    timeout: 30000
  })
}

export function getAiSnapshotRenderEnv() {
  return request({
    url: '/dnsr1/ai/admin/snapshots/render-env',
    method: 'get',
    timeout: 90000
  })
}

export function repairAiSnapshotRenderEnv() {
  return request({
    url: '/dnsr1/ai/admin/snapshots/render-env/repair',
    method: 'post',
    timeout: 720000
  })
}

export function getAiSnapshotStorageOverview() {
  return request({
    url: '/dnsr1/ai/admin/snapshots/storage-overview',
    method: 'get'
  })
}

export function getAiSnapshotArtifact(snapshotId, resource) {
  return request({
    url: `/dnsr1/ai/admin/snapshots/${snapshotId}/artifact`,
    method: 'get',
    params: { resource },
    responseType: 'blob',
    timeout: 30000,
    hideErrorMessage: true
  })
}

export function deleteAiSnapshot(ids) {
  return request({
    url: `/dnsr1/ai/admin/snapshots/${ids}`,
    method: 'delete'
  })
}

export function reviewAiTask(taskId, data) {
  return request({
    url: `/dnsr1/ai/admin/tasks/${taskId}/review`,
    method: 'post',
    data
  })
}

export function refreshAiDomainSummary(data) {
  return request({
    url: '/dnsr1/ai/admin/domain-summary/refresh',
    method: 'post',
    data: jsonPayload(data),
    timeout: 90000
  })
}

export function listAiCommanderLogs(query) {
  return request({
    url: '/dnsr1/ai/admin/commander/logs',
    method: 'get',
    params: query
  })
}

export function getAiCommanderMemory(query) {
  return request({
    url: '/dnsr1/ai/admin/commander/memory',
    method: 'get',
    params: query
  })
}

export function testAiDetection(data) {
  return request({
    url: '/dnsr1/ai/admin/test',
    method: 'post',
    data: jsonPayload(data),
    timeout: 90000
  })
}

export function listAiSample(query) {
  return request({
    url: '/dnsr1/ai/admin/samples/list',
    method: 'get',
    params: query
  })
}

export function addAiSample(data) {
  return request({
    url: '/dnsr1/ai/admin/samples',
    method: 'post',
    data: jsonPayload(data)
  })
}

export function updateAiSample(data) {
  return request({
    url: '/dnsr1/ai/admin/samples',
    method: 'put',
    data: jsonPayload(data)
  })
}

export function updateAiSampleStatus(id, data) {
  return request({
    url: `/dnsr1/ai/admin/samples/${id}/status`,
    method: 'put',
    data: jsonPayload(data)
  })
}

export function deleteAiSample(id) {
  return request({
    url: `/dnsr1/ai/admin/samples/${id}`,
    method: 'delete'
  })
}

export function generateAiSample(data) {
  return request({
    url: '/dnsr1/ai/admin/samples/generate',
    method: 'post',
    data: jsonPayload(data),
    timeout: 90000
  })
}

export function listAiAssistantSessions(query) {
  return request({
    url: '/dnsr1/ai/admin/assistant/sessions',
    method: 'get',
    params: query
  })
}

export function createAiAssistantSession(data) {
  return request({
    url: '/dnsr1/ai/admin/assistant/sessions',
    method: 'post',
    data: jsonPayload(data)
  })
}

export function listAiAssistantMessages(sessionId) {
  return request({
    url: `/dnsr1/ai/admin/assistant/sessions/${sessionId}/messages`,
    method: 'get'
  })
}

export function sendAiAssistantMessage(data) {
  return request({
    url: '/dnsr1/ai/admin/assistant/chat',
    method: 'post',
    data: jsonPayload(data),
    timeout: 90000,
    headers: {
      interval: 2000
    }
  })
}

export function deleteAiAssistantSession(sessionId) {
  return request({
    url: `/dnsr1/ai/admin/assistant/sessions/${sessionId}`,
    method: 'delete'
  })
}
