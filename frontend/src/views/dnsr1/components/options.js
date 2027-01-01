import { dnsr1StatusText } from '@/utils/dnsr1Status'

export const normalStatusOptions = [
  { label: '正常', value: '0', type: 'success' },
  { label: '停用', value: '1', type: 'danger' }
]

export const numericStatusOptions = [
  { label: '正常', value: 0, type: 'success' },
  { label: '停用', value: 1, type: 'danger' },
  { label: '暂停', value: 2, type: 'warning' }
]

export const domainStatusOptions = [
  { label: '启用', value: 0, type: 'success' },
  { label: '禁用', value: 1, type: 'danger' }
]

export const hiddenStatusOptions = [
  { label: '显示', value: 0, type: 'success' },
  { label: '隐藏', value: 1, type: 'info' }
]

export const blockStatusOptions = [
  { label: '未拦截', value: 0, type: 'success' },
  { label: '已拦截', value: 1, type: 'danger' },
  { label: '提示访问', value: 2, type: 'warning' }
]

export const recordStatusOptions = [
  { label: '正常', value: 0, type: 'success' },
  { label: '暂停', value: 1, type: 'warning' },
  { label: '过期', value: 2, type: 'info' }
]

export const filingTypeOptions = [
  { label: '已备案', value: 0, type: 'success' },
  { label: '未备案', value: 1, type: 'info' },
  { label: '阿里云企业备案', value: 2, type: 'success' },
  { label: '阿里云个人备案', value: 3, type: 'success' },
  { label: '腾讯云企业备案', value: 4, type: 'success' },
  { label: '腾讯云个人备案', value: 5, type: 'success' }
]

export const yesNoOptions = [
  { label: '否', value: 0, type: 'info' },
  { label: '是', value: 1, type: 'success' }
]

export const riskLevelOptions = [
  { label: '未知', value: 'UNKNOWN', type: 'info' },
  { label: '安全', value: 'SAFE', type: 'success' },
  { label: '低危', value: 'LOW', type: 'info' },
  { label: '中危', value: 'MEDIUM', type: 'warning' },
  { label: '高危', value: 'HIGH', type: 'danger' },
  { label: '严重', value: 'CRITICAL', type: 'danger' }
]

export const aiRiskLabelOptions = [
  { label: '正常', value: '正常', type: 'success' },
  { label: '风险', value: '风险', type: 'warning' },
  { label: '违规', value: '违规', type: 'danger' },
  { label: '违法', value: '违法', type: 'danger' },
  { label: '命中', value: '命中', type: 'danger' }
]

export const paymentStatusOptions = [
  { label: '待支付', value: 0, type: 'warning' },
  { label: '已支付', value: 1, type: 'success' },
  { label: '失败', value: 2, type: 'danger' },
  { label: '取消', value: 3, type: 'info' }
]

export const pointPackageTypeOptions = [
  { label: '普通充值', value: 'NORMAL', type: 'success' },
  { label: '支付测试', value: 'PAYMENT_TEST', type: 'warning' }
]

export const ledgerDirectionOptions = [
  { label: '收入', value: 1, type: 'success' },
  { label: '支出', value: 2, type: 'danger' }
]

export const ledgerBizTypeOptions = [
  { label: '积分充值', value: 'RECHARGE' },
  { label: '支付测试', value: 'PAYMENT_TEST' },
  { label: '管理员调整', value: 'ADMIN_ADJUST' },
  { label: '注册赠送', value: 'REGISTER_BONUS' },
  { label: '兑换码到账', value: 'EXCHANGE_CODE' },
  { label: '创建解析', value: 'DNS_CREATE' },
  { label: '编辑解析', value: 'DNS_EDIT' },
  { label: '解析续费', value: 'DNS_RENEW' },
  { label: '旧系统充值', value: 'LEGACY_TYPE_2' },
  { label: '旧系统扣费', value: 'LEGACY_TYPE_3' },
  { label: '旧系统调整', value: 'LEGACY_TYPE_4' }
]

export function findOption(options, value) {
  const list = options || []
  return list.find(item => String(item.value) === String(value))
}

export function optionLabel(options, value) {
  const option = findOption(options, value)
  return option ? option.label : dnsr1StatusText(value, 'generic')
}

export function optionType(options, value) {
  const option = findOption(options, value)
  return option ? option.type : ''
}
