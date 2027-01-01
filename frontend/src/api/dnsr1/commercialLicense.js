import request from '@/utils/request'

export function getCommercialLicenseStatus() {
  return request({ url: '/dnsr1/commercial-license/status', method: 'get' })
}

export function activateCommercialLicense(licenseKey) {
  return request({ url: '/dnsr1/commercial-license/activate', method: 'post', data: { licenseKey } })
}

export function refreshCommercialLicense() {
  return request({ url: '/dnsr1/commercial-license/refresh', method: 'post' })
}

export function deactivateCommercialLicense(reason) {
  return request({ url: '/dnsr1/commercial-license/deactivate', method: 'post', data: { reason } })
}

export function getUpdateEntitlement() {
  return request({ url: '/dnsr1/commercial-license/update-entitlement', method: 'get' })
}
