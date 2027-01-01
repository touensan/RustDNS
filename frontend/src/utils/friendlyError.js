const adapterNames = {
  aggregateDns: '彩虹聚合 DNS 上游',
  epay: '易支付接口',
  cdnfly: 'CDNFly 接口',
  risk: '风险检测接口',
  bt: '宝塔面板接口',
  mail: '邮件服务'
}

const fieldNames = {
  baseUrl: '接口地址',
  accessKey: '账号或访问密钥',
  secretKey: '接口密钥',
  uid: '用户 ID',
  pid: '商户 ID'
}

function adapterLabel(message) {
  const match = String(message || '').match(/^([A-Za-z][\w-]*)\s+adapter\b/i)
  const code = match ? match[1] : ''
  return adapterNames[code] || '当前上游服务'
}

function missingFieldLabels(message) {
  const part = String(message || '').split(':').slice(1).join(':')
  return part.split(',')
    .map(item => item.trim())
    .filter(Boolean)
    .map(item => fieldNames[item] || item)
    .join('、')
}

export function friendlyErrorMessage(input, fallback = '操作没有完成，请稍后重试。') {
  const raw = String(input || '').trim()
  if (!raw) return fallback

  if (/aggregateDns\s+adapter\s+is\s+disabled/i.test(raw)) {
    return '尚未配置或启用彩虹聚合 DNS 上游，请先到“系统配置 → DNS 接口”完成配置并开启。'
  }
  if (/adapter\s+is\s+disabled/i.test(raw)) {
    return `${adapterLabel(raw)}尚未启用，请先完成配置并开启后再试。`
  }
  if (/adapter\s+configuration\s+is\s+incomplete/i.test(raw)) {
    const fields = missingFieldLabels(raw)
    return `${adapterLabel(raw)}配置不完整${fields ? `，请补充：${fields}` : ''}。`
  }
  if (/External HTTP request failed:\s*(\d+)/i.test(raw)) {
    const status = raw.match(/External HTTP request failed:\s*(\d+)/i)
    return `上游服务返回异常${status ? `（状态码 ${status[1]}）` : ''}，请检查接口配置或稍后重试。`
  }
  if (/Network Error/i.test(raw)) return '暂时无法连接服务器，请检查网络后重试。'
  if (/timeout|timed out/i.test(raw)) return '服务响应超时，请稍后重试；若反复出现，请检查上游接口是否正常。'
  if (/connection refused|failed to connect|connection reset/i.test(raw)) return '无法连接上游服务，请检查接口地址和服务状态。'
  if (/duplicate entry/i.test(raw)) return '这条数据已经存在，请勿重复添加。'
  if (/not found/i.test(raw)) return '没有找到对应数据，可能已被删除，请刷新后重试。'
  if (/unauthorized|status code 401/i.test(raw)) return '接口身份验证失败，请检查账号或密钥。'
  if (/forbidden|status code 403/i.test(raw)) return '当前账号没有执行此操作的权限。'
  if (/epay .*required/i.test(raw)) return '易支付配置不完整，请检查接口地址、商户 ID、密钥和回调地址。'
  if (/RSA signing failed|MD5 signing failed/i.test(raw)) return '支付签名生成失败，请检查支付密钥格式。'
  if (/risk targetUrl is required/i.test(raw)) return '请填写需要检测的完整网址。'
  if (/risk contentText is required/i.test(raw)) return '请填写需要检测的文字内容。'
  if (/local AI model is required/i.test(raw)) return '尚未选择本地 AI 模型，请先到 AI 配置中选择模型。'

  // 后端已经给出中文解释时保留中文，但去掉冒号后明显属于堆栈、SQL 或英文异常的技术尾巴。
  if (/[\u4e00-\u9fff]/.test(raw)) {
    const parts = raw.split(/[：:]/)
    if (parts.length > 1 && /[A-Za-z]{4,}/.test(parts.slice(1).join(':')) && !/[\u4e00-\u9fff]/.test(parts.slice(1).join(':'))) {
      return `${parts[0]}，请稍后重试；若反复出现，请联系管理员。`
    }
    return raw
  }

  if (/^[\x00-\x7F]+$/.test(raw)) {
    return '操作没有完成，请检查相关配置后重试；若反复出现，请联系管理员。'
  }
  return raw
}

export default friendlyErrorMessage
