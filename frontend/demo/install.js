// 拦住本站接口请求，由 api.js 在浏览器里回答，任何数据都不会发往服务器。
const ROOT = '__DEMO_BASE__', API = '/prod-api'
// axios 和上传组件都走 XMLHttpRequest，所以在这一层替换。
const NativeXHR = window.XMLHttpRequest
window.XMLHttpRequest = class extends NativeXHR {
  open(method, url, ...rest) {
    const at = new URL(url, location.href)
    this.demo = at.origin === location.origin && at.pathname.startsWith(API + '/') ? { method: method.toUpperCase(), at } : null
    // 仍打开一个本地空地址，让请求头等原生方法可以正常调用，但不会发送。
    super.open(method, this.demo ? 'data:,' : url, ...rest)
  }
  send(body) {
    if (!this.demo) return super.send(body)
    const { method, at } = this.demo
    let data = body
    if (typeof body === 'string') { try { data = JSON.parse(body) } catch { data = Object.fromEntries(new URLSearchParams(body)) } }
    setTimeout(() => {
      if (this.demo.aborted) return
      const binary = ['blob', 'arraybuffer'].includes(this.responseType)
      const text = binary ? '演示站不生成真实文件\n' : JSON.stringify(dispatch(method, at.pathname.slice(API.length), Object.fromEntries(at.searchParams), data))
      const value = binary ? new Blob([text], { type: 'text/plain' }) : this.responseType === 'json' ? JSON.parse(text) : text
      const set = (key, v) => Object.defineProperty(this, key, { configurable: true, value: v })
      set('readyState', 4); set('status', 200); set('statusText', 'OK'); set('response', value); set('responseURL', at.href)
      if (!binary) set('responseText', text)
      for (const type of ['readystatechange', 'load', 'loadend']) this.dispatchEvent(new ProgressEvent(type))
    }, 90)
  }
  abort() { if (this.demo) this.demo.aborted = true; else super.abort() }
  getAllResponseHeaders() { return this.demo ? 'content-type: application/json\r\n' : super.getAllResponseHeaders() }
  getResponseHeader(name) { return this.demo ? (/^content-type$/i.test(name) ? 'application/json' : null) : super.getResponseHeader(name) }
}
const nativeFetch = window.fetch.bind(window)
window.fetch = async (input, init = {}) => {
  const url = new URL(input instanceof Request ? input.url : input, location.href)
  if (url.origin !== location.origin || !url.pathname.startsWith(API + '/')) return nativeFetch(input, init)
  return new Response(JSON.stringify(dispatch((init.method || 'GET').toUpperCase(), url.pathname.slice(API.length), Object.fromEntries(url.searchParams), init.body && JSON.parse(init.body))), { headers: { 'Content-Type': 'application/json' } })
}
// 首次打开默认已登录，退出后可用任意账号密码再登录。
if (!sessionStorage.getItem('rustdns.demo')) {
  sessionStorage.setItem('rustdns.demo', '1')
  document.cookie = 'Admin-Token=demo; path=/'
}
// 项目页带子目录，把站内的根路径链接补上前缀。
const fixLink = e => {
  const link = e.target.closest?.('a[href]')
  if (!link || link.origin !== location.origin || link.pathname.startsWith(ROOT)) return
  link.href = ROOT + link.pathname.slice(1) + link.search + link.hash
}
// pointerdown 让中键、右键新标签打开也走对地址
for (const type of ['pointerdown', 'click']) document.addEventListener(type, fixLink, true)

function banner() {
  const bar = document.createElement('aside')
  bar.id = 'demoBar'
  const items = [['官网', 'portal'], ['用户中心', 'account/console'], ['管理后台', 'index']]
  bar.innerHTML = '<b>演示站</b><span>数据虚构，刷新即还原</span>' + items.map(([name, to]) => `<a href="${ROOT + to}">${name}</a>`).join('') + '<a href="https://github.com/touensan/RustDNS">GitHub</a><button type="button" aria-label="收起演示提示">×</button>'
  // 手机上先收成一小块，免得盖住底部按钮
  if (matchMedia('(max-width:640px)').matches) bar.className = 'small'
  bar.querySelector('b').onclick = () => bar.classList.toggle('small')
  bar.querySelector('button').onclick = () => bar.remove()
  const css = document.createElement('style')
  css.textContent = '#demoBar{position:fixed;left:50%;bottom:12px;transform:translateX(-50%);z-index:1900;display:flex;align-items:center;gap:12px;padding:7px 8px 7px 14px;border-radius:10px;background:#1f242b;color:#eceef1;font:13px/20px system-ui,sans-serif;white-space:nowrap;box-shadow:0 4px 18px #0003}#demoBar a{color:#c3c8cf;text-decoration:none}#demoBar a:hover,#demoBar a[aria-current]{color:#fff}#demoBar a[aria-current]{font-weight:600}#demoBar span{color:#9aa1ab}#demoBar button{width:26px;height:26px;border:0;border-radius:6px;background:none;color:inherit;font-size:16px;cursor:pointer}#demoBar button:hover{background:#ffffff1f}@media(max-width:640px){#demoBar{bottom:84px;gap:10px;font-size:12px;padding-left:10px}#demoBar span{display:none}#demoBar.small{left:0;transform:none;padding:5px 10px;border-radius:0 8px 8px 0}#demoBar.small>:not(b){display:none}}@media print{#demoBar{display:none}}'
  document.head.append(css)
  document.body.append(bar)
  const mark = () => {
    const path = location.pathname.slice(ROOT.length), at = /^(portal)?$/.test(path) ? 0 : path.startsWith('account') ? 1 : 2
    bar.querySelectorAll('a').forEach((a, i) => i === at ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current'))
  }
  mark()
  for (const name of ['pushState', 'replaceState']) { const old = history[name]; history[name] = function (...args) { const r = old.apply(this, args); mark(); return r } }
  addEventListener('popstate', mark)
}
document.addEventListener('DOMContentLoaded', banner)
