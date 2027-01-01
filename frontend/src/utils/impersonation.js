import { getToken, setToken } from '@/utils/auth'

const STORAGE_KEY = 'dnsr1-admin-impersonation'

export function getImpersonation() {
  try {
    return JSON.parse(window.sessionStorage.getItem(STORAGE_KEY) || 'null')
  } catch (e) {
    return null
  }
}

export function startImpersonation(target) {
  const session = {
    originalToken: getToken(),
    returnPath: window.location.pathname + window.location.search,
    userId: target.userId,
    userName: target.userName,
    nickName: target.nickName || ''
  }
  window.sessionStorage.setItem(STORAGE_KEY, JSON.stringify(session))
  setToken(target.token)
  return session
}

export function exitImpersonation() {
  const session = getImpersonation()
  if (!session || !session.originalToken) return null
  setToken(session.originalToken)
  window.sessionStorage.removeItem(STORAGE_KEY)
  return session
}

export function clearImpersonation() {
  window.sessionStorage.removeItem(STORAGE_KEY)
}
