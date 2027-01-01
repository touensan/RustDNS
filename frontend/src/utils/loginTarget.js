const INVALID_LOGIN_TARGETS = [
  '/',
  '/portal',
  '/login',
  '/register',
  '/forgot',
  '/maintenance',
  '/401',
  '/404',
  '/redirect'
]

export function normalizeLoginTarget(value, fallback = '/index') {
  let redirect = typeof value === 'string' ? value.trim() : ''
  try {
    redirect = decodeURIComponent(redirect)
  } catch (error) {
    redirect = ''
  }
  const path = redirect.split(/[?#]/)[0]
  if (!redirect || !/^\/(?!\/)/.test(redirect) || INVALID_LOGIN_TARGETS.includes(path)) {
    return fallback
  }
  return redirect
}
