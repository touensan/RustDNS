// 演示站的虚构数据。IP 用文档保留段，域名与邮箱用 example，不要放真实客户资料。
const DAY = 86400000
const HOUR = 3600000
const NOW = Date.now()
const stamp = ms => new Date(ms - new Date().getTimezoneOffset() * 60000).toISOString().slice(0, 19).replace('T', ' ')
const ago = hours => stamp(NOW - hours * HOUR)
const ahead = days => stamp(NOW + days * DAY)

function seed() {
  const names = [['admin', '演示管理员'], ['linzhou', '林舟'], ['island', '小屿工作室'], ['mochen', '陈墨'], ['north', '北辰网络'], ['zhoun', '周宁'], ['axia', '阿夏'], ['qinghe', '青禾科技'], ['mubai', '木白'], ['river', '江河'], ['cedar', '蓝杉'], ['nanfeng', '南风游戏']]
  const groups = [['普通会员', 0, 1, 20], ['高级会员', 100, .9, 100], ['合作伙伴', 500, .8, 500]].map(([groupName, lowestPoints, discountRate, maxRecords], i) => ({
    id: i + 1, groupName, lowestPoints, soldPoints: lowestPoints, discountRate, maxRecords, requireRealName: 0, defaultFlag: i ? 0 : 1, status: '0', sortOrder: i, remark: '',
  }))
  const users = names.map(([userName, nickName], i) => {
    const g = groups[i % 5 === 4 ? 2 : i % 3 === 1 ? 1 : 0]
    return {
      id: i + 1, userId: i + 1, userName, nickName, email: userName + '@example.com', phonenumber: '', sex: '2', avatar: '', status: '0', accountStatus: i === 8 ? '1' : '0', realnameStatus: i % 4 === 3 ? 0 : 1,
      realNameMasked: '示*', idcardMasked: '110***********0000', memberGroupId: g.id, memberGroupName: g.groupName, pointBalance: [860, 428, 905, 324, 2606, 260, 474, 518, 237, 320, 353, 1488][i], userCategory: '注册用户',
      phoneAuthStatus: 0, remark: '', createTime: ago((180 - i * 13) * 24), loginDate: ago(i * 5 + 1), loginIp: '192.0.2.' + (30 + i), deptId: 100, dept: { deptId: 100, deptName: '总部' }, roles: [], admin: !i,
    }
  })
  const tags = [['备案', 'filed', '访问'], ['短域名', 'short', '特点'], ['国际', 'global', '特点'], ['推荐', 'hot', '推荐']].map(([tagName, tagCode, tagType], i) => ({ id: i + 1, tagName, tagCode, tagType, status: '0', sortOrder: i, remark: '' }))
  const domains = [
    ['example.com', 0, 12, 1, '推荐首选，适合网站与接口'], ['example.net', 0, 10, 1, '备案域名，国内访问友好'], ['example.org', 1, 6, 0, '适合个人项目和测试'],
    ['demo.example', 1, 5, 0, '短后缀，便于记忆'], ['lab.example', 1, 3, 0, '开发测试专用'], ['cloud.example', 2, 15, 1, '企业备案域名'], ['old.example', 1, 2, 0, '已停止新建'],
  ].map(([domainName, filingType, monthlyPoints, realname, remark], i) => ({
    id: i + 1, domainName, providerType: 0, providerCode: 'cloudflare', aggregateDomainId: String(4700 + i), groupId: 0, groupName: '全部会员组', filingType, filingNumber: filingType === 1 ? '' : '示例备案 ' + (20270001 + i) + ' 号',
    filingSubject: filingType === 1 ? '' : '示例主体', filingCloudProvider: filingType === 1 ? '' : '示例云', filingApprovalDate: '', requireRealName: realname, riskDetectionEnabled: 0, reviewEnabled: 0, hiddenStatus: i === 6 ? 1 : 0, shared: 1,
    wxStatus: i === 4 ? 2 : 0, wxWeight: String(9 - i), qqStatus: 0, status: 0, sortOrder: i, priceMode: 'CUSTOM', discountTemplateId: 0, basePoints: monthlyPoints, monthlyPoints, quarterlyPoints: Math.round(monthlyPoints * 2.8),
    semiannualPoints: Math.round(monthlyPoints * 5.4), yearlyPoints: monthlyPoints * 10, tags: tags.filter((_, t) => (i + t) % 3 === 0), tagList: [], remark, createTime: ago((150 - i * 9) * 24),
  }))
  const plans = domains.flatMap((d, i) => [['月付', 30, d.monthlyPoints], ['季付', 90, d.quarterlyPoints], ['年付', 365, d.yearlyPoints]].map(([planName, days, p], j) => ({
    id: i * 3 + j + 1, domainId: d.id, domainName: d.domainName, planName, days, soldPoints: p, renewalPoints: p, lowestPoints: 0, merchantPoints: 0, reviewStatus: 0, status: '0', sortOrder: j, remark: '',
  })))
  const record = ([hostRecord, d, recordType, recordValue, u, left, extra], i) => {
    const plan = plans.find(p => p.domainId === d), dom = domains[d - 1], user = users[u - 1]
    return {
      id: 1001 + i, userId: u, userName: user.userName, nickName: user.nickName, email: user.email, accountStatus: user.accountStatus, memberGroupName: user.memberGroupName, domainId: d, domainName: dom.domainName, hostRecord, fqdn: hostRecord + '.' + dom.domainName,
      recordType, recordValue, ttl: 600, planId: plan.id, planName: plan.planName, paymentType: 'POINTS', validityCycle: plan.planName, expireTime: ahead(left), status: left < 0 ? 2 : 0, syncStatus: 'SUCCESS', syncError: '', pauseReason: '', sslEnabled: 0, sslStatus: '', forceHttps: 0,
      reviewEnabled: 0, riskDetectionEnabled: 0, remark: '', createTime: ago(700 - i * 21), updateTime: ago(i * 7 + 2), ...extra,
    }
  }
  const records = [
    ['www', 1, 'A', '192.0.2.10', 1, 82], ['api', 1, 'A', '192.0.2.11', 1, 82], ['blog', 2, 'CNAME', 'pages.example.net', 1, 21], ['status', 3, 'A', '198.51.100.8', 1, 6], ['img', 1, 'CNAME', 'cdn.example.net', 1, 240],
    ['ipv6', 4, 'AAAA', '2001:db8::10', 1, 45], ['shop', 1, 'A', '192.0.2.40', 2, 60], ['studio', 2, 'A', '192.0.2.41', 3, 120], ['note', 3, 'CNAME', 'site.example.org', 4, 14], ['cdn', 6, 'CNAME', 'edge.example.net', 5, 300],
    ['play', 1, 'A', '203.0.113.5', 12, 90], ['map', 4, 'A', '203.0.113.6', 12, 90], ['docs', 2, 'CNAME', 'docs.example.net', 8, 33], ['test', 5, 'A', '198.51.100.77', 7, -3],
    ['old', 3, 'A', '198.51.100.78', 9, 12, { status: 1, pauseReason: '账号已停用' }], ['mail', 6, 'A', '192.0.2.60', 10, 75, { syncStatus: 'FAILED', syncError: '上游接口暂时无响应，请稍后重试同步' }], ['git', 1, 'A', '192.0.2.61', 11, 51],
  ].map(record)
  const deleted = [['legacy', 3, 'A', '198.51.100.90', 6, 5], ['tmp', 5, 'CNAME', 'site.example.com', 4, 9]].map((r, i) => ({ ...record(r, 40 + i), deletedTime: ago(30 + i * 40), delFlag: '2', reason: '用户删除' }))

  const packages = [[10, 10], [30, 32], [70, 80], [200, 240], [500, 640]].map(([amount, points], i) => ({ id: i + 1, packageName: amount + ' 元档', packageType: 'NORMAL', amount, points, bonusPoints: points - amount, visibleToUser: 1, status: '0', sortOrder: i, remark: '', createTime: ago(3000) }))
  const orders = Array.from({ length: 26 }, (_, i) => {
    const p = packages[(i * 3) % 5], u = users[1 + i % 11], status = i % 7 === 3 ? 0 : i % 11 === 9 ? 3 : 1
    return { id: 900 - i, orderNo: 'P20270101' + String(8800 - i), userId: u.userId, userName: u.userName, subject: p.packageName, packageName: p.packageName, amount: p.amount, points: p.points, paymentType: i % 3 ? 'alipay' : 'wxpay', gatewayCode: 'epay', gatewayTradeNo: status === 1 ? 'DEMO' + (551200 + i) : '', status, notifyCount: status === 1 ? 1 : 0, createTime: ago(i * 9 + 1), paidTime: status === 1 ? ago(i * 9 + .98) : '' }
  })
  const balances = {}
  const ledger = Array.from({ length: 42 }, (_, i) => {
    const mine = i % 3 === 0, u = mine ? users[0] : users[1 + i % 11]
    const [bizType, sign, n, description] = [['DNS_RENEW', 2, 12, '解析续费'], ['RECHARGE', 1, 80, '积分充值'], ['DNS_CREATE', 2, 6, '创建解析'], ['EXCHANGE_CODE', 1, 10, '兑换码到账'], ['ADMIN_ADJUST', 1, 20, '管理员调整']][(i * 2 + (mine ? 0 : 1)) % 5]
    const after = balances[u.userId] ?? u.pointBalance, before = sign === 1 ? after - n : after + n
    balances[u.userId] = before
    return { id: 700 - i, ledgerNo: 'L2027' + (90100 - i), userId: u.userId, userName: u.userName, bizType, direction: sign, changePoints: n, balanceBefore: before, balanceAfter: after, relatedOrderNo: bizType === 'RECHARGE' ? orders[i % 26].orderNo : '', description, createTime: ago(i * 6 + 2) }
  })
  const notices = [
    ['解析同步线路升级完成', '2', '国内与国际线路已完成升级，新建解析通常在一分钟内生效。', 1], ['元旦假期客服安排', '1', '假期内工单照常处理，响应时间可能略有延长。', 0], ['example.net 备案信息已更新', '1', '已有解析不受影响，无需操作。', 0], ['新增年付优惠', '2', '年付套餐按十个月计费，续费同享。', 0],
  ].map(([noticeTitle, noticeType, text, topFlag], i) => ({ noticeId: 20 - i, noticeTitle, noticeType, noticeContent: '<p>' + text + '</p>', status: '0', topFlag, popupFlag: 0, popupDailyFlag: 0, registerPopupFlag: 0, isRead: i > 1, createBy: 'admin', createTime: ago(i * 60 + 8), publishTime: ago(i * 60 + 8), updateTime: ago(i * 60 + 8) }))
  const messages = [['解析即将到期', '到期提醒', 'status.example.org 将在 6 天后到期，请及时续费。', 0], ['充值成功', '订单通知', '80 积分已到账。', 1], ['欢迎使用', '系统消息', '可在「可用域名」选择后缀并创建第一条解析。', 1]]
    .map(([msgTitle, msgType, msgContent, readStatus], i) => ({ id: 3 - i, msgTitle, msgType, msgContent, readStatus, userId: 1, userName: 'admin', createTime: ago(i * 70 + 3) }))

  const roles = [['超级管理员', 'admin', 1], ['普通用户', 'common', 2], ['客服', 'support', 3]].map(([roleName, roleKey, roleSort], i) => ({ roleId: i + 1, roleName, roleKey, roleSort, status: '0', dataScope: '1', admin: !i, menuCheckStrictly: true, deptCheckStrictly: true, remark: '', createTime: ago(4000) }))
  const browsers = ['Chrome 142', 'Edge 142', 'Safari 19', 'Firefox 145'], systems = ['Windows 11', 'macOS', 'iOS', 'Android']
  const online = users.slice(0, 5).map((u, i) => ({ tokenId: 'demo-session-' + (i + 1), userName: u.userName, deptName: '总部', ipaddr: u.loginIp, loginLocation: ['广东 深圳', '上海', '浙江 杭州', '香港', '四川 成都'][i], browser: browsers[i % 4], os: systems[i % 4], loginTime: NOW - (i * 3 + 1) * HOUR }))
  const logins = Array.from({ length: 34 }, (_, i) => ({ infoId: 500 - i, userName: users[i % 12].userName, ipaddr: '192.0.2.' + (30 + i % 12), loginLocation: ['广东 深圳', '上海', '浙江 杭州'][i % 3], browser: browsers[i % 4], os: systems[i % 4], status: i % 9 === 5 ? '1' : '0', msg: i % 9 === 5 ? '密码错误' : '登录成功', loginTime: ago(i * 4 + 1) }))
  const opers = [['解析记录', 2, '/dnsr1/domain/admin/records'], ['域名管理', 1, '/dnsr1/domain/admin/domains'], ['站点配置', 2, '/dnsr1/system-config/admin/config'], ['通知公告', 1, '/system/notice'], ['支付订单', 2, '/dnsr1/payment/admin/orders'], ['用户管理', 3, '/dnsr1/user-tenant/admin/profiles']]
  const operlog = Array.from({ length: 38 }, (_, i) => ({ operId: 800 - i, title: opers[i % 6][0], businessType: opers[i % 6][1], operUrl: opers[i % 6][2], requestMethod: ['PUT', 'POST', 'PUT', 'POST', 'POST', 'DELETE'][i % 6], method: '', operatorType: 1, operName: 'admin', deptName: '总部', operIp: '192.0.2.30', operLocation: '广东 深圳', operParam: '{"id":' + (1000 + i) + '}', jsonResult: '{"code":200}', status: i % 13 === 8 ? 1 : 0, errorMsg: i % 13 === 8 ? '记录值格式不正确' : '', costTime: 12 + i * 7 % 90, operTime: ago(i * 3 + 1) }))

  return {
    users, groups, tags, domains, plans, records, deleted, packages, orders, ledger, notices, messages, roles, online, logins, operlog, next: 5000,
    recordTypes: [['A', 'IPv4 地址'], ['CNAME', '域名别名'], ['AAAA', 'IPv6 地址'], ['TXT', '文本记录'], ['MX', '邮件服务器']].map(([typeCode, typeName], i) => ({ id: i + 1, typeCode, typeName, status: i > 2 ? '1' : '0', sortOrder: i, remark: '' })),
    templates: [{ id: 1, templateName: '常规折扣', activityName: '长期有效', monthlyRate: 1, quarterlyRate: .95, semiannualRate: .9, yearlyRate: .85, status: '0', sortOrder: 0, remark: '' }],
    realname: [{ id: 1, providerCode: 'MANUAL', enabled: 0, requireForDns: 0, configRef: '', status: '0', tenantId: 0 }],
    config: {
      'site.name': '白云 RustDNS', 'site.title': '二级域名分发与解析管理', 'site.description': '演示站，数据均为虚构。', 'site.portalEnabled': '1', 'site.portalTemplate': 'default', 'site.portalSlogan': '让二级域名开通和解析更简单', 'site.portalIntro': '注册、充值、解析和续费都在一个后台完成。',
      'site.portalHeroImage': '', 'site.contactImageUrl': '', 'site.newUserGuideEnabled': '0', 'site.maintenanceEnabled': '0', 'points.registerBonus': '10', 'points.editRecordCost': '0', 'epay.enabled': '1', 'epay.mode': 'V1', 'epay.apiUrl': 'https://pay.example.com', 'epay.pid': '1000',
      'epay.enabledMethods': 'alipay,wxpay', 'payment.customPointsEnabled': '1', 'mail.enabled': '0', 'mail.smtpHost': 'smtp.example.com', 'mail.smtpPort': '465', 'mail.username': 'noreply@example.com', 'security.registerEnabled': '1', 'security.captchaEnabled': '0',
    },
    accounts: { ['php:cloudflare-' + '1'.repeat(32)]: '主站域名', ['php:aliyun-' + '2'.repeat(32)]: '客户域名', ['php:dnspod-' + '3'.repeat(32)]: '备案域名' },
    certs: { letsencrypt: { configured: true, ready: true, pending: false, domains: ['*.example.com', 'example.com'], records: {} }, zerossl: { configured: true, ready: false, pending: true, domains: ['www.example.net'], records: { 'example.net': [{ name: '_acme-challenge.www', type: 'TXT', value: 'demo-verification-value' }] } } },
    apiKey: null, codes: [],
  }
}
