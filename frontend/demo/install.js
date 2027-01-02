// 拦住本站接口请求，由 api.js 在浏览器里回答，任何数据都不会发往服务器。
const API = '/prod-api', STORE = 'rustdns.demo'
const at = () => location.pathname.slice(ROOT.length).replace(/^index\.html$/, '')

// ---- 演示数据存在本机浏览器里，翻页、刷新、跳去收银台再回来都不会丢，点“还原”或过一天后重来 ----
function load(text) {
  try {
    const saved = JSON.parse(text)
    if (saved.build === BUILD && Date.now() - saved.time < DAY) Object.assign(db, saved.db)
  } catch { /* 没有存过，或浏览器不让存 */ }
}
function save() {
  try { localStorage.setItem(STORE, JSON.stringify({ build: BUILD, time: Date.now(), db })) } catch { /* 隐私模式下只在当前页有效 */ }
}
try { load(localStorage.getItem(STORE)) } catch { /* 浏览器不让读 */ }
addEventListener('storage', e => { if (e.key === STORE && e.newValue) load(e.newValue) })

const bearer = value => String(value || '').replace(/^Bearer\s+/i, '')
function answer(method, url, body, token) {
  const reply = dispatch(method, url.pathname.slice(API.length), Object.fromEntries(url.searchParams), body, bearer(token) || cookie())
  if (method !== 'GET') save()
  setTimeout(fill, 30)
  return reply
}
// axios 和上传组件都走 XMLHttpRequest，所以在这一层替换。
const NativeXHR = window.XMLHttpRequest
window.XMLHttpRequest = class extends NativeXHR {
  open(method, url, ...rest) {
    const at = new URL(url, location.href)
    this.demo = at.origin === location.origin && at.pathname.startsWith(API + '/') ? { method: method.toUpperCase(), at } : null
    // 仍打开一个本地空地址，让请求头等原生方法可以正常调用，但不会发送。
    super.open(method, this.demo ? 'data:,' : url, ...rest)
  }
  setRequestHeader(name, value) {
    if (this.demo && /^authorization$/i.test(name)) this.demo.token = value
    super.setRequestHeader(name, value)
  }
  send(body) {
    if (!this.demo) return super.send(body)
    const { method, at, token } = this.demo
    let data = body
    if (typeof body === 'string') { try { data = JSON.parse(body) } catch { data = Object.fromEntries(new URLSearchParams(body)) } }
    setTimeout(() => {
      if (this.demo.aborted) return
      const binary = ['blob', 'arraybuffer'].includes(this.responseType)
      const text = binary ? '演示站不生成真实文件\n' : JSON.stringify(answer(method, at, data, token))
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
  return new Response(JSON.stringify(answer((init.method || 'GET').toUpperCase(), url, init.body && JSON.parse(init.body))), { headers: { 'Content-Type': 'application/json' } })
}
// 项目页带子目录，把站内的根路径链接补上前缀。
const fixLink = e => {
  const link = e.target.closest?.('a[href]')
  if (!link || link.origin !== location.origin || link.pathname.startsWith(ROOT)) return
  link.href = ROOT + link.pathname.slice(1) + link.search + link.hash
}
// pointerdown 让中键、右键新标签打开也走对地址
for (const type of ['pointerdown', 'click']) document.addEventListener(type, fixLink, true)

// ---- 身份 ----
const cookie = () => document.cookie.match(/(?:^|;\s*)Admin-Token=([^;]*)/)?.[1] || ''
const who = () => db.users.find(u => 'demo-' + u.userId === cookie())
function enter(as) {
  const u = who()
  if (as === 'guest') document.cookie = 'Admin-Token=; path=/; max-age=0'
  // 已经以新注册的账号登录时，用户端页面继续用它
  else if (as === 'admin' ? !u?.admin : as === 'user' && (!u || u.admin)) document.cookie = 'Admin-Token=demo-' + (as === 'admin' ? 1 : 2) + '; path=/'
  try { sessionStorage.removeItem('dnsr1-admin-impersonation'); localStorage.removeItem('screen-lock') } catch { /* 浏览器不让存 */ }
}
function visit(to, as, prepare) {
  enter(as)
  if (prepare) { prepare(); save() }
  location.href = ROOT + to
}

// ---- 表单自动填好，访客直接点按钮 ----
const ACCOUNTS = { admin: ['admin', '管理员'], demo: ['demo', '普通用户'] }
let chosen
const fresh = 'user' + String(Date.now()).slice(-5)
const first = () => chosen || db.newcomer || (/^\/account/.test(new URLSearchParams(location.search).get('redirect') || '') ? 'demo' : 'admin')
const FIELDS = {
  'input[name=username]': first, 'input[name=password]': () => '123456', 'input[name$=captcha]': () => db.captcha,
  'input[name=register-username]': () => fresh, 'input[name=register-email]': () => fresh + '@example.com', 'input[name=register-password]': () => 'demo2027', 'input[name=register-confirm-password]': () => 'demo2027',
  'input[name=forgot-email]': () => 'demo@example.com', 'input[name=forgot-email-code]': () => db.mailCode, 'input[name=forgot-password]': () => 'demo2027', 'input[name=forgot-confirm-password]': () => 'demo2027',
  'input[name=realname-id-card]': () => '110101190001010000', '.realname-form .el-form-item:not(.realname-methods) input[maxlength="64"]': () => '演示用户',
  'input[placeholder=请输入兑换码]': () => db.codes.find(c => !c.usedBy.includes(who()?.userId))?.codeValue, '.lock-container input[type=password], .lock-screen input[type=password]': () => '123456',
}
const filled = new WeakMap()
function put(input, value) {
  filled.set(input, value)
  input.value = value
  input.dispatchEvent(new Event('input', { bubbles: true }))
}
function fill() {
  for (const [selector, value] of Object.entries(FIELDS)) {
    for (const input of document.querySelectorAll(selector)) {
      const v = value()
      // 访客自己改过的内容不动
      if (v && filled.get(input) !== v && (!input.value || input.value === filled.get(input))) put(input, v)
    }
  }
  const form = document.querySelector('.login .login-form')
  if (form && !form.querySelector('.demo-accounts')) {
    const box = document.createElement('div')
    box.className = 'demo-accounts'
    box.innerHTML = '<p>演示账号已填好，直接点登录。</p>' + Object.entries(ACCOUNTS).map(([id, [name, label]]) => `<button type="button" data-id="${id}">${label} ${name}</button>`).join('')
    const mark = () => box.querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', form.querySelector('input[name=username]')?.value === ACCOUNTS[b.dataset.id][0]))
    box.onclick = e => {
      const id = e.target.dataset.id
      if (!id) return
      chosen = ACCOUNTS[id][0]
      put(form.querySelector('input[name=username]'), chosen); put(form.querySelector('input[name=password]'), '123456'); mark()
    }
    form.addEventListener('input', mark)
    form.append(box); mark()
  }
}

// ---- 全部页面清单 ----
const labels = { '/system': '系统', '/monitor': '监控', '/logs': '日志', '/dns-config': '域名', '/record-admin': '解析', '/users': '用户', '/messages': '公告', '/finance': '资金' }
function pages(rows, parent = '') {
  return rows.flatMap(m => {
    const path = (m.path[0] === '/' ? '' : parent + '/') + m.path
    return SPARE.includes(path) ? [] : m.children ? pages(m.children, path) : [[m.meta.title, path.slice(1) + (m.query && !path.startsWith('/account') ? '?' + new URLSearchParams(JSON.parse(m.query)) : '')]]
  })
}
function directory() {
  const order = status => db.orders.find(o => o.status === status && o.userId === 2) || db.orders[0]
  const guide = () => { const u = who(); if (u) u.newUserGuideDismissed = 0; db.config['site.newUserGuideEnabled'] = '1' }
  const user = pages(USER_MENUS), admin = MENUS.filter(m => m.path !== '/account').map(m => [labels[m.path] || m.meta.title, pages(m.children || [], m.path)]).filter(g => g[1].length)
  return [
    ['官网', 'guest', [['首页', ''], ['简洁商务模板', 'portal?template=clean'], ['深色科技模板', 'portal?template=dark'], ['自定义首页', 'portal?template=custom'], ['API 文档', 'api-docs']]],
    ['登录与注册', 'guest', [['登录', 'login'], ['注册', 'register'], ['找回密码', 'forgot']]],
    ['用户中心', 'user', [...user, ['API 密钥', 'account/profile?tab=api'], ['修改密码', 'user/profile'], ['新用户引导', 'account/console', guide], ['支付成功', 'payment/return?out_trade_no=' + order(1).orderNo + '&trade_status=TRADE_SUCCESS&type=alipay'], ['支付待确认', 'payment/return?out_trade_no=' + order(0).orderNo + '&status=fail&type=alipay']]],
    ['后台首页与设置', 'admin', [['仪表盘', 'index', () => { db.fresh = false }], ['首次开站引导', 'index', () => { db.fresh = true; try { localStorage.removeItem('rustdns.setupGuide') } catch { /* 浏览器不让存 */ } }], ...[['网站信息', 'site'], ['前台模板', 'portal'], ['易支付', 'epay'], ['积分规则', 'points'], ['邮箱', 'mail'], ['实名认证', 'identity']].map(([name, tab]) => [name, 'site/settings?tab=' + tab]), ['实名接入教程', 'help/realname']]],
    ['接口账户与证书', 'admin', [['DNS 供应商', 'dns-config/accounts'], ['SSL 证书账户', 'dns-config/cert-accounts'], ['SSL 证书订单', 'dns-config/orders']]],
    ...admin.map(([name, items]) => [name + '管理', 'admin', items]),
    ['特殊页面', 'keep', [['系统维护', 'maintenance'], ['页面不存在', '404'], ['没有权限', '401'], ['锁定屏幕', 'lock', () => { if (!who()) enter('user'); try { localStorage.setItem('screen-lock', 'true') } catch { /* 浏览器不让存 */ } }], ['核验已提交', 'realname/return'], ['浏览器太旧', 'html/ie.html']]],
  ]
}

const CSS = `
#demoBar,#demoPages{font:14px/22px system-ui,-apple-system,"PingFang SC","Microsoft YaHei",sans-serif;color:#eceef1}
#demoBar button,#demoPages button{border:0;background:none;color:inherit;font:inherit;cursor:pointer}
#demoBar{position:fixed;left:50%;bottom:12px;transform:translateX(-50%);z-index:3100;display:flex;align-items:center;padding:6px 6px 6px 14px;border-radius:12px;background:#1f242b;white-space:nowrap;box-shadow:0 4px 18px #0003}
#demoBar b{margin-right:8px;font-weight:600}
#demoBar>button,#demoBar>a{padding:5px 11px;border-radius:8px;color:#c3c8cf;text-decoration:none}
#demoBar>button:hover,#demoBar>a:hover{background:#ffffff14;color:#fff}
#demoBar>[aria-current]{color:#fff;font-weight:600}
#demoBar>.all{background:#ffda32;color:#1e2126;font-weight:600}
#demoBar>.all:hover{background:#ffe573;color:#1e2126}
#demoBar>.x{padding:5px 9px;font-size:17px}
#demoPages{position:fixed;left:50%;bottom:64px;transform:translateX(-50%);z-index:3100;box-sizing:border-box;width:min(960px,calc(100vw - 24px));max-height:min(640px,calc(100vh - 88px));padding:20px 24px;overflow-y:auto;border-radius:16px;background:#1f242b;box-shadow:0 12px 48px #0006}
#demoPages[hidden]{display:none}
#demoPages header{display:flex;align-items:center;margin-bottom:6px}
#demoPages header p{flex:1;margin:0;color:#b1b5bd}
#demoPages header button{flex:none;margin-left:16px;padding:6px 14px;border-radius:8px;background:#ffffff1a}
#demoPages header button:hover{background:#ffffff2e}
#demoPages section{display:grid;grid-template-columns:120px 1fr;padding:10px 0;border-top:1px solid #ffffff14}
#demoPages h3{margin:0;padding:5px 0;font-size:14px;line-height:22px;font-weight:600}
#demoPages section button{padding:5px 10px;border-radius:8px;color:#d5d8dd}
#demoPages section button:hover{background:#ffffff1a;color:#fff}
.demo-accounts{margin:4px 0 0;padding:16px 0 20px;border-top:1px solid var(--c-line,#eae9e4);font-size:14px;text-align:left}
.demo-accounts p{margin:0 0 10px;color:var(--c-muted,#5e6168)}
.demo-accounts button{margin-right:8px;padding:7px 14px;border:1px solid var(--c-line-strong,#d3d2ca);border-radius:10px;background:none;color:var(--c-ink,#22242a);font:inherit;cursor:pointer}
.demo-accounts button[aria-pressed=true]{border-color:var(--c-mark,#f2c200);background:var(--c-tint,#ffefb0);font-weight:600}
@media(max-width:760px){#demoBar{left:12px;right:12px;bottom:12px;transform:none;padding-left:12px;overflow-x:auto}#demoBar>*{flex:none}#demoBar>.more{display:none}#demoBar.small{right:auto;left:0;bottom:92px;padding:5px 11px;border-radius:0 10px 10px 0}#demoBar.small>:not(b){display:none}#demoBar.small b{margin:0}#demoPages{padding:16px;max-height:calc(100vh - 88px)}#demoPages section{display:block}}
@media print{#demoBar,#demoPages{display:none}}`

function banner() {
  const bar = document.createElement('aside'), panel = document.createElement('aside')
  bar.id = 'demoBar'; panel.id = 'demoPages'; panel.hidden = true
  const button = (text, run, name = '') => { const b = document.createElement('button'); b.type = 'button'; b.textContent = text; b.className = name; b.onclick = run; return b }
  const title = document.createElement('b'), link = document.createElement('a')
  title.textContent = '演示站'
  link.textContent = 'GitHub'; link.href = 'https://github.com/touensan/RustDNS'; link.className = 'more'
  const tabs = [button('官网', () => visit('', 'guest')), button('登录页', () => visit('login', 'guest'), 'more'), button('用户中心', () => visit('account/console', 'user')), button('管理后台', () => visit('index', 'admin'))]
  const all = button('全部页面', () => { if (panel.hidden) list(); panel.hidden = !panel.hidden }, 'all')
  const close = button('×', () => { bar.remove(); panel.remove() }, 'x')
  close.setAttribute('aria-label', '收起演示工具条')
  bar.append(title, ...tabs, all, link, close)
  // 手机上先收成一小块，免得盖住底部按钮
  if (matchMedia('(max-width:760px)').matches) bar.className = 'small'
  title.onclick = () => { bar.classList.toggle('small'); panel.hidden = true }
  function list() {
    const head = document.createElement('header'), note = document.createElement('p')
    note.textContent = '点名称直接打开，身份会自动切换。数据都是虚构的，只存在你的浏览器里。'
    head.append(note, button('还原演示数据', () => { try { localStorage.removeItem(STORE) } catch { /* 浏览器不让存 */ } enter('guest'); location.href = ROOT }))
    panel.replaceChildren(head, ...directory().map(([name, as, items]) => {
      const section = document.createElement('section'), h = document.createElement('h3'), box = document.createElement('div')
      h.textContent = name
      box.append(...items.map(([text, to, prepare]) => button(text, () => visit(to, as, prepare))))
      section.append(h, box)
      return section
    }))
  }
  document.addEventListener('pointerdown', e => { if (!panel.hidden && !panel.contains(e.target) && !bar.contains(e.target)) panel.hidden = true })
  document.addEventListener('keydown', e => { if (e.key === 'Escape') panel.hidden = true })
  document.body.append(panel, bar)
  const mark = () => {
    const path = at(), on = /^(portal)?$/.test(path) ? 0 : /^(login|register|forgot)$/.test(path) ? 1 : /^(account|user)\//.test(path) ? 2 : who()?.admin && !/^(api-docs|maintenance|404|401|lock)/.test(path) ? 3 : -1
    tabs.forEach((b, i) => i === on ? b.setAttribute('aria-current', 'page') : b.removeAttribute('aria-current'))
  }
  mark()
  for (const name of ['pushState', 'replaceState']) { const old = history[name]; history[name] = function (...args) { const r = old.apply(this, args); mark(); return r } }
  addEventListener('popstate', mark)
}

// ---- 演示收银台，代替真实的支付页面 ----
function cashier() {
  const no = new URLSearchParams(location.search).get('no'), o = db.orders.find(x => x.orderNo === no), main = document.createElement('main')
  const back = result => { location.href = ROOT + 'payment/return?out_trade_no=' + encodeURIComponent(no) + '&type=' + (o?.paymentType || 'alipay') + '&' + result }
  main.innerHTML = '<h1>演示收银台</h1><p>真实站点会在这里打开支付宝或微信支付。演示站不会收款。</p><strong></strong><dl><dt>商品</dt><dd></dd><dt>订单号</dt><dd></dd></dl><button class="pay">模拟支付成功</button><button>取消支付</button>'
  main.querySelector('strong').textContent = o ? '¥ ' + Number(o.amount).toFixed(2) : '订单不存在'
  const [name, number] = main.querySelectorAll('dd'), [pay, cancel] = main.querySelectorAll('button')
  name.textContent = o?.subject || '-'; number.textContent = no || '-'; pay.disabled = !o
  pay.onclick = async () => { await fetch(API + '/demo/pay', { method: 'POST', body: JSON.stringify({ no }) }); back('trade_status=TRADE_SUCCESS') }
  cancel.onclick = () => back('status=fail')
  document.body.append(main)
}

document.addEventListener('DOMContentLoaded', () => {
  const css = document.createElement('style')
  css.textContent = CSS
  document.head.append(css)
  if (at() === 'demo-pay.html') return cashier()
  banner()
  let waiting = false
  new MutationObserver(() => {
    if (waiting) return
    waiting = true
    requestAnimationFrame(() => { waiting = false; fill() })
  }).observe(document.body, { childList: true, subtree: true })
  fill()
})
