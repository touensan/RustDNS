export function formatPoints(value) {
  if (value === undefined || value === null || value === '') return '0'
  const number = Number(value)
  return Number.isNaN(number) ? value : String(Number(number.toFixed(4)))
}

export function formatAmount(value, precision = 2) {
  if (value === undefined || value === null || value === '') return Number(0).toFixed(precision)
  const number = Number(value)
  return Number.isNaN(number) ? value : number.toFixed(precision)
}

export function formatDisplayId(value) {
  if (value === undefined || value === null || value === '') return ''
  const text = String(value).replace(/^0+/, '') || '0'
  if (!/^\d+$/.test(text)) return value
  return String(Number(text))
}

export function sanitizeLegacyText(value) {
  if (value === undefined || value === null || value === '') return ''
  const parts = String(value).split(/[；;]/).map(item => item.trim()).filter(Boolean)
  return parts.filter(item => {
    if (/^legacy_[a-z0-9_]+=\d+$/i.test(item)) return false
    if (/^batch=/i.test(item)) return false
    if (/^SSL正文未迁移/i.test(item)) return false
    if (/^legacy secrets intentionally not migrated/i.test(item)) return false
    if (/^微信QQ无拦截$/i.test(item)) return false
    return true
  }).join('；')
}

export function formatBizType(value) {
  const text = String(value || '')
  const map = {
    RECHARGE: '积分充值',
    PAYMENT_TEST: '支付测试',
    ADMIN_ADJUST: '管理员调整',
    EXCHANGE_CODE: '兑换码到账',
    RAINYUN_SPEND: '推广达人返积分',
    REGISTER_BONUS: '注册赠送',
    DNS_CREATE: '创建解析',
    DNS_EDIT: '编辑解析',
    DNS_RENEW: '解析续费',
    DNS_RECORD: '解析消费',
    LEGACY_TYPE_0: '旧系统订单',
    LEGACY_TYPE_1: '旧系统暂停',
    LEGACY_TYPE_2: '旧系统充值',
    LEGACY_TYPE_3: '旧系统扣费',
    LEGACY_TYPE_4: '旧系统调整',
    LEGACY_TYPE_5: '旧系统套餐',
    LEGACY_TYPE_6: '旧系统用户组'
  }
  return map[text] || (text.indexOf('LEGACY_TYPE_') === 0 ? '旧系统流水' : text)
}
