const DATABASE_NAME = 'dnsr1-remembered-login'
const DATABASE_VERSION = 1
const STORE_NAME = 'credentials'
const DEVICE_KEY_ENTRY = 'device-key'
const COMPAT_DEVICE_KEY_ENTRY = 'compat-device-key'
const PASSWORD_ENTRY = 'password'

function supportsDeviceStorage() {
  return typeof window !== 'undefined' &&
    window.indexedDB &&
    typeof window.TextEncoder === 'function' &&
    typeof window.TextDecoder === 'function'
}

function supportsSecureDeviceStorage() {
  return supportsDeviceStorage() &&
    window.crypto &&
    window.crypto.subtle
}

function openDatabase() {
  return new Promise((resolve, reject) => {
    const request = window.indexedDB.open(DATABASE_NAME, DATABASE_VERSION)
    request.onupgradeneeded = event => {
      const database = event.target.result
      if (!database.objectStoreNames.contains(STORE_NAME)) {
        database.createObjectStore(STORE_NAME)
      }
    }
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error || new Error('无法打开设备凭据存储'))
    request.onblocked = () => reject(new Error('设备凭据存储正在被占用'))
  })
}

function readEntry(database, key) {
  return new Promise((resolve, reject) => {
    const request = database.transaction(STORE_NAME, 'readonly').objectStore(STORE_NAME).get(key)
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error || new Error('无法读取设备凭据'))
  })
}

function writeEntry(database, key, value) {
  return new Promise((resolve, reject) => {
    const transaction = database.transaction(STORE_NAME, 'readwrite')
    transaction.objectStore(STORE_NAME).put(value, key)
    transaction.oncomplete = () => resolve()
    transaction.onerror = () => reject(transaction.error || new Error('无法保存设备凭据'))
    transaction.onabort = () => reject(transaction.error || new Error('设备凭据保存已中止'))
  })
}

function deleteEntries(database, keys) {
  return new Promise((resolve, reject) => {
    const transaction = database.transaction(STORE_NAME, 'readwrite')
    const store = transaction.objectStore(STORE_NAME)
    keys.forEach(key => store.delete(key))
    transaction.oncomplete = () => resolve()
    transaction.onerror = () => reject(transaction.error || new Error('无法清除设备凭据'))
    transaction.onabort = () => reject(transaction.error || new Error('设备凭据清除已中止'))
  })
}

async function getOrCreateDeviceKey(database) {
  const stored = await readEntry(database, DEVICE_KEY_ENTRY)
  const existing = await importDeviceKey(stored)
  if (existing) return existing
  const key = await window.crypto.subtle.generateKey(
    { name: 'AES-GCM', length: 256 },
    true,
    ['encrypt', 'decrypt']
  )
  const raw = await window.crypto.subtle.exportKey('raw', key)
  await writeEntry(database, DEVICE_KEY_ENTRY, {
    version: 2,
    format: 'raw',
    bytes: Array.from(new Uint8Array(raw))
  })
  return key
}

async function importDeviceKey(stored) {
  if (!stored) return null
  // Keep G185 credentials readable in browsers that persisted CryptoKey objects correctly.
  if (stored.type === 'secret' && stored.algorithm && stored.algorithm.name === 'AES-GCM') {
    return stored
  }
  if (stored.version !== 2 || stored.format !== 'raw' || !Array.isArray(stored.bytes) || !stored.bytes.length) {
    return null
  }
  return window.crypto.subtle.importKey(
    'raw',
    new Uint8Array(stored.bytes),
    { name: 'AES-GCM' },
    false,
    ['encrypt', 'decrypt']
  )
}

function randomBytes(length) {
  const bytes = new Uint8Array(length)
  if (window.crypto && typeof window.crypto.getRandomValues === 'function') {
    return window.crypto.getRandomValues(bytes)
  }
  for (let index = 0; index < length; index += 1) {
    bytes[index] = Math.floor(Math.random() * 256)
  }
  return bytes
}

async function getOrCreateCompatibleKey(database) {
  const stored = await readEntry(database, COMPAT_DEVICE_KEY_ENTRY)
  if (stored && stored.version === 1 && Array.isArray(stored.bytes) && stored.bytes.length >= 16) {
    return new Uint8Array(stored.bytes)
  }
  const key = randomBytes(32)
  await writeEntry(database, COMPAT_DEVICE_KEY_ENTRY, {
    version: 1,
    bytes: Array.from(key)
  })
  return key
}

async function readCompatibleKey(database) {
  const stored = await readEntry(database, COMPAT_DEVICE_KEY_ENTRY)
  if (!stored || stored.version !== 1 || !Array.isArray(stored.bytes) || stored.bytes.length < 16) {
    return null
  }
  return new Uint8Array(stored.bytes)
}

function compatibleTransform(input, key, username) {
  const userBytes = new window.TextEncoder().encode(username || 'dnsr1')
  const output = new Uint8Array(input.length)
  let rolling = 97
  for (let index = 0; index < input.length; index += 1) {
    rolling = (rolling + key[index % key.length] + userBytes[index % userBytes.length] + index * 17) & 255
    output[index] = input[index] ^ rolling
  }
  return output
}

async function saveCompatiblePassword(database, username, password) {
  const key = await getOrCreateCompatibleKey(database)
  const plain = new window.TextEncoder().encode(password)
  await writeEntry(database, PASSWORD_ENTRY, {
    version: 3,
    mode: 'compatible',
    username,
    cipher: Array.from(compatibleTransform(plain, key, username))
  })
}

async function loadCompatiblePassword(database, stored) {
  const key = await readCompatibleKey(database)
  if (!key) return ''
  const plain = compatibleTransform(new Uint8Array(stored.cipher || []), key, stored.username)
  return new window.TextDecoder().decode(plain)
}

export function rememberedPasswordStorageMode() {
  if (supportsSecureDeviceStorage()) return 'secure'
  if (supportsDeviceStorage()) return 'compatible'
  return 'unavailable'
}

export async function saveRememberedPassword(username, password) {
  if (!supportsDeviceStorage() || !username || !password) return false
  let database
  try {
    database = await openDatabase()
    if (!supportsSecureDeviceStorage()) {
      await saveCompatiblePassword(database, username, password)
      return true
    }
    const key = await getOrCreateDeviceKey(database)
    const iv = window.crypto.getRandomValues(new Uint8Array(12))
    const encoder = new window.TextEncoder()
    const cipher = await window.crypto.subtle.encrypt(
      { name: 'AES-GCM', iv, additionalData: encoder.encode(username) },
      key,
      encoder.encode(password)
    )
    await writeEntry(database, PASSWORD_ENTRY, {
      version: 2,
      mode: 'secure',
      username,
      iv: Array.from(iv),
      cipher: Array.from(new Uint8Array(cipher))
    })
    return true
  } catch (error) {
    return false
  } finally {
    if (database) database.close()
  }
}

export async function loadRememberedCredentials(username = '') {
  if (!supportsDeviceStorage()) return null
  let database
  try {
    database = await openDatabase()
    const stored = await readEntry(database, PASSWORD_ENTRY)
    if (!stored || !stored.username || (username && stored.username !== username)) return null
    if (stored.version === 3 && stored.mode === 'compatible') {
      return {
        username: stored.username,
        password: await loadCompatiblePassword(database, stored)
      }
    }
    if (!supportsSecureDeviceStorage() || ![1, 2].includes(stored.version)) return null
    const key = await importDeviceKey(await readEntry(database, DEVICE_KEY_ENTRY))
    if (!key) return null
    const encoder = new window.TextEncoder()
    const plain = await window.crypto.subtle.decrypt(
      {
        name: 'AES-GCM',
        iv: new Uint8Array(stored.iv),
        additionalData: encoder.encode(stored.username)
      },
      key,
      new Uint8Array(stored.cipher)
    )
    return {
      username: stored.username,
      password: new window.TextDecoder().decode(plain)
    }
  } catch (error) {
    return null
  } finally {
    if (database) database.close()
  }
}

export async function loadRememberedPassword(username) {
  const credentials = await loadRememberedCredentials(username)
  return credentials ? credentials.password : ''
}

export async function forgetRememberedPassword() {
  if (!supportsDeviceStorage()) return false
  let database
  try {
    database = await openDatabase()
    await deleteEntries(database, [PASSWORD_ENTRY, DEVICE_KEY_ENTRY, COMPAT_DEVICE_KEY_ENTRY])
    return true
  } catch (error) {
    return false
  } finally {
    if (database) database.close()
  }
}

export async function saveToBrowserPasswordManager(username, password) {
  if (typeof window === 'undefined' || !window.isSecureContext ||
      typeof window.PasswordCredential !== 'function' ||
      !window.navigator || !window.navigator.credentials ||
      typeof window.navigator.credentials.store !== 'function') {
    return false
  }
  try {
    const credential = new window.PasswordCredential({
      id: username,
      name: username,
      password
    })
    await window.navigator.credentials.store(credential)
    return true
  } catch (error) {
    return false
  }
}
