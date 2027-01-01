import request from '@/utils/request'

const INTEGRATION_TEST_TIMEOUT = 70000

export function testEpay(data) {
  return request({
    url: '/dnsr1/integration-test/epay',
    method: 'post',
    data: data || {},
    timeout: INTEGRATION_TEST_TIMEOUT
  })
}

export function testSmtp(data) {
  return request({
    url: '/dnsr1/integration-test/smtp',
    method: 'post',
    data: data || {},
    timeout: INTEGRATION_TEST_TIMEOUT
  })
}

export function testAiReviewMail(data) {
  return request({
    url: '/dnsr1/integration-test/ai-review-mail',
    method: 'post',
    data: data || {},
    timeout: INTEGRATION_TEST_TIMEOUT
  })
}

export function testBtPanel(data) {
  return request({
    url: '/dnsr1/integration-test/bt-panel',
    method: 'post',
    data: data || {},
    timeout: INTEGRATION_TEST_TIMEOUT
  })
}

export function testAggregateDns(data) {
  return request({
    url: '/dnsr1/integration-test/aggregate-dns',
    method: 'post',
    data: data || {},
    timeout: INTEGRATION_TEST_TIMEOUT
  })
}

export function testRiskDetection(data) {
  return request({
    url: '/dnsr1/integration-test/risk-detection',
    method: 'post',
    data: data || {},
    timeout: INTEGRATION_TEST_TIMEOUT
  })
}

export function testCdnfly(data) {
  return request({
    url: '/dnsr1/integration-test/cdnfly',
    method: 'post',
    data: data || {},
    timeout: INTEGRATION_TEST_TIMEOUT
  })
}

export function listIntegrationTestLog(query) {
  return request({
    url: '/dnsr1/integration-test/logs',
    method: 'get',
    params: query
  })
}
