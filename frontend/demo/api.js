// 假接口。键是「方法 路径」，* 匹配一段。新接口在这里加一条即可，check.mjs 会列出漏掉的。
// MENUS、DICTS、CATALOG 由 build.mjs 从数据库迁移文件和供应商目录生成，菜单和字典会自动跟着变。
const db = seed()
// 当前登录的人，每次请求按登录凭证重新取
let me = null
const ok = data => ({ code: 200, msg: '操作成功', data })
const fail = msg => { throw Object.assign(Error(msg), { demo: true }) }
const real = what => () => fail('演示站不' + what + '，安装后可正常使用')
const list = (rows, q = {}) => {
  const size = Number(q.pageSize) || 10, page = Number(q.pageNum) || 1
  return { code: 200, msg: '查询成功', total: rows.length, rows: rows.slice((page - 1) * size, page * size) }
}
// 按同名字段筛选，文字模糊、数字和状态精确
function filter(rows, q = {}) {
  const skip = ['pageNum', 'pageSize', 'orderByColumn', 'isAsc'], day = row => { const t = row.operTime || row.loginTime || row.createTime || ''; return (t > 0 ? stamp(t) : t).slice(0, 10) }
  const from = (q['params[beginTime]'] || '').slice(0, 10), to = (q['params[endTime]'] || '9999').slice(0, 10)
  return rows.filter(row => day(row) >= from && day(row) <= to && Object.entries(q).every(([k, v]) => {
    if (v === '' || v == null || skip.includes(k) || !(k in row)) return true
    return typeof row[k] === 'string' && !/status$/i.test(k) ? row[k].toLowerCase().includes(String(v).toLowerCase()) : String(row[k]) === String(v)
  }))
}
const byId = (rows, id, key = 'id') => rows.find(r => String(r[key]) === String(id)) || fail('记录不存在')
const routes = {}
// 标准增删改查
function crud(base, name, key = 'id', { rows = '/list', defaults = {} } = {}) {
  routes['GET ' + base + rows] = q => list(filter(db[name], q), q)
  routes['POST ' + base] = v => { const row = { ...defaults, createTime: stamp(Date.now()), ...v, [key]: ++db.next }; db[name].unshift(row); return ok(row) }
  routes['PUT ' + base] = v => ok(Object.assign(byId(db[name], v[key], key), v))
  routes['DELETE ' + base + '/*'] = (v, ids) => { const gone = ids.split(','); db[name] = db[name].filter(r => !gone.includes(String(r[key]))); return ok() }
  routes['GET ' + base + '/*'] ||= (v, id) => ok(byId(db[name], id, key))
}
// 记一笔积分。change 为正是收入，为负是支出
function book(u, change, bizType, description, relatedOrderNo = '') {
  if (change < 0 && u.pointBalance + change < 0) fail('积分不足，请先充值')
  const before = u.pointBalance
  u.pointBalance += change
  db.ledger.unshift({ id: ++db.next, ledgerNo: 'L2027' + db.next, userId: u.userId, userName: u.userName, bizType, direction: change < 0 ? 2 : 1, changePoints: Math.abs(change), balanceBefore: before, balanceAfter: u.pointBalance, relatedOrderNo, description, createTime: stamp(Date.now()) })
}
const own = rows => rows.filter(r => r.userId === me.userId)
const notify = (userId, msgTitle, msgType, msgContent) => db.messages.unshift({ id: ++db.next, msgTitle, msgType, msgContent, readStatus: 0, userId, userName: byId(db.users, userId, 'userId').userName, createTime: stamp(Date.now()) })
const verified = d => { if (d.requireRealName && me.realnameStatus !== 1) fail('请先完成实名认证') }
const touch = (id, v) => { const r = byId(db.records, id); Object.assign(r, v, { updateTime: stamp(Date.now()) }); const d = db.domains.find(x => x.id === Number(r.domainId)); if (d) { r.domainName = d.domainName; r.fqdn = r.hostRecord + '.' + d.domainName } return r }
function addRecord(v, userId) {
  const d = byId(db.domains, v.domainId), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === d.id), u = byId(db.users, userId, 'userId')
  if (db.records.some(r => r.domainId === d.id && r.hostRecord === v.hostRecord && r.recordType === v.recordType)) fail('该主机记录已被使用')
  const row = { ...db.records[0], ...v, id: ++db.next, userId: u.userId, userName: u.userName, domainId: d.id, domainName: d.domainName, fqdn: v.hostRecord + '.' + d.domainName, planId: p.id, planName: p.planName, status: 0, syncStatus: 'SUCCESS', syncError: '', pauseReason: '', expireTime: v.expireTime || ahead(p.days), createTime: stamp(Date.now()), updateTime: stamp(Date.now()) }
  db.records.unshift(row)
  return [row, p]
}
const removeRecords = ids => { const gone = ids.split(','); for (const r of db.records.filter(x => gone.includes(String(x.id)))) db.deleted.unshift({ ...r, deletedTime: stamp(Date.now()), updateTime: stamp(Date.now()) }); db.records = db.records.filter(r => !gone.includes(String(r.id))); return ok() }

function overview(q) {
  const days = Number(q.days) || 1, n = Math.max(days, 7)
  const labels = Array.from({ length: n }, (_, i) => stamp(Date.now() - (n - 1 - i) * DAY).slice(5, 10)), wave = (a, b) => labels.map((_, i) => Math.round(a + b * Math.sin(i * 1.1) + i * b / 9))
  const count = s => db.records.filter(r => r.status === s).length, paid = db.orders.filter(o => o.status === 1), money = rows => rows.reduce((s, o) => s + o.amount, 0)
  const today = paid.slice(0, 2), amount = wave(190, 80), orders = wave(6, 3)
  return ok({
    rangeDays: days, rangeStart: q.startDate, rangeEnd: q.endDate, range: { registeredUsers: 2 * days, paidOrders: today.length * days, rechargeAmount: money(today) * days },
    total: { registeredUsers: db.users.length, dnsRecords: db.records.length, activeDnsRecords: count(0), pausedDnsRecords: count(1), ...(db.fresh && { dnsRecords: 0, activeDnsRecords: 0, pausedDnsRecords: 0 }) }, risk: {}, traffic: { visitors: 318 * days, pageViews: 1246 * days, sessions: 402 * days, activeVisitors: 187 * days },
    trafficTrend: { labels, pageViews: wave(1180, 260), visitors: wave(320, 70), sessions: wave(400, 90) }, businessTrend: { labels, registrations: wave(3, 1), rechargeAmount: amount, dnsRecords: wave(5, 2) },
    sources: [['直接访问', 146], ['搜索引擎', 98], ['github.com', 41], ['example.org', 33]].map(([source, visitors]) => ({ source, visitors })), devices: [['桌面端', 'Chrome', 171], ['手机', 'Safari', 82], ['桌面端', 'Edge', 65]].map(([device, browser, visitors]) => ({ device, browser, visitors })),
    locations: [['广东', '深圳', 88], ['上海', '', 61], ['浙江', '杭州', 47], ['四川', '成都', 29]].map(([province, city, visitors]) => ({ country: '中国', province, city, visitors })),
    pages: [['/', '首页', 512, 260], ['/login', '登录', 301, 190], ['/account/console', '控制台', 246, 120], ['/account/records/domains', '可用域名', 187, 96]].map(([path, pageTitle, pageViews, visitors]) => ({ path, visitPath: path, pageTitle, pageViews, visitors })), trafficSites: [], siteDomains: [],
    finance: {
      range: {}, snapshots: { todayAmount: money(today), todayOrders: today.length, yesterdayAmount: money(paid.slice(2, 5)), yesterdayOrders: 3, weekAmount: money(paid.slice(0, 14)), weekOrders: 14, totalAmount: money(paid), totalOrders: paid.length }, trend: { labels, amount, orders, users: orders },
      channels: ['alipay', 'wxpay'].map(paymentType => { const rows = paid.filter(o => o.paymentType === paymentType); return { paymentType, gatewayCode: 'epay', orders: rows.length, amount: money(rows) } }),
      packages: db.packages.map(p => { const rows = paid.filter(o => o.packageName === p.packageName); return { packageName: p.packageName, orders: rows.length, amount: money(rows), users: rows.length } }),
    },
    recent: { visits: [], records: db.records.slice(0, 6), orders: db.orders.slice(0, 6), risks: [] },
  })
}
const server = () => ok({
  history: Array.from({ length: 1440 }, (_, i) => ({ time: Math.floor(Date.now() / 1000) - (1439 - i) * 60, cpu: 24 + 11 * Math.sin(i / 47) + 5 * Math.sin(i / 7), memory: [(6.1 + Math.sin(i / 90) * .7) * 1073741824, 16 * 1073741824], disk: [(61 + i / 900) * 1073741824, 200 * 1073741824] })),
  sys: { osName: 'linux', osArch: 'x86_64' }, runtime: { name: 'RustDNS', version: VERSION }, cpu: { cpuNum: 8 },
})
const portal = () => {
  const c = k => db.config['site.' + k] || '', code = new URLSearchParams(location.search).get('template') || c('portalTemplate')
  // 直接打开维护页时展示维护中的样子，平时不影响访问
  const sample = location.pathname.endsWith('/maintenance') && c('maintenanceEnabled') !== '1'
  return ok({
    site: Object.fromEntries(['name', 'title', 'keywords', 'description', 'logo', 'icp', 'portalEnabled', 'portalTemplate', 'portalHeroImage', 'portalIntro', 'portalSlogan', 'portalCustomHtml', 'contactImageUrl'].map(k => [k, c(k)])), stats: { domainCount: db.domains.filter(d => !d.hiddenStatus).length, recordCount: db.records.length },
    actions: { loginUrl: '/login', registerUrl: '/register', dashboardUrl: '/account/console' }, features: [], notices: db.notices.filter(n => n.status === '0' && !n.registerPopupFlag).slice(0, 4), template: { code },
    maintenance: sample ? { enabled: true, title: '系统升级中', message: '正在升级解析服务，已生效的解析不受影响，预计半小时内恢复。', startTime: ago(.4), endTime: stamp(Date.now() + HOUR / 2), progress: 45 }
      : { enabled: c('maintenanceEnabled') === '1', title: c('maintenanceTitle'), message: c('maintenanceMessage'), startTime: c('maintenanceStartTime'), endTime: c('maintenanceEndTime'), progress: c('maintenanceProgress') },
  })
}
function plugins(v) {
  const { family, provider, action } = v
  if (family === 'dns') {
    if (action === 'save') { const key = v.account ? 'php:' + v.account : 'php:' + provider + '-' + String(++db.next).padStart(32, '0'); db.accounts[key] = v.label; return ok({ configured: true }) }
    if (action === 'ttl') return ok(600)
    if (action === 'records') return ok({ total: 3, list: [['@', 'A', '192.0.2.10'], ['www', 'CNAME', 'example.com'], ['@', 'TXT', 'v=spf1 -all']].map(([Name, Type, Value], i) => ({ RecordId: i + 1, Name, Type, Value, Line: '默认', TTL: 600, Status: '1' })) })
    return ok([])
  }
  if (action === 'save') { db.certs[provider] = { configured: true, ready: false, pending: false, domains: [], records: {} }; return ok({ configured: true }) }
  if (action === 'state') return ok(db.certs[provider] || { configured: false })
  fail('演示站不签发证书，安装后可正常使用')
}
const roleMenus = () => { const tree = (rows, p = 0) => rows.map((m, i) => ({ id: p * 100 + i + 1, label: m.meta.title, children: m.children && tree(m.children, p * 100 + i + 1) })); return tree(MENUS) }
// 登录与注册。密码不核对，也不保存
const login = v => {
  const name = String(v.username || '').trim().toLowerCase(), u = db.users.find(x => x.userName.toLowerCase() === name || x.email.toLowerCase() === name) || db.users[1]
  if (u.accountStatus === '1') fail('账号已停用，请联系管理员')
  u.loginDate = stamp(Date.now())
  db.logins.unshift({ ...db.logins[0], infoId: ++db.next, userName: u.userName, ipaddr: u.loginIp, status: '0', msg: '登录成功', loginTime: u.loginDate })
  db.newcomer = ''
  return { code: 200, msg: '操作成功', token: 'demo-' + u.userId }
}
const register = v => {
  if (db.users.some(u => u.userName === v.username)) fail('账号已被使用，请换一个')
  const id = ++db.next, g = db.groups.find(x => x.defaultFlag) || db.groups[0]
  const u = { ...db.users[1], id, userId: id, userName: v.username, nickName: v.username, email: v.email, pointBalance: 0, realnameStatus: 0, realname: null, memberGroupId: g.id, memberGroupName: g.groupName, newUserGuideDismissed: 0, createTime: stamp(Date.now()), loginDate: '' }
  db.users.push(u)
  const bonus = Number(db.config['points.registerBonus']) || 0
  if (bonus) book(u, bonus, 'REGISTER_BONUS', '注册赠送')
  notify(id, '欢迎使用', '系统消息', '可在“可用域名”选择后缀并创建第一条解析。')
  db.newcomer = u.userName
  return ok()
}
const captcha = () => {
  const code = Array.from({ length: 4 }, () => '2345678ABCDEFGHJKMNPQRSTUVWXY'[Math.random() * 29 | 0]).join(''), c = document.createElement('canvas'), x = c.getContext('2d')
  c.width = 120; c.height = 40; x.fillStyle = '#f4f4f1'; x.fillRect(0, 0, 120, 40); x.font = 'bold 26px sans-serif'
  for (const [i, ch] of [...code].entries()) { x.save(); x.translate(20 + i * 25, 29); x.rotate((i % 2 ? 1 : -1) * .16); x.fillStyle = ['#22242a', '#8a6400', '#4a4f58'][i % 3]; x.fillText(ch, -8, 0); x.restore() }
  db.captcha = code
  return { code: 200, captchaEnabled: db.config['security.captchaEnabled'] === '1', registerEnabled: db.config['security.registerEnabled'] === '1', registerEmailCodeEnabled: false, mailEmailSuffixTip: '', maintenance: portal().data.maintenance, uuid: 'demo', img: c.toDataURL('image/png').split(',')[1] }
}
// 实名认证：核对类立刻通过，人脸类过几秒通过，人工审核一直等待
const realname = {
  state: () => me.realname?.passAt < Date.now() && me.realnameStatus !== 1 ? realname.pass() : ok(me.realname ? { ...me.realname, status: me.realnameStatus === 1 ? 1 : 0, realNameMasked: me.realNameMasked, idcardMasked: me.idcardMasked } : { status: me.realnameStatus, realNameMasked: me.realNameMasked, idcardMasked: me.idcardMasked }),
  pass() { me.realnameStatus = 1; Object.assign(me.realname, { autoQuery: false, authUrl: '', message: '实名认证已通过' }); return realname.state() },
  start(v) {
    const providerCode = v.providerCode || 'MANUAL', face = providerCode === 'TENCENT_FACEID'
    Object.assign(me, { realnameStatus: 0, realNameMasked: String(v.realName || '示')[0] + '*', idcardMasked: '110***********0000', realname: { providerCode, verifyId: 'V' + ++db.next, autoQuery: face, passAt: face ? Date.now() + 8000 : undefined, authUrl: face ? location.origin + ROOT + 'realname/return' : '', message: face ? '请用微信扫码完成核验。演示站会在几秒后自动通过' : '已提交，等待管理员审核' } })
    return providerCode.endsWith('_ID2') ? realname.pass() : realname.state()
  },
  query() {
    if (me.realnameStatus === 1) return realname.state()
    if (!me.realname) fail('还没有提交过认证')
    return realname.state()
  },
}
const keyView = k => { const active = !k.revokedAt && (!k.expiresAt || k.expiresAt > stamp(Date.now())), { userId, ...rest } = k; return { ...rest, active, allDomains: !k.domainIds, allRecords: !k.recordIds } }
const keyFields = v => {
  if (!v.name?.trim() || !v.scopes?.length) fail('参数无效')
  return { name: v.name.trim(), scopes: v.scopes, domainIds: v.domainIds || null, recordIds: v.recordIds || null, expiresAt: /Z$/.test(v.expiresAt) ? stamp(Date.parse(v.expiresAt)) : v.expiresAt || null }
}
const createKey = v => {
  if (own(db.keys).filter(k => keyView(k).active).length >= 20) fail('有效密钥数量已达上限')
  const token = 'dnsr1_' + Array.from(crypto.getRandomValues(new Uint8Array(32)), b => b.toString(16).padStart(2, '0')).join('')
  const k = { id: ++db.next, userId: me.userId, keyPrefix: token.slice(0, 12), ...keyFields(v), revokedAt: null, lastUsedAt: null }
  db.keys.unshift(k)
  return ok({ key: keyView(k), token })
}
const orderFor = v => {
  const p = v.packageId ? byId(db.packages, v.packageId) : { packageName: '自定义充值', amount: Number(v.points || v.amount), points: Number(v.points || v.amount) }
  db.orders.unshift({ ...db.orders[0], id: ++db.next, orderNo: 'P2027' + db.next, userId: me.userId, userName: me.userName, subject: p.packageName, packageName: p.packageName, amount: p.amount, points: p.points, paymentType: v.paymentType, status: 0, paidTime: '', gatewayTradeNo: '', createTime: stamp(Date.now()) })
  const { orderNo } = db.orders[0]
  return ok({ orderNo, payUrl: location.origin + ROOT + 'demo-pay.html?no=' + orderNo })
}
function settle(o) {
  if (o.status === 1) fail('订单已支付')
  Object.assign(o, { status: 1, paidTime: stamp(Date.now()), gatewayTradeNo: 'DEMO' + db.next })
  const u = db.users.find(x => x.userId === o.userId)
  if (u) { book(u, o.points, 'RECHARGE', '积分充值', o.orderNo); notify(u.userId, '充值成功', '订单通知', o.points + ' 积分已到账。') }
}

crud('/dnsr1/domain/admin/record-types', 'recordTypes')
crud('/dnsr1/domain/admin/domains', 'domains', 'id', { defaults: { groupName: '全部会员组', tags: [], status: 0, hiddenStatus: 0, wxStatus: 0, qqStatus: 0 } })
crud('/dnsr1/domain/admin/discount-templates', 'templates')
crud('/dnsr1/domain/admin/plans', 'plans')
crud('/dnsr1/domain/admin/domain-tags', 'tags')
crud('/dnsr1/payment/admin/packages', 'packages')
crud('/dnsr1/user-tenant/admin/member-groups', 'groups')
crud('/system/notice', 'notices', 'noticeId', { defaults: { createBy: 'admin', topFlag: 0, popupFlag: 0, registerPopupFlag: 0, popupDailyFlag: 0 } })
crud('/system/role', 'roles', 'roleId')
for (const [base, name, key] of [['/monitor/online', 'online', 'tokenId'], ['/monitor/logininfor', 'logins', 'infoId'], ['/monitor/operlog', 'operlog', 'operId']]) {
  crud(base, name, key)
  routes['DELETE ' + base + '/clean'] = () => { db[name] = []; return ok() }
}
Object.assign(routes, {
  'POST /login': login, 'POST /logout': () => ok(), 'POST /register': register, 'GET /captchaImage': captcha, 'POST /unlockscreen': () => ok(),
  'POST /register/emailCode': () => ok(db.mailCode = '246810'), 'POST /forgot-password/emailCode': () => ok(db.mailCode = '246810'), 'POST /forgot-password/reset': () => ok(),
  'GET /getInfo': () => ({ code: 200, roles: [me.admin ? 'admin' : 'common'], permissions: me.admin ? ['*:*:*'] : USER_PERMS, features: {}, user: me }), 'GET /getRouters': () => ok(me.admin ? MENUS : USER_MENUS),
  // 演示收银台用，正式程序没有这两个接口
  'GET /demo/order/*': (v, no) => ok(byId(db.orders, no, 'orderNo')), 'POST /demo/pay': v => ok(settle(byId(db.orders, v.no, 'orderNo'))),
  'GET /dnsr1/public/portal': portal, 'POST /dnsr1/public/visit': () => ok(), 'GET /dnsr1/public/domains': q => ok(list(db.domains.filter(d => !d.hiddenStatus), q)),
  'GET /dnsr1/dashboard/admin/overview': overview, 'GET /monitor/server': server, 'GET /monitor/logininfor/unlock/*': () => ok(), 'GET /dnsr1/version/overview': () => ok({ version: VERSION, currentVersion: VERSION }),
  'GET /system/dict/data/type/*': (v, type) => ok(DICTS.filter(d => d.dictType === type)),

  // 域名与解析
  'PUT /dnsr1/domain/admin/domains/batch': v => { const { ids = [], fields = [] } = v; for (const d of db.domains) if (!ids.length || ids.includes(d.id)) for (const f of fields) d[f] = v[f]; return ok(ids.length || db.domains.length) },
  'POST /dnsr1/domain/admin/domains/aggregate/list': v => ok(['shop.example', 'team.example', 'example.com'].map((name, i) => ({ id: (v.provider || 'php:cloudflare-' + '1'.repeat(32)) + ':' + i, name, providerCode: 'cloudflare', recordCount: 12 * (i + 1) }))),
  'POST /dnsr1/domain/admin/domains/aggregate/sync': v => { const picked = v.domains || v.items || v.rows || []; for (const x of picked) if (x.name && !db.domains.some(d => d.domainName === x.name)) db.domains.unshift({ ...db.domains[0], id: ++db.next, domainName: x.name, aggregateDomainId: x.id }); return ok(picked.length || 1) },
  'POST /dnsr1/domain/admin/domains/aggregate/certificates': () => ok([{ id: 1, type: 'universal', hosts: ['example.com', '*.example.com'], issuer: '示例签发机构', status: 'active', expires: ahead(70), expires_on: ahead(70) }]),
  'GET /dnsr1/domain/available': q => list(db.domains.filter(d => !d.hiddenStatus && (!q.keyword || d.domainName.includes(q.keyword.toLowerCase()))), q), 'GET /dnsr1/domain/plans/active/*': (v, id) => ok(db.plans.filter(p => String(p.domainId) === id)), 'GET /dnsr1/domain/record-types': () => ok(db.recordTypes.filter(t => t.status === '0')),
  'GET /dnsr1/domain/records/list': q => list(filter(own(db.records), q), q), 'GET /dnsr1/domain/records/*': (v, id) => ok(byId(own(db.records), id)),
  'POST /dnsr1/domain/records': v => { const d = byId(db.domains, v.domainId), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === d.id); verified(d); if (me.pointBalance < p.soldPoints) fail('积分不足，请先充值'); const [row] = addRecord(v, me.userId); book(me, -p.soldPoints, 'DNS_CREATE', '创建解析 ' + row.fqdn); return ok(row) },
  'PUT /dnsr1/domain/records/*': (v, id) => ok(touch(id, v)), 'DELETE /dnsr1/domain/records/*': (v, ids) => removeRecords(ids), 'POST /dnsr1/domain/records/*/pause': (v, id) => ok(touch(id, { status: 1, pauseReason: '用户暂停' })), 'POST /dnsr1/domain/records/*/resume': (v, id) => ok(touch(id, { status: 0, pauseReason: '' })),
  'POST /dnsr1/domain/records/*/renew': (v, id) => { const r = byId(db.records, id), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === r.domainId); book(me, -p.renewalPoints, 'DNS_RENEW', '解析续费 ' + r.fqdn); return ok(touch(id, { status: 0, expireTime: stamp(Math.max(Date.now(), Date.parse(r.expireTime.replace(' ', 'T') + '+08:00')) + p.days * DAY) })) },
  'GET /dnsr1/domain/admin/records/list': q => list(filter(db.records, q), q), 'GET /dnsr1/domain/admin/records/deleted/list': q => list(filter(db.deleted, q), q), 'POST /dnsr1/domain/admin/records': v => ok(addRecord(v, v.userId || 1)[0]), 'PUT /dnsr1/domain/admin/records': v => ok(touch(v.id, v)),
  'POST /dnsr1/domain/admin/records/*/pause': (v, id) => ok(touch(id, { status: 1, pauseReason: v?.reason || v?.pauseReason || '管理员暂停' })), 'POST /dnsr1/domain/admin/records/*/resume': (v, id) => ok(touch(id, { status: 0, pauseReason: '' })), 'POST /dnsr1/domain/admin/records/*/sync-state': (v, id) => ok(touch(id, { syncStatus: 'SUCCESS', syncError: '' })),
  'POST /dnsr1/domain/admin/records/*/deleted-sync': () => ok(), 'DELETE /dnsr1/domain/admin/records/*': (v, ids) => { db.deleted = db.deleted.filter(r => !ids.split(',').includes(String(r.id))); return removeRecords(ids) }, 'POST /dnsr1/domain/admin/records/*/soft-delete': (v, id) => removeRecords(id),
  'GET /dnsr1/domain/admin/records/*/manual-policy': () => ok({}), 'POST /dnsr1/domain/admin/records/*/manual-policy': () => ok(), 'PUT /dnsr1/domain/admin/records/*/risk-detection': () => ok(), 'PUT /dnsr1/domain/admin/records/*/review-enabled': () => ok(), 'GET /dnsr1/domain/admin/records/*/ssl': () => ok({}), 'PUT /dnsr1/domain/admin/records/*/ssl': () => ok(),

  // 用户、消息与实名
  'GET /dnsr1/user-tenant/context': () => ok({ user: me, profile: { ...me, exchangeSpotlightDismissed: 1, realNamePlain: '' }, memberGroup: db.groups.find(g => g.id === me.memberGroupId), realnameConfigs: db.realname.filter(r => Number(r.enabled)), realnameConfig: db.realname.find(r => Number(r.enabled)) }),
  'POST /dnsr1/user-tenant/guide/dismiss': () => ok(me.newUserGuideDismissed = 1), 'POST /dnsr1/user-tenant/rewards/spotlight/dismiss': () => ok(), 'GET /dnsr1/user-tenant/messages/list': q => list(own(db.messages), q), 'POST /dnsr1/user-tenant/messages/*/read': (v, id) => ok(byId(db.messages, id).readStatus = 1),
  'GET /dnsr1/user-tenant/realname/latest': realname.state, 'POST /dnsr1/user-tenant/realname/start': realname.start, 'POST /dnsr1/user-tenant/realname/query': realname.query, 'GET /dnsr1/user-tenant/substation/capabilities': () => ok({}), 'GET /dnsr1/user-tenant/substation/capabilities/*/check': () => ok({}),
  'GET /dnsr1/user-tenant/admin/tenants/list': q => list([], q), 'POST /dnsr1/user-tenant/admin/tenants': () => ok(), 'PUT /dnsr1/user-tenant/admin/tenants': () => ok(), 'DELETE /dnsr1/user-tenant/admin/tenants/*': () => ok(),
  'GET /dnsr1/user-tenant/admin/profiles/list': q => list(filter(db.users, q), q), 'GET /dnsr1/user-tenant/admin/users/select': q => list(db.users.filter(u => !q.keyword || u.userName.includes(q.keyword)), { pageSize: 50 }), 'GET /dnsr1/user-tenant/admin/user-members/list': q => list(db.users, q),
  'POST /dnsr1/user-tenant/admin/profiles/quick-create': v => { const { password, ...rest } = v, id = ++db.next; db.users.push({ ...db.users[1], ...rest, id, userId: id, pointBalance: 0, realnameStatus: 0, realname: null, accountStatus: v.status || '0', createTime: stamp(Date.now()) }); return ok() }, 'PUT /dnsr1/user-tenant/admin/profiles': v => ok(Object.assign(byId(db.users, v.userId, 'userId'), v)),
  'PUT /dnsr1/user-tenant/admin/profiles/reset-password': () => ok(), 'DELETE /dnsr1/user-tenant/admin/profiles/*': (v, ids) => { db.users = db.users.filter(u => u.userId === 1 || !ids.split(',').includes(String(u.userId))); return ok() },
  'POST /dnsr1/user-tenant/admin/user-members/assign': v => { const g = byId(db.groups, v.groupId || v.memberGroupId); for (const u of db.users) if ((v.userIds || [v.userId]).map(Number).includes(u.userId)) Object.assign(u, { memberGroupId: g.id, memberGroupName: g.groupName }); return ok() },
  'GET /dnsr1/user-tenant/admin/realname-config/list': q => list(filter(db.realname, q), q), 'POST /dnsr1/user-tenant/admin/realname-config': v => { const old = db.realname.find(r => r.id === v.id); if (old) Object.assign(old, v, { configRef: '' }); else db.realname.push({ ...v, id: ++db.next, configRef: '' }); return ok() },
  'GET /dnsr1/user-tenant/admin/messages/list': q => list(db.messages, q), 'POST /dnsr1/user-tenant/admin/messages': v => { db.messages.unshift({ ...v, id: ++db.next, readStatus: 0, createTime: stamp(Date.now()) }); return ok() },

  // 积分、支付与兑换
  'GET /dnsr1/points/balance': () => ok({ userId: me.userId, balance: me.pointBalance }), 'GET /dnsr1/points/ledger/list': q => list(own(db.ledger), q), 'GET /dnsr1/points/admin/ledger/list': q => list(filter(db.ledger, q), q),
  'POST /dnsr1/points/admin/adjust': v => { const n = Number(v.points ?? v.changePoints); book(byId(db.users, v.userId, 'userId'), Number(v.direction) === 2 ? -n : n, 'ADMIN_ADJUST', v.reason || v.description || '管理员调整'); return ok() },
  'GET /dnsr1/payment/packages': () => ok(db.packages.filter(p => p.visibleToUser && p.status === '0')), 'POST /dnsr1/payment/orders': orderFor, 'GET /dnsr1/payment/orders/*': (v, no) => ok(byId(db.orders, no, 'orderNo')), 'GET /dnsr1/payment/admin/orders/list': q => list(filter(db.orders, q), q),
  'POST /dnsr1/payment/admin/orders/*/supplement': (v, no) => { settle(byId(db.orders, no, 'orderNo')); return ok() },
  'GET /dnsr1/exchange/my-codes': () => ok([]), 'GET /dnsr1/exchange/tasks': () => ok([]), 'GET /dnsr1/exchange/tasks/admin/list': q => list([], q), 'POST /dnsr1/exchange/tasks/admin/save': () => ok(), 'GET /dnsr1/exchange/admin/codes/list': q => list(db.codes, q), 'GET /dnsr1/exchange/admin/settings': () => ok({}), 'PUT /dnsr1/exchange/admin/settings': () => ok(),
  'POST /dnsr1/exchange/admin/codes/generate': v => { const made = Array.from({ length: Number(v.count) || 1 }, () => ({ id: ++db.next, codeValue: 'DEMO-' + db.next + '-' + Math.random().toString(36).slice(2, 8).toUpperCase(), points: Number(v.points), usedBy: [] })); db.codes.unshift(...made); return ok(made) },
  'GET /dnsr1/exchange/admin/rainyun/subusers/list': q => list([], q), 'POST /dnsr1/exchange/admin/rainyun/subusers/sync': real('连接雨云'), 'POST /dnsr1/exchange/admin/rainyun/test': real('连接雨云'),
  'POST /dnsr1/exchange/redeem': v => { const code = String(v.code || v.codeValue || '').trim(), c = db.codes.find(x => x.codeValue === code); if (!c) fail('兑换码无效。用管理员账号可以在“资金管理 → 兑换码”生成'); if (c.usedBy.includes(me.userId)) fail('这个兑换码你已经用过了'); c.usedBy.push(me.userId); book(me, c.points, 'EXCHANGE_CODE', '兑换码到账'); return ok({ points: c.points }) },

  // 站点与账户设置
  'GET /dnsr1/system-config/admin/config': () => ok(db.config), 'GET /dnsr1/system-config/user/config': () => ok(db.config), 'PUT /dnsr1/system-config/admin/config': v => ok(Object.assign(db.config, v)), 'POST /dnsr1/system-config/admin/config/test/*': () => ok({ success: false, message: '演示站不连接外部服务，安装后可测试' }), 'POST /dnsr1/system-config/admin/compat-import/huanying': real('导入旧库'),
  'GET /dnsr1/system-config/admin/plugins': () => ok({ php: '8.3', plugins: CATALOG, accounts: db.accounts, configured: [...Object.keys(db.certs).map(c => 'plugins.cert.' + c)] }), 'POST /dnsr1/system-config/admin/plugins': plugins,
  'GET /dnsr1/api-keys': () => ok(own(db.keys).map(keyView)), 'POST /dnsr1/api-keys': createKey, 'PUT /dnsr1/api-keys/*': (v, id) => ok(keyView(Object.assign(byId(own(db.keys), id), keyFields(v)))), 'DELETE /dnsr1/api-keys/*': (v, id) => ok(!!(byId(own(db.keys), id).revokedAt = stamp(Date.now()))),
  'GET /dnsr1/api-key': () => ok({ enabled: false }), 'POST /dnsr1/api-key': real('签发旧版密钥'), 'POST /dnsr1/api-key/reset': real('签发旧版密钥'), 'DELETE /dnsr1/api-key': real('修改旧版密钥'),
  'GET /system/notice/user/list': q => list(db.notices.filter(n => n.status === '0'), q), 'GET /system/notice/user/popup': () => ok(db.notices.find(n => n.status === '0' && Number(n.popupFlag) === 1) || null), 'GET /system/notice/public/register-popup': () => ok(db.notices.find(n => n.status === '0' && Number(n.registerPopupFlag) === 1) || null), 'GET /system/notice/user/*': (v, id) => ok(byId(db.notices, id, 'noticeId')),
  'GET /system/notice/listTop': () => ({ ...ok(db.notices.slice(0, 5)), unreadCount: db.notices.filter(n => !n.isRead).length }), 'POST /system/notice/markRead': (v, q) => { for (const n of db.notices) if (String(n.noticeId) === String(q?.noticeId)) n.isRead = true; return ok() }, 'POST /system/notice/markReadAll': () => { for (const n of db.notices) n.isRead = true; return ok() },
  'GET /system/user/profile': () => ({ ...ok(me), roleGroup: me.admin ? '超级管理员' : '普通用户', postGroup: '', mailEnabled: false, emailCodeEnabled: false }), 'PUT /system/user/profile': v => ok(Object.assign(me, { nickName: v.nickName ?? me.nickName, email: v.email ?? me.email, sex: v.sex ?? me.sex })), 'POST /system/user/profile/emailCode': real('发送邮件'), 'PUT /system/user/profile/updatePwd': () => ok(),
  'POST /system/user/profile/avatar': real('保存上传文件'), 'POST /common/upload': real('保存上传文件'), 'POST /system/user/impersonate/*': (v, id) => { const u = byId(db.users, id, 'userId'); if (u.accountStatus === '1') fail('账号已停用，不能进入'); return { code: 200, msg: '操作成功', token: 'demo-' + u.userId, userId: u.userId, userName: u.userName, nickName: u.nickName } },

  // 角色与其它系统页
  'PUT /system/role/changeStatus': v => ok(byId(db.roles, v.roleId, 'roleId').status = v.status), 'PUT /system/role/dataScope': v => ok(Object.assign(byId(db.roles, v.roleId, 'roleId'), v)), 'GET /system/role/deptTree/*': () => ({ code: 200, checkedKeys: [], depts: [{ id: 100, label: '总部' }] }),
  'GET /system/role/authUser/allocatedList': q => list(Number(q.roleId) === 1 ? [db.users[0]] : Number(q.roleId) === 2 ? db.users.slice(1) : [], q), 'GET /system/role/authUser/unallocatedList': q => list(db.users, q), 'PUT /system/role/authUser/cancel': () => ok(), 'PUT /system/role/authUser/cancelAll': () => ok(), 'PUT /system/role/authUser/selectAll': () => ok(),
  'GET /system/menu/treeselect': () => ok(roleMenus()), 'GET /system/menu/roleMenuTreeselect/*': () => ({ code: 200, checkedKeys: [], menus: roleMenus() }), 'GET /system/user/deptTree': () => ok([{ id: 100, label: '总部' }]), 'GET /system/user/list': q => list(filter(db.users, q), q), 'GET /system/config/configKey/*': () => ({ code: 200, msg: '' }),
})

const compiled = Object.entries(routes).map(([key, handler]) => {
  const [method, path] = key.split(' ')
  return { method, handler, stars: path.split('*').length, test: RegExp('^' + path.replaceAll('*', '([^/]+)') + '$') }
}).sort((a, b) => a.stars - b.stars)
const findRoute = (method, path) => compiled.find(r => r.method === method && r.test.test(path))
const open = /^\/(login|logout|register|captchaImage|forgot-password|demo|dnsr1\/public|system\/notice\/public)(\/|$)/
function dispatch(method, path, query, body, token) {
  const route = findRoute(method, path)
  me = db.users.find(u => 'demo-' + u.userId === token) || null
  if (!me && !open.test(path)) return { code: 401, msg: '登录状态已过期，请重新登录' }
  if (!route) {
    console.warn('[demo] 缺少假接口 ' + method + ' ' + path)
    return method === 'GET' ? { code: 200, msg: '演示站未开放此功能', data: [], rows: [], total: 0 } : { code: 500, msg: '演示站未开放此功能，安装后可正常使用' }
  }
  try {
    const args = route.test.exec(path).slice(1).map(decodeURIComponent)
    return JSON.parse(JSON.stringify(route.handler(method === 'GET' ? query : body, ...args, query)))
  } catch (e) {
    if (!e.demo) console.error('[demo] ' + method + ' ' + path, e)
    return { code: 500, msg: e.demo ? e.message : '演示站未开放此功能，安装后可正常使用' }
  }
}
