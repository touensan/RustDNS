// One plain sentence per screen, written for a site owner rather than a DNS engineer.
// Titles come from the menu, so a renamed menu item renames its page as well.
const help = {
  '/index': '',
  '/site/settings': '设置站点名称、前台外观、支付和邮箱。每个分组单独保存，不影响其他分组。',
  '/dns-config/domain-list': '用户可以在这些主域名下创建自己的二级域名。先连接 DNS 供应商，再从供应商导入域名。',
  '/dns-config/accounts': 'DNS 供应商是托管域名解析的平台，例如阿里云、腾讯云或 Cloudflare。连接后才能导入域名并自动下发解析。',
  '/dns-config/cert-accounts': '证书签发平台的账户。添加后即可在“SSL 证书订单”里申请证书。',
  '/dns-config/orders': '为自己的域名申请 HTTPS 证书，签发后在这里下载。',
  '/dns-config/record-type': '决定用户可以创建哪些类型的解析。多数站点只需要 A 和 CNAME。',
  '/dns-config/domain-plan': '设置每个域名可购买的时长和所需积分。',
  '/dns-config/domain-tag': '给域名加标签，方便用户筛选。',
  '/record-admin/record-list': '查看全部用户的解析记录。修改后会自动同步到 DNS 供应商。',
  '/record-admin/deleted-records': '已经删除的解析记录，供核对和重新同步。',
  '/users/list': '查看注册用户，调整积分、会员组和账号状态。',
  '/users/member-group': '不同会员组可以使用不同的域名和折扣。',
  '/messages/notice': '发布后，用户会在控制台看到公告。',
  '/finance/ledger': '积分的每一次增加和扣除都会记录在这里。',
  '/finance/packages': '用户购买积分时看到的套餐。',
  '/finance/orders': '用户的充值订单。已付款但积分没有到账时，先在这里核对订单状态。',
  '/finance/codes': '生成兑换码发给用户，用户兑换后获得积分。',
  '/system/user': '管理可以登录后台的账号和角色。',
  '/system/role': '角色决定一个账号能看到哪些菜单、能做哪些操作。',
  '/system/menu': '调整后台菜单的名称、顺序和显示状态。不熟悉时建议保持默认。',
  '/system/dept': '按部门划分数据权限。个人站点可以不设置。',
  '/system/post': '维护岗位名称。个人站点可以不设置。',
  '/system/dict': '系统下拉选项的内容，通常不需要修改。',
  '/system/config': '系统运行参数，通常不需要修改。修改前请记下原来的值。',
  '/monitor/online': '当前登录的账号。发现异常登录时可以强制下线。',
  '/monitor/server': '服务器的 CPU、内存和磁盘使用情况。',
  '/monitor/job': '系统自动执行的任务，通常不需要修改。',
  '/logs/operlog': '谁在什么时间做了什么操作。',
  '/logs/logininfor': '每一次登录的时间、地址和结果。',
  '/account/records/domains': '选一个主域名，填写前缀和要指向的地址，就能得到自己的二级域名。',
  '/account/records/list': '你创建的全部解析。到期前请及时续费。',
  '/account/notifications': '站点发给你的消息和到期提醒。',
  '/account/profile': '修改联系方式、登录密码和 API 密钥。',
  '/user/profile': '修改联系方式、登录密码和 API 密钥。',
  '/account/points': '积分用于创建和续费解析。',
  '/account/ledger': '积分的充值和使用明细。',
  '/account/rewards': '输入站长提供的兑换码领取积分。',
  '/help/realname': '腾讯云和阿里云的开通步骤、价格和填写方法。',
  '/account/realname': '部分域名要求实名后才能创建解析。'
}

export function pageHelp(path) {
  return help[String(path || '').replace(/\/+$/, '')] || ''
}
