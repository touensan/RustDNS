import request from '@/utils/request'

export function getCdnflyMonitorOverview(query) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/overview',
    method: 'get',
    params: query
  })
}

export function listCdnflyAccessLog(query) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-logs',
    method: 'get',
    params: query
  })
}

export function listLocalCdnflyAccessLog(query) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-logs/local',
    method: 'get',
    params: query
  })
}

export function listCdnflySite(query) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/sites',
    method: 'get',
    params: query
  })
}

export function listCdnflyUrlStats(query) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/url-stats',
    method: 'get',
    params: query
  })
}

export function listCdnflyBlackIp(query) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/black-ips',
    method: 'get',
    params: query
  })
}

export function listCdnflyJob(query) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/jobs',
    method: 'get',
    params: query
  })
}

export function unlockCdnflyIp(data) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/unlock-ip',
    method: 'post',
    data: data
  })
}

export function requestCdnflyAccessLogDownload(data) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-download',
    method: 'post',
    data: data
  })
}

export function requestRecentCdnflyAccessLogDownloads(data) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-download/recent',
    method: 'post',
    data: data,
    timeout: 30000
  })
}

export function syncLatestCdnflyAccessLogs(data) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-sync/latest',
    method: 'post',
    data: data,
    timeout: 120000
  })
}

export function syncCdnflyAccessLogRange(data) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-sync/range',
    method: 'post',
    data: data,
    timeout: 180000
  })
}

export function enqueueCdnflyAccessLogSync(data, options = {}) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-sync/enqueue',
    method: 'post',
    data: data,
    timeout: options.timeout || 30000,
    hideErrorMessage: options.silent === true
  })
}

export function getCdnflyAccessLogSyncQueue() {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-sync/queue',
    method: 'get'
  })
}

export function importCdnflyAccessLogTask(taskId) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-import/' + taskId,
    method: 'post',
    timeout: 60000
  })
}

export function importCompletedCdnflyAccessLogTasks(data) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/access-log-import/completed',
    method: 'post',
    data: data,
    timeout: 300000
  })
}

export function downloadCdnflyAccessLog(taskId) {
  return request({
    url: '/dnsr1/cdnfly/admin/monitor/download-access-log/' + taskId,
    method: 'get',
    responseType: 'blob',
    timeout: 60000
  })
}
