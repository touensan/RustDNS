// 演示站的虚构数据。IP 用文档保留段，域名与邮箱用 example，不要放真实客户资料。
// 1 号是管理员 admin，2 号是普通用户 demo，登录页会自动填好这两个账号。
const DAY = 86400000
const HOUR = 3600000
const NOW = Date.now()
const stamp = ms => new Date(ms - new Date().getTimezoneOffset() * 60000).toISOString().slice(0, 19).replace('T', ' ')
const ago = hours => stamp(NOW - hours * HOUR)
const ahead = days => stamp(NOW + days * DAY)
// 密钥时间按接口约定用 UTC
const utc = ms => new Date(ms).toISOString().slice(0, 19).replace('T', ' ')

function seed() {
  const names = [['admin', '演示管理员'], ['demo', '演示用户'], ['linzhou', '林舟'], ['island', '小屿工作室'], ['mochen', '陈墨'], ['north', '北辰网络'], ['zhoun', '周宁'], ['axia', '阿夏'], ['qinghe', '青禾科技'], ['mubai', '木白'], ['river', '江河'], ['cedar', '蓝杉'], ['nanfeng', '南风游戏'],
    ['yuan', '小圆'], ['stone', '石头笔记'], ['maple', '枫叶设计'], ['luming', '鹿鸣'], ['harbor', '海港摄影'], ['tang', '唐唐'], ['bamboo', '竹影书屋'], ['sunny', '晴天社区'], ['xingye', '星野'], ['orange', '橘子软件'], ['lake', '湖畔民宿']]
  const groups = [['普通会员', 0, 1, 20], ['高级会员', 100, .9, 100], ['合作伙伴', 500, .8, 500]].map(([groupName, lowestPoints, discountRate, maxRecords], i) => ({
    id: i + 1, groupName, lowestPoints, soldPoints: lowestPoints, discountRate, maxRecords, requireRealName: 0, defaultFlag: i ? 0 : 1, status: '0', sortOrder: i, remark: '',
  }))
  const users = names.map(([userName, nickName], i) => {
    const g = groups[i === 1 ? 0 : i % 5 === 4 ? 2 : i % 3 === 1 ? 1 : 0], verified = i === 1 || i % 4 === 3 ? 0 : 1
    return {
      id: i + 1, userId: i + 1, userName, nickName, email: userName + '@example.com', phonenumber: '', sex: '2', avatar: '', status: '0', accountStatus: i === 9 ? '1' : '0', realnameStatus: verified,
      realNameMasked: verified ? nickName[0] + '*' : '', idcardMasked: verified ? '110***********0000' : '', memberGroupId: g.id, memberGroupName: g.groupName, pointBalance: 0, userCategory: '注册用户',
      phoneAuthStatus: 0, remark: '', createTime: ago((180 - i * 6) * 24), loginDate: ago(i * 5 + 1), loginIp: '192.0.2.' + (30 + i), deptId: 100, dept: { deptId: 100, deptName: '总部' }, roles: [], admin: !i, newUserGuideDismissed: 1,
    }
  })
  const tags = [['备案', 'filed', '访问'], ['短域名', 'short', '特点'], ['国际', 'global', '特点'], ['推荐', 'hot', '推荐']].map(([tagName, tagCode, tagType], i) => ({ id: i + 1, tagName, tagCode, tagType, status: '0', sortOrder: i, remark: '' }))
  const domains = [
    ['example.com', 0, 12, 0, '推荐首选，适合网站与接口'], ['example.net', 0, 10, 1, '备案域名，国内访问友好'], ['example.org', 1, 6, 0, '适合个人项目和测试'],
    ['demo.example', 1, 5, 0, '短后缀，便于记忆'], ['lab.example', 1, 3, 0, '开发测试专用'], ['cloud.example', 2, 15, 1, '企业备案域名'], ['blog.example', 1, 4, 0, '适合博客和作品集'], ['home.example', 1, 4, 0, '家用设备远程访问'], ['old.example', 1, 2, 0, '已停止新建'],
  ].map(([domainName, filingType, monthlyPoints, realname, remark], i, all) => ({
    id: i + 1, domainName, providerType: 0, providerCode: ['cloudflare', 'aliyun', 'dnspod'][i % 3], aggregateDomainId: String(4700 + i), groupId: 0, groupName: '全部会员组', filingType, filingNumber: filingType === 1 ? '' : '示例备案 ' + (20270001 + i) + ' 号',
    filingSubject: filingType === 1 ? '' : '示例主体', filingCloudProvider: filingType === 1 ? '' : '示例云', filingApprovalDate: '', requireRealName: realname, riskDetectionEnabled: 0, reviewEnabled: 0, hiddenStatus: i === all.length - 1 ? 1 : 0, shared: 1,
    wxStatus: i === 4 ? 2 : 0, wxWeight: String(9 - i), qqStatus: 0, status: 0, sortOrder: i, priceMode: 'CUSTOM', discountTemplateId: 0, basePoints: monthlyPoints, monthlyPoints, quarterlyPoints: Math.round(monthlyPoints * 2.8),
    semiannualPoints: Math.round(monthlyPoints * 5.4), yearlyPoints: monthlyPoints * 10, tags: tags.filter((_, t) => (i + t) % 3 === 0), tagList: [], remark, createTime: ago((150 - i * 9) * 24),
  }))
  const plans = domains.flatMap((d, i) => [['月付', 30, d.monthlyPoints], ['季付', 90, d.quarterlyPoints], ['半年付', 180, d.semiannualPoints], ['年付', 365, d.yearlyPoints]].map(([planName, days, p], j) => ({
    id: i * 4 + j + 1, domainId: d.id, domainName: d.domainName, planName, days, soldPoints: p, renewalPoints: p, lowestPoints: 0, merchantPoints: 0, reviewStatus: 0, status: '0', sortOrder: j, remark: '',
  })))
  const record = ([hostRecord, d, recordType, recordValue, u, left, extra], i) => {
    const plan = plans.find(p => p.domainId === d && p.days >= left), dom = domains[d - 1], user = users[u - 1]
    return {
      id: 1001 + i, userId: u, userName: user.userName, nickName: user.nickName, email: user.email, accountStatus: user.accountStatus, memberGroupName: user.memberGroupName, domainId: d, domainName: dom.domainName, hostRecord, fqdn: hostRecord + '.' + dom.domainName,
      recordType, recordValue, ttl: 600, planId: plan.id, planName: plan.planName, paymentType: 'POINTS', validityCycle: plan.planName, expireTime: ahead(left), status: left < 0 ? 2 : 0, syncStatus: 'SUCCESS', syncError: '', pauseReason: '', sslEnabled: 0, sslStatus: '', forceHttps: 0,
      reviewEnabled: 0, riskDetectionEnabled: 0, remark: '', createTime: ago(700 - i * 13), updateTime: ago(i * 7 + 2), ...extra,
    }
  }
  const others = ['shop', 'studio', 'note', 'cdn', 'play', 'map', 'docs', 'wiki', 'photo', 'music', 'forum', 'nas', 'code', 'food', 'travel', 'book', 'menu', 'chat', 'class', 'art', 'pet', 'bike', 'radio', 'tea', 'film', 'garden', 'room', 'mail']
    .map((host, i) => [host, 1 + i * 3 % 8, i % 4 === 3 ? 'CNAME' : 'A', i % 4 === 3 ? 'site' + i + '.example.net' : '203.0.113.' + (10 + i), 3 + i * 5 % 22, [60, 120, 14, 300, 90, 27, 200, 45][i % 8]])
  const records = [
    ['www', 1, 'A', '192.0.2.10', 2, 82], ['blog', 7, 'CNAME', 'pages.example.net', 2, 21], ['api', 3, 'A', '198.51.100.8', 2, 6], ['nas', 8, 'AAAA', '2001:db8::10', 2, 45], ['img', 1, 'CNAME', 'cdn.example.net', 2, 240],
    ['old', 3, 'A', '198.51.100.9', 2, -3], ['test', 5, 'A', '198.51.100.12', 2, 12, { status: 1, pauseReason: '用户暂停' }], ['verify', 1, 'TXT', 'site-verification=demo', 2, 82],
    ['www', 2, 'A', '192.0.2.20', 1, 300], ['status', 3, 'A', '192.0.2.21', 1, 26], ['git', 1, 'A', '192.0.2.22', 1, 75],
    ['home', 3, 'A', '198.51.100.78', 10, 12, { status: 1, pauseReason: '账号已停用' }], ['mail', 6, 'A', '192.0.2.60', 11, 75, { syncStatus: 'FAILED', syncError: '上游接口暂时无响应，请稍后重试同步' }],
    ...others,
  ].map(record)
  const deleted = [['legacy', 3, 'A', '198.51.100.90', 7, 5], ['tmp', 5, 'CNAME', 'site.example.com', 5, 9], ['party', 4, 'A', '198.51.100.91', 14, 3], ['beta', 1, 'A', '198.51.100.92', 2, 17], ['demo2', 7, 'CNAME', 'pages.example.com', 19, 8]]
    .map((r, i) => ({ ...record(r, 50 + i), createTime: ago(600 - i * 20), deletedTime: ago(30 + i * 40), delFlag: '2', reason: i % 2 ? '到期未续费' : '用户删除' }))

  const packages = [[10, 10], [30, 32], [70, 80], [200, 240], [500, 640]].map(([amount, points], i) => ({ id: i + 1, packageName: amount + ' 元档', packageType: 'NORMAL', amount, points, bonusPoints: points - amount, visibleToUser: 1, status: '0', sortOrder: i, remark: '', createTime: ago(3000) }))
  const orders = Array.from({ length: 56 }, (_, i) => {
    const own = i % 5 === 0, p = packages[own ? [1, 2, 0][i / 5 % 3] : (i * 3) % 5], u = users[own ? 1 : 2 + i * 7 % 22], status = i % 7 === 3 ? 0 : i % 11 === 9 ? 3 : 1, at = i * 9 + 1
    return { id: 900 - i, orderNo: 'P20270101' + String(8800 - i), userId: u.userId, userName: u.userName, subject: p.packageName, packageName: p.packageName, amount: p.amount, points: p.points, paymentType: i % 3 ? 'alipay' : 'wxpay', gatewayCode: 'epay', gatewayTradeNo: status === 1 ? 'DEMO' + (551200 + i) : '', status, notifyCount: status === 1 ? 1 : 0, createTime: ago(at), paidTime: status === 1 ? ago(at - .02) : '' }
  })

  // 流水由注册、订单和解析推算，余额因此总能对上
  const ledger = []
  for (const u of users) {
    const own = records.concat(deleted).filter(r => r.userId === u.userId), event = (time, bizType, points, description, relatedOrderNo = '') => ({ time, bizType, points, description, relatedOrderNo })
    const events = [
      event(u.createTime, 'REGISTER_BONUS', 10, '注册赠送'),
      ...orders.filter(o => o.userId === u.userId && o.status === 1).map(o => event(o.paidTime, 'RECHARGE', o.points, '积分充值', o.orderNo)),
      ...own.map(r => event(r.createTime, 'DNS_CREATE', -plans.find(p => p.id === r.planId).soldPoints, '创建解析 ' + r.fqdn)),
      ...own.filter(r => r.id % 4 === 1 && !r.delFlag).map(r => event(ago(40 + r.id % 9 * 11), 'DNS_RENEW', -plans.find(p => p.id === r.planId).renewalPoints, '解析续费 ' + r.fqdn)),
    ]
    if (u.userId < 3) events.push(event(ago(118), 'EXCHANGE_CODE', 20, '兑换码到账'))
    events.sort((a, b) => a.time < b.time ? -1 : 1)
    let low = 0, sum = 0
    for (const e of events) low = Math.min(low, sum += e.points)
    const gift = Math.ceil((60 - low) / 50) * 50
    events.splice(1, 0, event(stamp(new Date(u.createTime.replace(' ', 'T')).getTime() + HOUR), 'ADMIN_ADJUST', gift, '活动赠送'))
    for (const e of events) {
      const before = u.pointBalance
      u.pointBalance += e.points
      ledger.push({ userId: u.userId, userName: u.userName, bizType: e.bizType, direction: e.points > 0 ? 1 : 2, changePoints: Math.abs(e.points), balanceBefore: before, balanceAfter: u.pointBalance, relatedOrderNo: e.relatedOrderNo, description: e.description, createTime: e.time })
    }
  }
  ledger.sort((a, b) => a.createTime < b.createTime ? 1 : -1).forEach((l, i) => Object.assign(l, { id: 900 - i, ledgerNo: 'L2027' + (90900 - i) }))

  const rules = '<p>注册前请先了解：</p><ol><li>二级域名仅用于合法网站，禁止诈骗、赌博、侵权等内容。</li><li>解析到期后会停止访问，请留意到期提醒。</li><li>积分用于开通和续费，不支持提现。</li></ol>'
  const notices = [
    ['解析同步线路升级完成', '2', '<p>国内与国际线路已完成升级，新建解析通常在一分钟内生效。</p><p>如果超过 10 分钟仍未生效，请检查本机的 DNS 缓存。</p>', { topFlag: 1 }],
    ['元旦假期服务安排', '1', '<p>假期内解析服务照常运行，人工客服的回复时间可能略有延长。</p><p>紧急问题请通过网站底部的联系方式告知。</p>', { popupFlag: 1, popupDailyFlag: 1 }],
    ['example.net 备案信息已更新', '1', '<p>已有解析不受影响，无需操作。新建解析前需要先完成实名认证。</p>'], ['新增年付优惠', '2', '<p>年付套餐按十个月计费，续费同享。</p>'],
    ['新增家用设备专用域名 home.example', '2', '<p>适合 NAS、软路由远程访问，每月 4 积分，支持 IPv6。</p>'], ['可以用程序管理解析了', '2', '<p>在“个人中心 → API 密钥”新建一把密钥，就能用脚本修改解析。</p>'],
    ['注册须知', '1', rules, { registerPopupFlag: 1 }],
  ].map(([noticeTitle, noticeType, noticeContent, extra], i) => ({ noticeId: 20 - i, noticeTitle, noticeType, noticeContent, status: '0', topFlag: 0, popupFlag: 0, popupDailyFlag: 0, registerPopupFlag: 0, isRead: i > 1, createBy: 'admin', createTime: ago(i * 60 + 8), publishTime: ago(i * 60 + 8), updateTime: ago(i * 60 + 8), ...extra }))
  const messages = [
    [2, '解析即将到期', '到期提醒', 'api.example.org 将在 6 天后到期，请及时续费。', 0], [2, '解析已过期', '到期提醒', 'old.example.org 已过期，续费后可以恢复访问。', 0], [1, '有解析同步失败', '系统消息', 'mail.cloud.example 同步到上游失败，请到解析管理重试。', 0], [2, '充值成功', '订单通知', '32 积分已到账。', 1],
    [2, '解析已暂停', '系统消息', 'test.lab.example 已按你的操作暂停。', 1], [1, '新用户注册', '系统消息', '今天新增 3 位用户。', 1], [2, '欢迎使用', '系统消息', '可在“可用域名”选择后缀并创建第一条解析。', 1],
  ].map(([userId, msgTitle, msgType, msgContent, readStatus], i) => ({ id: 30 - i, msgTitle, msgType, msgContent, readStatus, userId, userName: users[userId - 1].userName, createTime: ago(i * 30 + 3) }))
  const key = (id, userId, name, scopes, domainIds, expires, used, revoked) => ({ id, userId, name, keyPrefix: 'dnsr1_' + (0xa3f19c + id * 7919).toString(16).slice(0, 6), scopes, domainIds, recordIds: null, expiresAt: expires && utc(NOW + expires * DAY), revokedAt: revoked ? utc(NOW - revoked * HOUR) : null, lastUsedAt: used && utc(NOW - used * HOUR) })
  const keys = [
    key(4, 2, '家里的动态解析脚本', ['dnsRead', 'resolve'], [8], null, .2), key(3, 2, '网站发布工具', ['dnsRead', 'create', 'resolve', 'renew'], null, 120, 30),
    key(2, 2, '旧服务器', ['dnsRead', 'resolve', 'delete'], null, null, 700, 400), key(1, 1, '运营统计', ['dnsRead'], null, null, 5),
  ]

  const roles = [['超级管理员', 'admin', 1], ['普通用户', 'common', 2], ['客服', 'support', 3]].map(([roleName, roleKey, roleSort], i) => ({ roleId: i + 1, roleName, roleKey, roleSort, status: '0', dataScope: '1', admin: !i, menuCheckStrictly: true, deptCheckStrictly: true, remark: '', createTime: ago(4000) }))
  const browsers = ['Chrome 142', 'Edge 142', 'Safari 19', 'Firefox 145'], systems = ['Windows 11', 'macOS', 'iOS', 'Android'], places = ['广东 深圳', '上海', '浙江 杭州', '香港', '四川 成都']
  const online = users.slice(0, 8).map((u, i) => ({ tokenId: 'demo-session-' + (i + 1), userName: u.userName, deptName: '总部', ipaddr: u.loginIp, loginLocation: places[i % 5], browser: browsers[i % 4], os: systems[i % 4], loginTime: NOW - (i * 3 + 1) * HOUR }))
  const logins = Array.from({ length: 64 }, (_, i) => ({ infoId: 500 - i, userName: users[i * 5 % 24].userName, ipaddr: '192.0.2.' + (30 + i * 5 % 24), loginLocation: places[i % 5], browser: browsers[i % 4], os: systems[i % 4], status: i % 9 === 5 ? '1' : '0', msg: i % 9 === 5 ? '密码错误' : '登录成功', loginTime: ago(i * 4 + 1) }))
  const opers = [['解析记录', 2, '/dnsr1/domain/admin/records'], ['域名管理', 1, '/dnsr1/domain/admin/domains'], ['站点配置', 2, '/dnsr1/system-config/admin/config'], ['通知公告', 1, '/system/notice'], ['支付订单', 2, '/dnsr1/payment/admin/orders'], ['用户管理', 3, '/dnsr1/user-tenant/admin/profiles']]
  const operlog = Array.from({ length: 58 }, (_, i) => ({ operId: 800 - i, title: opers[i % 6][0], businessType: opers[i % 6][1], operUrl: opers[i % 6][2], requestMethod: ['PUT', 'POST', 'PUT', 'POST', 'POST', 'DELETE'][i % 6], method: '', operatorType: 1, operName: 'admin', deptName: '总部', operIp: '192.0.2.30', operLocation: '广东 深圳', operParam: '{"id":' + (1000 + i) + '}', jsonResult: '{"code":200}', status: i % 13 === 8 ? 1 : 0, errorMsg: i % 13 === 8 ? '记录值格式不正确' : '', costTime: 12 + i * 7 % 90, operTime: ago(i * 3 + 1) }))
  const page = '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:0;min-height:100vh;display:grid;place-content:center;padding:24px;background:#fff8dc;color:#22242a;font:18px/1.8 system-ui,sans-serif;text-align:center}h1{margin:0 0 8px;font-size:40px;line-height:1.3}p{margin:0;max-width:30em}</style><h1>这是自己写的首页</h1><p>在“站点配置 → 前台模板”选择“自定义 HTML”，粘贴整页代码，保存后就会显示在这里。</p>'

  return {
    users, groups, tags, domains, plans, records, deleted, packages, orders, ledger, notices, messages, keys, roles, online, logins, operlog, next: 5000,
    recordTypes: [['A', 'IPv4 地址'], ['CNAME', '域名别名'], ['AAAA', 'IPv6 地址'], ['TXT', '文本记录'], ['MX', '邮件服务器'], ['NS', '域名服务器']].map(([typeCode, typeName], i) => ({ id: i + 1, typeCode, typeName, status: i > 3 ? '1' : '0', sortOrder: i, remark: '' })),
    templates: [['常规折扣', '长期有效', 1, .95, .9, .85], ['节日活动', '元旦限时', .9, .85, .8, .7]].map(([templateName, activityName, monthlyRate, quarterlyRate, semiannualRate, yearlyRate], i) => ({ id: i + 1, templateName, activityName, monthlyRate, quarterlyRate, semiannualRate, yearlyRate, status: '0', sortOrder: i, remark: '' })),
    realname: ['TENCENT_ID2', 'TENCENT_FACEID', 'MANUAL'].map((providerCode, i) => ({ id: i + 1, providerCode, enabled: 1, requireForDns: 0, configRef: i < 2 ? 'demo' : '', status: '0', tenantId: 0 })),
    config: {
      'site.name': '白云 RustDNS', 'site.title': '二级域名分发与解析管理', 'site.description': '演示站，数据均为虚构。', 'site.portalEnabled': '1', 'site.portalTemplate': 'default', 'site.portalSlogan': '让二级域名开通和解析更简单', 'site.portalIntro': '注册、充值、解析和续费都在一个后台完成。',
      'site.portalHeroImage': '', 'site.portalCustomHtml': page, 'site.contactImageUrl': ROOT + 'demo-contact.svg', 'site.icp': '示例备 20270001 号', 'site.newUserGuideEnabled': '1', 'site.maintenanceEnabled': '0', 'points.registerBonus': '10', 'points.editRecordCost': '0', 'epay.enabled': '1', 'epay.mode': 'V1', 'epay.apiUrl': 'https://pay.example.com', 'epay.pid': '1000',
      'epay.enabledMethods': 'alipay,wxpay', 'payment.customPointsEnabled': '1', 'mail.enabled': '0', 'mail.smtpHost': 'smtp.example.com', 'mail.smtpPort': '465', 'mail.username': 'noreply@example.com', 'security.registerEnabled': '1', 'security.captchaEnabled': '1',
    },
    accounts: { ['php:cloudflare-' + '1'.repeat(32)]: '主站域名', ['php:aliyun-' + '2'.repeat(32)]: '客户域名', ['php:dnspod-' + '3'.repeat(32)]: '备案域名' },
    certs: { letsencrypt: { configured: true, ready: true, pending: false, domains: ['*.example.com', 'example.com'], records: {} }, zerossl: { configured: true, ready: false, pending: true, domains: ['www.example.net'], records: { 'example.net': [{ name: '_acme-challenge.www', type: 'TXT', value: 'demo-verification-value' }] } } },
    codes: [['WELCOME-2027', 20], ['NEWYEAR-50', 50]].map(([codeValue, points], i) => ({ id: i + 1, codeValue, points, usedBy: [] })), checks: {},
  }
}
