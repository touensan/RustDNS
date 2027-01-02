(()=>{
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

// 假接口。键是「方法 路径」，* 匹配一段。新接口在这里加一条即可，check.mjs 会列出漏掉的。
// MENUS、DICTS、CATALOG 由 build.mjs 从数据库迁移文件和供应商目录生成，菜单和字典会自动跟着变。
const MENUS=[{"name":"System1","path":"/system","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"系统管理","icon":"#","noCache":false},"children":[{"name":"User100","path":"user","hidden":false,"component":"system/user/index","meta":{"title":"用户管理","icon":"#","noCache":false}},{"name":"Role101","path":"role","hidden":false,"component":"system/role/index","meta":{"title":"角色管理","icon":"#","noCache":false}},{"name":"Menu102","path":"menu","hidden":false,"component":"system/menu/index","meta":{"title":"菜单管理","icon":"#","noCache":false}},{"name":"Dept103","path":"dept","hidden":false,"component":"system/dept/index","meta":{"title":"部门管理","icon":"#","noCache":false}},{"name":"Post104","path":"post","hidden":false,"component":"system/post/index","meta":{"title":"岗位管理","icon":"#","noCache":false}},{"name":"Dict105","path":"dict","hidden":false,"component":"system/dict/index","meta":{"title":"字典管理","icon":"#","noCache":false}},{"name":"Config106","path":"config","hidden":false,"component":"system/config/index","meta":{"title":"参数设置","icon":"#","noCache":false}}]},{"name":"Monitor2","path":"/monitor","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"系统监控","icon":"#","noCache":false},"children":[{"name":"Online109","path":"online","hidden":false,"component":"monitor/online/index","meta":{"title":"在线用户","icon":"#","noCache":false}},{"name":"Server110","path":"server","hidden":false,"component":"monitor/server/index","meta":{"title":"服务监控","icon":"#","noCache":false}},{"name":"Job3302","path":"job","hidden":false,"component":"monitor/job/index","meta":{"title":"定时任务","icon":"#","noCache":false}}]},{"name":"Logs3090","path":"/logs","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"日志管理","icon":"#","noCache":false},"children":[{"name":"Operlog3092","path":"operlog","hidden":false,"component":"monitor/operlog/index","meta":{"title":"操作日志","icon":"#","noCache":false}},{"name":"Logininfor3093","path":"logininfor","hidden":false,"component":"monitor/logininfor/index","meta":{"title":"登录日志","icon":"#","noCache":false}}]},{"name":"Dns-config3060","path":"/dns-config","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"域名管理","icon":"#","noCache":false},"children":[{"name":"Domain-list3061","path":"domain-list","hidden":false,"component":"dnsr1/domain/index","meta":{"title":"域名列表","icon":"#","noCache":false}},{"name":"Record-type3063","path":"record-type","hidden":false,"component":"dnsr1/domain/recordType","meta":{"title":"记录类型","icon":"#","noCache":false}},{"name":"Domain-plan3064","path":"domain-plan","hidden":false,"component":"dnsr1/domain/plan","meta":{"title":"解析套餐","icon":"#","noCache":false}},{"name":"Domain-tag2410","path":"domain-tag","hidden":false,"component":"dnsr1/domain/tag","meta":{"title":"域名标签","icon":"#","noCache":false}}]},{"name":"Record-admin3070","path":"/record-admin","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"解析管理","icon":"#","noCache":false},"children":[{"name":"Record-list3071","path":"record-list","hidden":false,"component":"dnsr1/domain/record","query":"{\"tab\":\"active\"}","meta":{"title":"解析记录","icon":"#","noCache":false}},{"name":"Deleted-records3072","path":"deleted-records","hidden":false,"component":"dnsr1/domain/record","query":"{\"tab\":\"deleted\"}","meta":{"title":"已删除记录","icon":"#","noCache":false}}]},{"name":"Users3040","path":"/users","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"用户管理","icon":"#","noCache":false},"children":[{"name":"List3041","path":"list","hidden":false,"component":"dnsr1/profile/index","meta":{"title":"用户列表","icon":"#","noCache":false}},{"name":"Member-group3081","path":"member-group","hidden":false,"component":"dnsr1/member/group","meta":{"title":"会员组","icon":"#","noCache":false}}]},{"name":"Messages3110","path":"/messages","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"消息公告","icon":"#","noCache":false},"children":[{"name":"Notice3112","path":"notice","hidden":false,"component":"system/notice/index","meta":{"title":"通知公告","icon":"#","noCache":false}}]},{"name":"Account2300","path":"/account","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"个人中心","icon":"#","noCache":false},"children":[{"name":"Console2301","path":"console","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"dashboard\"}","meta":{"title":"控制台","icon":"#","noCache":false}},{"name":"Records2302","path":"records","hidden":false,"component":"ParentView","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"解析管理","icon":"#","noCache":false},"children":[{"name":"Domains2309","path":"domains","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"domains\"}","meta":{"title":"可用域名","icon":"#","noCache":false}},{"name":"List2310","path":"list","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"records\"}","meta":{"title":"我的解析","icon":"#","noCache":false}}]},{"name":"Notifications2305","path":"notifications","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"message\"}","meta":{"title":"消息通知","icon":"#","noCache":false}},{"name":"Profile2307","path":"profile","hidden":false,"component":"system/user/profile/index","meta":{"title":"个人资料","icon":"#","noCache":false}},{"name":"Points2311","path":"points","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"recharge\"}","meta":{"title":"购买积分","icon":"#","noCache":false}},{"name":"Ledger2312","path":"ledger","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"ledger\"}","meta":{"title":"使用记录","icon":"#","noCache":false}},{"name":"Rewards2313","path":"rewards","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"rewards\"}","meta":{"title":"兑换中心","icon":"#","noCache":false}},{"name":"Realname2314","path":"realname","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"realname\"}","meta":{"title":"实名认证","icon":"#","noCache":false}}]},{"name":"Finance3200","path":"/finance","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"资金管理","icon":"#","noCache":false},"children":[{"name":"Ledger3201","path":"ledger","hidden":false,"component":"dnsr1/points/ledger","meta":{"title":"积分流水","icon":"#","noCache":false}},{"name":"Packages3202","path":"packages","hidden":false,"component":"dnsr1/payment/package","meta":{"title":"积分套餐","icon":"#","noCache":false}},{"name":"Orders3203","path":"orders","hidden":false,"component":"dnsr1/payment/order","meta":{"title":"支付订单","icon":"#","noCache":false}},{"name":"Codes3204","path":"codes","hidden":false,"component":"dnsr1/exchange/index","meta":{"title":"兑换码","icon":"#","noCache":false}},{"name":"Identity3205","path":"identity","hidden":false,"component":"dnsr1/realname/config","meta":{"title":"实名认证配置","icon":"#","noCache":false}},{"name":"Settings3206","path":"settings","hidden":false,"component":"dnsr1/config/site","query":"{\"tab\":\"epay\"}","meta":{"title":"站点配置","icon":"#","noCache":false}}]},{"name":"Operations3300","path":"/operations","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"站点运营","icon":"#","noCache":false},"children":[]}],DICTS=[{"dictCode":1,"dictType":"sys_user_sex","dictSort":0,"dictValue":"0","dictLabel":"男","status":"0","listClass":"default"},{"dictCode":2,"dictType":"sys_user_sex","dictSort":1,"dictValue":"1","dictLabel":"女","status":"0","listClass":"default"},{"dictCode":3,"dictType":"sys_user_sex","dictSort":2,"dictValue":"2","dictLabel":"未知","status":"0","listClass":"default"},{"dictCode":4,"dictType":"sys_show_hide","dictSort":0,"dictValue":"0","dictLabel":"显示","status":"0","listClass":"default"},{"dictCode":5,"dictType":"sys_show_hide","dictSort":1,"dictValue":"1","dictLabel":"隐藏","status":"0","listClass":"default"},{"dictCode":6,"dictType":"sys_normal_disable","dictSort":0,"dictValue":"0","dictLabel":"正常","status":"0","listClass":"default"},{"dictCode":7,"dictType":"sys_normal_disable","dictSort":1,"dictValue":"1","dictLabel":"停用","status":"0","listClass":"default"},{"dictCode":8,"dictType":"sys_job_status","dictSort":0,"dictValue":"0","dictLabel":"正常","status":"0","listClass":"default"},{"dictCode":9,"dictType":"sys_job_status","dictSort":1,"dictValue":"1","dictLabel":"暂停","status":"0","listClass":"default"},{"dictCode":10,"dictType":"sys_notice_status","dictSort":0,"dictValue":"0","dictLabel":"正常","status":"0","listClass":"default"},{"dictCode":11,"dictType":"sys_notice_status","dictSort":1,"dictValue":"1","dictLabel":"关闭","status":"0","listClass":"default"},{"dictCode":12,"dictType":"sys_common_status","dictSort":0,"dictValue":"0","dictLabel":"成功","status":"0","listClass":"default"},{"dictCode":13,"dictType":"sys_common_status","dictSort":1,"dictValue":"1","dictLabel":"失败","status":"0","listClass":"default"},{"dictCode":14,"dictType":"sys_yes_no","dictSort":0,"dictValue":"Y","dictLabel":"是","status":"0","listClass":"default"},{"dictCode":15,"dictType":"sys_yes_no","dictSort":1,"dictValue":"N","dictLabel":"否","status":"0","listClass":"default"},{"dictCode":16,"dictType":"sys_notice_type","dictSort":0,"dictValue":"1","dictLabel":"通知","status":"0","listClass":"default"},{"dictCode":17,"dictType":"sys_notice_type","dictSort":1,"dictValue":"2","dictLabel":"公告","status":"0","listClass":"default"},{"dictCode":18,"dictType":"sys_oper_type","dictSort":0,"dictValue":"0","dictLabel":"其它","status":"0","listClass":"default"},{"dictCode":19,"dictType":"sys_oper_type","dictSort":1,"dictValue":"1","dictLabel":"新增","status":"0","listClass":"default"},{"dictCode":20,"dictType":"sys_oper_type","dictSort":2,"dictValue":"2","dictLabel":"修改","status":"0","listClass":"default"},{"dictCode":21,"dictType":"sys_oper_type","dictSort":3,"dictValue":"3","dictLabel":"删除","status":"0","listClass":"default"},{"dictCode":22,"dictType":"sys_oper_type","dictSort":4,"dictValue":"4","dictLabel":"授权","status":"0","listClass":"default"},{"dictCode":23,"dictType":"sys_oper_type","dictSort":5,"dictValue":"5","dictLabel":"导出","status":"0","listClass":"default"},{"dictCode":24,"dictType":"sys_oper_type","dictSort":6,"dictValue":"6","dictLabel":"导入","status":"0","listClass":"default"},{"dictCode":25,"dictType":"sys_oper_type","dictSort":7,"dictValue":"7","dictLabel":"强退","status":"0","listClass":"default"},{"dictCode":26,"dictType":"sys_oper_type","dictSort":8,"dictValue":"8","dictLabel":"其他操作","status":"0","listClass":"default"},{"dictCode":27,"dictType":"sys_oper_type","dictSort":9,"dictValue":"9","dictLabel":"清空","status":"0","listClass":"default"},{"dictCode":28,"dictType":"sys_job_group","dictSort":0,"dictValue":"DEFAULT","dictLabel":"默认","status":"0","listClass":"default"},{"dictCode":29,"dictType":"sys_job_group","dictSort":1,"dictValue":"SYSTEM","dictLabel":"系统","status":"0","listClass":"default"}],CATALOG={"dns":{"aliyun":{"name":"阿里云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccessKeySecret","name":"AccessKeySecret","type":"input","required":true,"hint":"","value":"","options":{}}]},"dnspod":{"name":"腾讯云","fields":[{"key":"SecretId","name":"SecretId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretKey","name":"SecretKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"huawei":{"name":"华为云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"baidu":{"name":"百度云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"west":{"name":"西部数码","fields":[{"key":"username","name":"用户名","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"api_password","name":"API密码","type":"input","required":true,"hint":"","value":"","options":{}}]},"huoshan":{"name":"火山引擎","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"jdcloud":{"name":"京东云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccessKeySecret","name":"AccessKeySecret","type":"input","required":true,"hint":"","value":"","options":{}}]},"dnsla":{"name":"DNSLA","fields":[{"key":"apiid","name":"APIID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apisecret","name":"API密钥","type":"input","required":true,"hint":"","value":"","options":{}}]},"qingcloud":{"name":"青云","fields":[{"key":"access_key_id","name":"Access Key ID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"secret_access_key","name":"Secret Access Key","type":"input","required":true,"hint":"","value":"","options":{}}]},"bt":{"name":"宝塔域名","fields":[{"key":"AccessKey","name":"Access Key","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretKey","name":"Secret Key","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccountID","name":"Account ID","type":"input","required":true,"hint":"","value":"","options":{}}]},"cloudflare":{"name":"Cloudflare","fields":[{"key":"email","name":"邮箱地址","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apikey","name":"API密钥/令牌","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"auth","name":"认证方式","type":"radio","required":false,"hint":"","value":"0","options":{"0":"API密钥","1":"API令牌"}}]},"aws":{"name":"AWS Route 53","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"namesilo":{"name":"NameSilo","fields":[{"key":"username","name":"账户名","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apikey","name":"API Key","type":"input","required":true,"hint":"","value":"","options":{}}]},"henet":{"name":"HE DNS","fields":[{"key":"username","name":"用户名/邮箱","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"password","name":"密码","type":"input","required":true,"hint":"","value":"","options":{}}]},"spaceship":{"name":"Spaceship","fields":[{"key":"apikey","name":"API Key","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apisecret","name":"API Secret","type":"input","required":true,"hint":"","value":"","options":{}}]},"powerdns":{"name":"PowerDNS","fields":[{"key":"ip","name":"IP地址","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"port","name":"端口","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apikey","name":"API KEY","type":"input","required":true,"hint":"","value":"","options":{}}]},"technitium":{"name":"Technitium","fields":[{"key":"url","name":"Server URL","type":"input","required":true,"hint":"http://127.0.0.1:5380","value":"","options":{}},{"key":"token","name":"API Token","type":"input","required":true,"hint":"","value":"","options":{}}]},"aliyunesa":{"name":"阿里云ESA","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccessKeySecret","name":"AccessKeySecret","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"region","name":"API接入点","type":"select","required":true,"hint":"","value":"cn-hangzhou","options":{"0":{"value":"cn-hangzhou","label":"中国内地"},"1":{"value":"ap-southeast-1","label":"非中国内地"}}}]},"tencenteo":{"name":"腾讯云EO","fields":[{"key":"SecretId","name":"SecretId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretKey","name":"SecretKey","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"site_type","name":"API接入点","type":"select","required":true,"hint":"","value":"cn","options":{"0":{"value":"cn","label":"中国内地"},"1":{"value":"intl","label":"非中国内地"}}}]},"dnsmgr":{"name":"同系统对接","fields":[{"key":"base_url","name":"站点地址","type":"input","required":true,"hint":"例如：https://dns.example.com","value":"","options":{}},{"key":"uid","name":"用户 ID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"key","name":"API 密钥","type":"input","required":true,"hint":"","value":"","options":{}}]},"goedge":{"name":"GoEdge智能DNS","fields":[{"key":"base_url","name":"API节点地址","type":"input","required":true,"hint":"例如：https://api.example.com:8004","value":"","options":{}},{"key":"accessKeyId","name":"AccessKey ID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"accessKey","name":"AccessKey","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"type","name":"AccessKey类型","type":"radio","required":false,"hint":"","value":"admin","options":{"admin":"管理员","user":"用户"}},{"key":"nsClusterId","name":"DNS集群ID","type":"input","required":true,"hint":"例如：1","value":"","options":{}},{"key":"userId","name":"GoEdge用户ID（可选）","type":"input","required":false,"hint":"留空表示不指定用户","value":"","options":{}}]},"dynv6":{"name":"dynv6","fields":[{"key":"token","name":"API Token","type":"input","required":true,"hint":"","value":"","options":{}}]},"dynadot":{"name":"Dynadot","fields":[{"key":"username","name":"账户名","type":"input","required":true,"hint":"自定义标识，用于区分多个账户","value":"","options":{}},{"key":"apikey","name":"API Key","type":"input","required":true,"hint":"Dynadot API 生产密钥","value":"","options":{}}]}},"cert":{"huoshan":{"name":"火山引擎","fields":[]},"letsencrypt":{"name":"Let's Encrypt","fields":[]},"zerossl":{"name":"ZeroSSL","fields":[]},"google":{"name":"Google SSL","fields":[]},"litessl":{"name":"LiteSSL","fields":[]},"tencent":{"name":"腾讯云免费SSL","fields":[]},"aliyun":{"name":"阿里云免费SSL","fields":[]},"ucloud":{"name":"UCloud免费SSL","fields":[]},"customacme":{"name":"自定义ACME","fields":[]}}},VERSION="0.1.23"
const db = seed()
const me = db.users[0]
const ok = data => ({ code: 200, msg: '操作成功', data })
const fail = msg => { throw Object.assign(Error(msg), { demo: true }) }
const real = what => () => fail('演示站不' + what + '，安装后可正常使用')
const list = (rows, q = {}) => {
  const size = Number(q.pageSize) || 10, page = Number(q.pageNum) || 1
  return { code: 200, msg: '查询成功', total: rows.length, rows: rows.slice((page - 1) * size, page * size) }
}
// 按同名字段筛选，文字模糊、数字和状态精确
function filter(rows, q = {}) {
  const skip = ['pageNum', 'pageSize', 'orderByColumn', 'isAsc']
  return rows.filter(row => Object.entries(q).every(([k, v]) => {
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
function spend(points, bizType, description, sign = 2) {
  if (sign === 2 && me.pointBalance < points) fail('积分不足，请先充值')
  const before = me.pointBalance
  me.pointBalance += sign === 1 ? points : -points
  db.ledger.unshift({ id: ++db.next, ledgerNo: 'L2027' + db.next, userId: 1, userName: me.userName, bizType, direction: sign, changePoints: points, balanceBefore: before, balanceAfter: me.pointBalance, relatedOrderNo: '', description, createTime: stamp(Date.now()) })
}
const mine = () => db.records.filter(r => r.userId === 1)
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
    total: { registeredUsers: db.users.length, dnsRecords: db.records.length, activeDnsRecords: count(0), pausedDnsRecords: count(1) }, risk: {}, traffic: { visitors: 318 * days, pageViews: 1246 * days, sessions: 402 * days, activeVisitors: 187 * days },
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
  const c = k => db.config['site.' + k] || ''
  return ok({
    site: Object.fromEntries(['name', 'title', 'keywords', 'description', 'logo', 'icp', 'portalEnabled', 'portalTemplate', 'portalHeroImage', 'portalIntro', 'portalSlogan', 'contactImageUrl'].map(k => [k, c(k)])), stats: { domainCount: db.domains.filter(d => !d.hiddenStatus).length, recordCount: db.records.length },
    actions: { loginUrl: '/login', registerUrl: '/register', dashboardUrl: '/account/console' }, features: [], notices: db.notices.slice(0, 4), template: { code: c('portalTemplate') }, maintenance: { enabled: c('maintenanceEnabled') === '1', title: c('maintenanceTitle'), message: c('maintenanceMessage') },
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
const orderFor = v => {
  const p = v.packageId ? byId(db.packages, v.packageId) : { packageName: '自定义充值', amount: Number(v.points || v.amount), points: Number(v.points || v.amount) }
  db.orders.unshift({ ...db.orders[0], id: ++db.next, orderNo: 'P2027' + db.next, userId: 1, userName: me.userName, subject: p.packageName, packageName: p.packageName, amount: p.amount, points: p.points, paymentType: v.paymentType, status: 0, paidTime: '', gatewayTradeNo: '', createTime: stamp(Date.now()) })
  fail('演示站不发起真实支付。订单已生成，可到「资金管理 → 支付订单」补单体验到账')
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
  'POST /login': () => ({ code: 200, token: 'demo' }), 'POST /logout': () => ok(), 'POST /register': () => ok(), 'GET /captchaImage': () => ({ code: 200, captchaEnabled: false, maintenance: {} }), 'POST /unlockscreen': () => ok(),
  'POST /register/emailCode': real('发送邮件'), 'POST /forgot-password/emailCode': real('发送邮件'), 'POST /forgot-password/reset': real('重置密码'),
  'GET /getInfo': () => ({ code: 200, roles: ['admin'], permissions: ['*:*:*'], features: {}, user: me }), 'GET /getRouters': () => ok(MENUS),
  'GET /dnsr1/public/portal': portal, 'POST /dnsr1/public/visit': () => ok(), 'GET /dnsr1/public/domains': q => list(db.domains.filter(d => !d.hiddenStatus), q),
  'GET /dnsr1/dashboard/admin/overview': overview, 'GET /monitor/server': server, 'GET /monitor/logininfor/unlock/*': () => ok(), 'GET /dnsr1/version/overview': () => ok({ version: VERSION, currentVersion: VERSION }),
  'GET /system/dict/data/type/*': (v, type) => ok(DICTS.filter(d => d.dictType === type)),

  // 域名与解析
  'PUT /dnsr1/domain/admin/domains/batch': v => { const { ids = [], fields = [] } = v; for (const d of db.domains) if (!ids.length || ids.includes(d.id)) for (const f of fields) d[f] = v[f]; return ok(ids.length || db.domains.length) },
  'POST /dnsr1/domain/admin/domains/aggregate/list': v => ok(['shop.example', 'team.example', 'example.com'].map((name, i) => ({ id: (v.provider || 'php:cloudflare-' + '1'.repeat(32)) + ':' + i, name, providerCode: 'cloudflare', recordCount: 12 * (i + 1) }))),
  'POST /dnsr1/domain/admin/domains/aggregate/sync': v => { const picked = v.domains || v.items || v.rows || []; for (const x of picked) if (x.name && !db.domains.some(d => d.domainName === x.name)) db.domains.unshift({ ...db.domains[0], id: ++db.next, domainName: x.name, aggregateDomainId: x.id }); return ok(picked.length || 1) },
  'POST /dnsr1/domain/admin/domains/aggregate/certificates': () => ok([{ id: 1, type: 'universal', hosts: ['example.com', '*.example.com'], issuer: '示例签发机构', status: 'active', expires: ahead(70), expires_on: ahead(70) }]),
  'GET /dnsr1/domain/available': q => list(db.domains.filter(d => !d.hiddenStatus && (!q.keyword || d.domainName.includes(q.keyword.toLowerCase()))), q), 'GET /dnsr1/domain/plans/active/*': (v, id) => ok(db.plans.filter(p => String(p.domainId) === id)), 'GET /dnsr1/domain/record-types': () => ok(db.recordTypes.filter(t => t.status === '0')),
  'GET /dnsr1/domain/records/list': q => list(filter(mine(), q), q), 'GET /dnsr1/domain/records/*': (v, id) => ok(byId(mine(), id)),
  'POST /dnsr1/domain/records': v => { const d = byId(db.domains, v.domainId), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === d.id); if (me.pointBalance < p.soldPoints) fail('积分不足，请先充值'); const [row] = addRecord(v, 1); spend(p.soldPoints, 'DNS_CREATE', '创建解析 ' + row.fqdn); return ok(row) },
  'PUT /dnsr1/domain/records/*': (v, id) => ok(touch(id, v)), 'DELETE /dnsr1/domain/records/*': (v, ids) => removeRecords(ids), 'POST /dnsr1/domain/records/*/pause': (v, id) => ok(touch(id, { status: 1, pauseReason: '用户暂停' })), 'POST /dnsr1/domain/records/*/resume': (v, id) => ok(touch(id, { status: 0, pauseReason: '' })),
  'POST /dnsr1/domain/records/*/renew': (v, id) => { const r = byId(db.records, id), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === r.domainId); spend(p.renewalPoints, 'DNS_RENEW', '解析续费 ' + r.fqdn); return ok(touch(id, { status: 0, expireTime: stamp(Math.max(Date.now(), new Date(r.expireTime.replace(' ', 'T')).getTime()) + p.days * DAY) })) },
  'GET /dnsr1/domain/admin/records/list': q => list(filter(db.records, q), q), 'GET /dnsr1/domain/admin/records/deleted/list': q => list(filter(db.deleted, q), q), 'POST /dnsr1/domain/admin/records': v => ok(addRecord(v, v.userId || 1)[0]), 'PUT /dnsr1/domain/admin/records': v => ok(touch(v.id, v)),
  'POST /dnsr1/domain/admin/records/*/pause': (v, id) => ok(touch(id, { status: 1, pauseReason: v?.reason || v?.pauseReason || '管理员暂停' })), 'POST /dnsr1/domain/admin/records/*/resume': (v, id) => ok(touch(id, { status: 0, pauseReason: '' })), 'POST /dnsr1/domain/admin/records/*/sync-state': (v, id) => ok(touch(id, { syncStatus: 'SUCCESS', syncError: '' })),
  'POST /dnsr1/domain/admin/records/*/deleted-sync': () => ok(), 'DELETE /dnsr1/domain/admin/records/*': (v, ids) => { db.deleted = db.deleted.filter(r => !ids.split(',').includes(String(r.id))); return removeRecords(ids) }, 'POST /dnsr1/domain/admin/records/*/soft-delete': (v, id) => removeRecords(id),
  'GET /dnsr1/domain/admin/records/*/manual-policy': () => ok({}), 'POST /dnsr1/domain/admin/records/*/manual-policy': () => ok(), 'PUT /dnsr1/domain/admin/records/*/risk-detection': () => ok(), 'PUT /dnsr1/domain/admin/records/*/review-enabled': () => ok(), 'GET /dnsr1/domain/admin/records/*/ssl': () => ok({}), 'PUT /dnsr1/domain/admin/records/*/ssl': () => ok(),

  // 用户、消息与实名
  'GET /dnsr1/user-tenant/context': () => ok({ user: me, profile: { ...me, newUserGuideDismissed: 1, exchangeSpotlightDismissed: 1, realNamePlain: '' }, memberGroup: db.groups.find(g => g.id === me.memberGroupId), realnameConfigs: db.realname.filter(r => r.enabled), realnameConfig: db.realname[0] }),
  'POST /dnsr1/user-tenant/guide/dismiss': () => ok(), 'POST /dnsr1/user-tenant/rewards/spotlight/dismiss': () => ok(), 'GET /dnsr1/user-tenant/messages/list': q => list(db.messages, q), 'POST /dnsr1/user-tenant/messages/*/read': (v, id) => ok(byId(db.messages, id).readStatus = 1),
  'GET /dnsr1/user-tenant/realname/latest': () => ok({ status: 1, realNameMasked: '示*', idcardMasked: '110***********0000' }), 'POST /dnsr1/user-tenant/realname/start': real('收集身份信息'), 'POST /dnsr1/user-tenant/realname/query': real('收集身份信息'), 'GET /dnsr1/user-tenant/substation/capabilities': () => ok({}), 'GET /dnsr1/user-tenant/substation/capabilities/*/check': () => ok({}),
  'GET /dnsr1/user-tenant/admin/tenants/list': q => list([], q), 'POST /dnsr1/user-tenant/admin/tenants': () => ok(), 'PUT /dnsr1/user-tenant/admin/tenants': () => ok(), 'DELETE /dnsr1/user-tenant/admin/tenants/*': () => ok(),
  'GET /dnsr1/user-tenant/admin/profiles/list': q => list(filter(db.users, q), q), 'GET /dnsr1/user-tenant/admin/users/select': q => list(db.users.filter(u => !q.keyword || u.userName.includes(q.keyword)), { pageSize: 50 }), 'GET /dnsr1/user-tenant/admin/user-members/list': q => list(db.users, q),
  'POST /dnsr1/user-tenant/admin/profiles/quick-create': v => { const { password, ...rest } = v, id = ++db.next; db.users.push({ ...db.users[1], ...rest, id, userId: id, pointBalance: 0, accountStatus: v.status || '0', createTime: stamp(Date.now()) }); return ok() }, 'PUT /dnsr1/user-tenant/admin/profiles': v => ok(Object.assign(byId(db.users, v.userId, 'userId'), v)),
  'PUT /dnsr1/user-tenant/admin/profiles/reset-password': real('重置密码'), 'DELETE /dnsr1/user-tenant/admin/profiles/*': (v, ids) => { db.users = db.users.filter(u => u.userId === 1 || !ids.split(',').includes(String(u.userId))); return ok() },
  'POST /dnsr1/user-tenant/admin/user-members/assign': v => { const g = byId(db.groups, v.groupId || v.memberGroupId); for (const u of db.users) if ((v.userIds || [v.userId]).map(Number).includes(u.userId)) Object.assign(u, { memberGroupId: g.id, memberGroupName: g.groupName }); return ok() },
  'GET /dnsr1/user-tenant/admin/realname-config/list': q => list(filter(db.realname, q), q), 'POST /dnsr1/user-tenant/admin/realname-config': v => { const old = db.realname.find(r => r.id === v.id); if (old) Object.assign(old, v, { configRef: '' }); else db.realname.push({ ...v, id: ++db.next, configRef: '' }); return ok() },
  'GET /dnsr1/user-tenant/admin/messages/list': q => list(db.messages, q), 'POST /dnsr1/user-tenant/admin/messages': v => { db.messages.unshift({ ...v, id: ++db.next, readStatus: 0, createTime: stamp(Date.now()) }); return ok() },

  // 积分、支付与兑换
  'GET /dnsr1/points/balance': () => ok({ userId: 1, balance: me.pointBalance }), 'GET /dnsr1/points/ledger/list': q => list(db.ledger.filter(l => l.userId === 1), q), 'GET /dnsr1/points/admin/ledger/list': q => list(filter(db.ledger, q), q),
  'POST /dnsr1/points/admin/adjust': v => { const u = byId(db.users, v.userId, 'userId'), n = Number(v.points ?? v.changePoints), before = u.pointBalance, sign = Number(v.direction) === 2 ? 2 : 1; u.pointBalance = Math.max(0, before + (sign === 1 ? n : -n)); db.ledger.unshift({ id: ++db.next, ledgerNo: 'L2027' + db.next, userId: u.userId, userName: u.userName, bizType: 'ADMIN_ADJUST', direction: sign, changePoints: n, balanceBefore: before, balanceAfter: u.pointBalance, relatedOrderNo: '', description: v.reason || v.description || '管理员调整', createTime: stamp(Date.now()) }); return ok() },
  'GET /dnsr1/payment/packages': () => ok(db.packages.filter(p => p.visibleToUser && p.status === '0')), 'POST /dnsr1/payment/orders': orderFor, 'GET /dnsr1/payment/orders/*': (v, no) => ok(byId(db.orders, no, 'orderNo')), 'GET /dnsr1/payment/admin/orders/list': q => list(filter(db.orders, q), q),
  'POST /dnsr1/payment/admin/orders/*/supplement': (v, no) => { const o = byId(db.orders, no, 'orderNo'); if (o.status === 1) fail('订单已支付'); Object.assign(o, { status: 1, paidTime: stamp(Date.now()), gatewayTradeNo: 'DEMO' + db.next }); if (o.userId === 1) spend(o.points, 'RECHARGE', '积分充值', 1); return ok() },
  'GET /dnsr1/exchange/my-codes': () => ok([]), 'GET /dnsr1/exchange/tasks': () => ok([]), 'GET /dnsr1/exchange/tasks/admin/list': q => list([], q), 'POST /dnsr1/exchange/tasks/admin/save': () => ok(), 'GET /dnsr1/exchange/admin/codes/list': q => list(db.codes, q), 'GET /dnsr1/exchange/admin/settings': () => ok({}), 'PUT /dnsr1/exchange/admin/settings': () => ok(),
  'POST /dnsr1/exchange/admin/codes/generate': v => { const made = Array.from({ length: Number(v.count) || 1 }, () => ({ id: ++db.next, codeValue: 'DEMO-' + db.next + '-' + Math.random().toString(36).slice(2, 8).toUpperCase(), points: Number(v.points) })); db.codes.unshift(...made); return ok(made) },
  'GET /dnsr1/exchange/admin/rainyun/subusers/list': q => list([], q), 'POST /dnsr1/exchange/admin/rainyun/subusers/sync': real('连接雨云'), 'POST /dnsr1/exchange/admin/rainyun/test': real('连接雨云'),
  'POST /dnsr1/exchange/redeem': v => { const code = String(v.code || v.codeValue || '').trim(), i = db.codes.findIndex(c => c.codeValue === code); if (i < 0) fail('兑换码无效。可先到「资金管理 → 兑换码」生成一个'); const [c] = db.codes.splice(i, 1); spend(c.points, 'EXCHANGE_CODE', '兑换码到账', 1); return ok({ points: c.points }) },

  // 站点与账户设置
  'GET /dnsr1/system-config/admin/config': () => ok(db.config), 'GET /dnsr1/system-config/user/config': () => ok(db.config), 'PUT /dnsr1/system-config/admin/config': v => ok(Object.assign(db.config, v)), 'POST /dnsr1/system-config/admin/config/test/*': () => ok({ success: false, message: '演示站不连接外部服务，安装后可测试' }), 'POST /dnsr1/system-config/admin/compat-import/huanying': real('导入旧库'),
  'GET /dnsr1/system-config/admin/plugins': () => ok({ php: '8.3', plugins: CATALOG, accounts: db.accounts, configured: [...Object.keys(db.certs).map(c => 'plugins.cert.' + c)] }), 'POST /dnsr1/system-config/admin/plugins': plugins,
  'GET /dnsr1/api-key': () => ok(db.apiKey || { configured: false }), 'POST /dnsr1/api-key': real('签发密钥'), 'POST /dnsr1/api-key/reset': real('签发密钥'), 'DELETE /dnsr1/api-key': real('修改密钥'),
  'GET /system/notice/user/list': q => list(db.notices.filter(n => n.status === '0'), q), 'GET /system/notice/user/popup': () => ok(null), 'GET /system/notice/public/register-popup': () => ok(null), 'GET /system/notice/user/*': (v, id) => ok(byId(db.notices, id, 'noticeId')),
  'GET /system/notice/listTop': () => ({ ...ok(db.notices.slice(0, 5)), unreadCount: db.notices.filter(n => !n.isRead).length }), 'POST /system/notice/markRead': (v, q) => { for (const n of db.notices) if (String(n.noticeId) === String(q?.noticeId)) n.isRead = true; return ok() }, 'POST /system/notice/markReadAll': () => { for (const n of db.notices) n.isRead = true; return ok() },
  'GET /system/user/profile': () => ({ ...ok(me), roleGroup: '超级管理员', postGroup: '', mailEnabled: false, emailCodeEnabled: false }), 'PUT /system/user/profile': v => ok(Object.assign(me, { nickName: v.nickName ?? me.nickName, email: v.email ?? me.email, sex: v.sex ?? me.sex })), 'POST /system/user/profile/emailCode': real('发送邮件'), 'PUT /system/user/profile/updatePwd': real('修改密码'),
  'POST /system/user/profile/avatar': real('保存上传文件'), 'POST /common/upload': real('保存上传文件'), 'POST /system/user/impersonate/*': real('以用户身份登录'),

  // 角色与其它系统页
  'PUT /system/role/changeStatus': v => ok(byId(db.roles, v.roleId, 'roleId').status = v.status), 'PUT /system/role/dataScope': v => ok(Object.assign(byId(db.roles, v.roleId, 'roleId'), v)), 'GET /system/role/deptTree/*': () => ({ code: 200, checkedKeys: [], depts: [{ id: 100, label: '总部' }] }),
  'GET /system/role/authUser/allocatedList': q => list(Number(q.roleId) === 1 ? [me] : Number(q.roleId) === 2 ? db.users.slice(1) : [], q), 'GET /system/role/authUser/unallocatedList': q => list(db.users, q), 'PUT /system/role/authUser/cancel': () => ok(), 'PUT /system/role/authUser/cancelAll': () => ok(), 'PUT /system/role/authUser/selectAll': () => ok(),
  'GET /system/menu/treeselect': () => ok(roleMenus()), 'GET /system/menu/roleMenuTreeselect/*': () => ({ code: 200, checkedKeys: [], menus: roleMenus() }), 'GET /system/user/deptTree': () => ok([{ id: 100, label: '总部' }]), 'GET /system/user/list': q => list(filter(db.users, q), q), 'GET /system/config/configKey/*': () => ({ code: 200, msg: '' }),
})

const compiled = Object.entries(routes).map(([key, handler]) => {
  const [method, path] = key.split(' ')
  return { method, handler, stars: path.split('*').length, test: RegExp('^' + path.replaceAll('*', '([^/]+)') + '$') }
}).sort((a, b) => a.stars - b.stars)
const findRoute = (method, path) => compiled.find(r => r.method === method && r.test.test(path))
function dispatch(method, path, query, body) {
  const route = findRoute(method, path)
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

// 拦住本站接口请求，由 api.js 在浏览器里回答，任何数据都不会发往服务器。
const ROOT = '/RustDNS/', API = '/prod-api'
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

})()
