import defaultSettings from '@/settings'

export const DEFAULT_OG_IMAGE = '/static/rustdns-network.svg'

function clean(value) {
  return String(value || '').trim()
}

function firstText(...values) {
  for (const value of values) {
    const text = clean(value)
    if (text) return text
  }
  return ''
}

function siteSeo(site) {
  const name = firstText(site.name, site.siteName, defaultSettings.title)
  const subtitle = firstText(site.title, site.siteTitle, defaultSettings.title)
  const description = firstText(site.description, site.siteDescription, site.portalIntro, site.sitePortalIntro, `${name} 提供二级域名注册、解析和管理服务。`)
  const keywords = firstText(site.keywords, site.siteKeywords, name)
  const image = firstText(site.ogImage, site.siteOgImage, DEFAULT_OG_IMAGE)
  return { name, title: subtitle, subtitle, description, keywords, image }
}

function ensureMeta(attr, key) {
  if (typeof document === 'undefined') return null
  let node = document.head.querySelector(`meta[${attr}="${key}"]`)
  if (!node) {
    node = document.createElement('meta')
    node.setAttribute(attr, key)
    document.head.appendChild(node)
  }
  return node
}

function setMeta(attr, key, value) {
  const node = ensureMeta(attr, key)
  if (node) node.setAttribute('content', clean(value))
}

function routeMetaTitle(route) {
  return clean(route && route.meta && route.meta.title)
}

function joinTitle(primary, suffix) {
  const left = clean(primary)
  const right = clean(suffix)
  if (left && right && left !== right) {
    return `${left} - ${right}`
  }
  return left || right || clean(defaultSettings.title)
}

function isPublicHomeRoute(route) {
  if (!route) return false
  return route.path === '/' || route.path === '/portal' || (route.meta && route.meta.preview)
}

export function buildSeoTitle(route, site) {
  const seo = siteSeo(site || {})
  const routeTitle = routeMetaTitle(route)
  if (!routeTitle || isPublicHomeRoute(route)) {
    return joinTitle(seo.name, seo.subtitle)
  }
  // 登录、控制台和管理页面沿用当前访问域名的独立品牌；未识别到分站时才回退系统品牌。
  return joinTitle(routeTitle, seo.name)
}

export function applySeoForRoute(route, site) {
  if (typeof document === 'undefined') return
  const seo = siteSeo(site || {})
  const title = buildSeoTitle(route, site || {})
  document.title = title
  setMeta('name', 'description', seo.description)
  setMeta('name', 'keywords', seo.keywords)
  setMeta('property', 'og:title', title)
  setMeta('property', 'og:description', seo.description)
  setMeta('property', 'og:image', seo.image)
  setMeta('property', 'og:type', 'website')
  setMeta('property', 'og:site_name', seo.name)
  setMeta('property', 'og:url', typeof window === 'undefined' ? '' : window.location.href)
  setMeta('name', 'twitter:card', 'summary_large_image')
  setMeta('name', 'twitter:title', title)
  setMeta('name', 'twitter:description', seo.description)
  setMeta('name', 'twitter:image', seo.image)
}
