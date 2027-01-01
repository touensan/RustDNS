export function isValidIpv4(value) {
  const parts = String(value || '').split('.')
  if (parts.length !== 4) return false
  return parts.every(part => /^(0|[1-9]\d{0,2})$/.test(part) && Number(part) <= 255)
}

export function isValidDnsOriginInput(value) {
  let target = String(value || '').trim()
  if (!target) return false

  if (/^https?:\/\//i.test(target)) {
    try {
      target = new URL(target).hostname
    } catch (error) {
      return false
    }
  } else {
    const slash = target.indexOf('/')
    if (slash >= 0) target = target.slice(0, slash)
    const colon = target.lastIndexOf(':')
    if (colon > 0 && target.indexOf(':') === colon) {
      const port = target.slice(colon + 1)
      if (!/^\d+$/.test(port) || Number(port) < 1 || Number(port) > 65535) return false
      target = target.slice(0, colon)
    }
  }

  target = target.replace(/^\[|\]$/g, '').replace(/\.$/, '')
  return !/^[0-9.]+$/.test(target) || isValidIpv4(target)
}
