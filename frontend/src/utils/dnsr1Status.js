const STATUS_MAPS = {
  risk: {
    UNKNOWN: '待确认', SAFE: '正常', LOW: '低风险', MEDIUM: '风险', HIGH: '违规',
    CRITICAL: '违法', HIT: '命中', BLOCKED: '已封禁'
  },
  task: {
    NEW: '待处理', PENDING: '待处理', SUBMITTED: '检测中', QUEUED: '排队中', DETECTING: '检测中',
    RUNNING: '处理中', SAFE: '正常', RISKY: '有风险', REVIEW: '待复核', HOLD: '待议',
    DISPOSED: '已处置', DONE: '已完成', COMPLETED: '已完成', SUCCESS: '已完成', FAILED: '失败',
    SKIP: '已跳过', SKIPPED: '已跳过', COMMAND_HOLD: '指挥官待议',
    COMMAND_SKIPPED: '指挥官已跳过', RECORD_PAUSED: '解析已暂停', DISABLED: '未启用'
  },
  model: {
    PENDING: '待提交', SUBMITTED: '检测中', RUNNING: '检测中', DETECTING: '检测中',
    COMPLETED: '已完成', DONE: '已完成', SUCCESS: '已完成', FAILED: '失败',
    DISABLED: '未启用', SKIPPED: '未启用', TEST: '测试'
  },
  decision: {
    EXECUTE: '执行检测', RULE_ONLY: '仅按规则判断', HOLD: '待议', COMMAND_HOLD: '待议',
    SKIP: '跳过检测', COMMAND_SKIPPED: '跳过检测', FINALIZE: '完成判断',
    FINAL_DECISION: '完成判断', FORMAL_SITE_REVIEW: '正式站流量确认'
  },
  phase: {
    PRE_DETECTION: '检测前调度', POST_DETECTION: '检测后复核', FINAL_DECISION: '最终判断',
    RECONCILIATION: '策略核对'
  },
  action: {
    NONE: '无动作', MARK_REVIEW: '转人工复核', PAUSE_RECORD_AND_SITE: '暂停解析和站点',
    PAUSE_RECORD: '暂停解析', PAUSE_SITE: '暂停站点', RESUME_RECORD_AND_SITE: '恢复解析和站点',
    RESUME_RECORD: '恢复解析', RESUME_SITE: '恢复站点', MARK_SAFE: '标记正常',
    APPEAL_RESOLVED: '申诉已处理', CREATE: '创建', UPDATE: '更新', DELETE: '删除'
  },
  disposition: {
    NONE: '未处置', REVIEW_REQUIRED: '待人工复核', AUTO_BLOCKED: '已自动封禁',
    AUTO_BLOCK_FAILED: '自动封禁失败', MANUAL_HANDLED: '已人工处理',
    FORMAL_SITE_REVIEW: '正式站流量确认', PENDING_OBSERVATION: '待议观察中',
    QUIET_OBSERVATION: '静默观察', SAFE_FEEDBACK_HOLD: '安全反馈观察中'
  },
  review: { NONE: '无需复核', PENDING: '待复核', REVIEWED: '已复核' },
  priority: { LOW: '低', MEDIUM: '中', HIGH: '高', URGENT: '紧急' },
  evidence: { RULE: '规则证据', MODEL: '模型证据', STATIC_SPA: 'SPA静态证据', SNAPSHOT: '快照证据', MANUAL: '人工证据' },
  sync: {
    LOCAL_ONLY: '仅本地保存', NEW: '待同步', PENDING: '待同步', QUEUED: '排队中', RUNNING: '同步中',
    SYNCED: '已完成', SUCCESS: '已完成', APPLIED: '已应用', FAILED: '同步失败', SKIPPED: '未启用'
  },
  migration: { APPLIED: '已应用', BASELINE: '基线记录', FAILED: '失败', PENDING: '待应用' },
  snapshot: {
    FULL: '完整快照', PARTIAL: '部分快照', METADATA_ONLY: '仅元数据', SKIPPED: '已跳过',
    ORIGIN_DIRECT_RENDER: '源站直连渲染'
  },
  source: { URL: '链接', SPA_ROUTE: 'SPA路由', TEXT: '文本', IMAGE: '图片', HOMEPAGE: '首页' },
  proxy: {
    BOUND: '已绑定', UNBOUND: '未绑定', ACTIVE: '已接入', PAUSED: '已暂停', PLANNED: '计划中',
    APPLIED: '已应用', LOCAL_ONLY: '仅本地保存', PENDING: '待处理', FAILED: '失败', SUCCESS: '成功'
  },
  actionStatus: { PENDING: '待执行', RUNNING: '执行中', SUCCESS: '成功', FAILED: '失败', SKIPPED: '已跳过' },
  environment: {
    NORMAL: '正常', SUSPECT: '存疑', CHALLENGE: '验证或阻断', BLOCKED: '已阻断', READY: '正常',
    MISSING_BROWSER: '缺少浏览器', FONT_MISSING: '缺少中文字体', LAUNCH_FAILED: '启动失败', UNAVAILABLE: '不可用'
  }
}

const GENERIC_MAP = Object.assign({}, STATUS_MAPS.task, STATUS_MAPS.risk, STATUS_MAPS.model,
  STATUS_MAPS.decision, STATUS_MAPS.phase, STATUS_MAPS.action, STATUS_MAPS.disposition,
  STATUS_MAPS.priority, STATUS_MAPS.evidence, STATUS_MAPS.snapshot, STATUS_MAPS.source)

export function dnsr1StatusText(value, kind = 'task') {
  if (value === undefined || value === null || value === '') return '-'
  const text = String(value).trim()
  const key = text.toUpperCase()
  const map = STATUS_MAPS[kind] || GENERIC_MAP
  if (map[key]) return map[key]
  if (/^[A-Z][A-Z0-9_]*$/.test(key)) return '待确认状态'
  return text
}

export function localizeDnsr1Text(value) {
  if (value === undefined || value === null || value === '') return ''
  let text = String(value)
  Object.keys(GENERIC_MAP).sort((left, right) => right.length - left.length).forEach(key => {
    const pattern = new RegExp(`(^|[^A-Z0-9_])${key}(?=$|[^A-Z0-9_])`, 'g')
    text = text.replace(pattern, (match, prefix) => prefix + GENERIC_MAP[key])
  })
  return text
}
