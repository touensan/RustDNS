<template>
  <el-dialog
    title="人工策略"
    :visible.sync="visible"
    :fullscreen="expanded"
    width="min(880px, calc(100vw - 24px))"
    top="5vh"
    append-to-body
    custom-class="dnsr1-policy-dialog"
    :close-on-click-modal="false"
    @opened="scheduleDraw"
    @closed="$emit('close')"
  >
    <div class="dnsr1-policy-panel" v-loading="loading && !stats">
      <div class="dnsr1-policy-heading">
        <div><strong>{{ record.fqdn || record.domainName || (stats && stats.host) || '解析 #' + record.id }}</strong>
          <div class="dnsr1-policy-muted" v-if="stats">{{ stats.date }} · 北京时间<span v-if="stats.ports"> · 端口 {{ stats.ports.split(',').join(' / ') }}</span></div>
        </div>
        <el-button size="mini" icon="el-icon-refresh" :loading="loading && !!stats" :disabled="saving" @click="load">刷新</el-button>
      </div>
      <el-alert v-if="loadError" title="流量数据加载失败" type="error" :closable="false" show-icon />
      <template v-if="stats">
        <el-alert v-if="!stats.attributable" title="域名归属不唯一，暂无可用流量统计" type="warning" :closable="false" show-icon />
        <template v-else>
          <div class="dnsr1-policy-kpis" aria-label="今日访问统计">
            <div v-for="metric in metrics" :key="metric.key">
              <span>{{ metric.today }}</span>
              <strong>{{ displayMetric(metric.key, stats[metric.key]) }}</strong>
            </div>
          </div>
          <section class="dnsr1-policy-chart-section" aria-label="最近24小时访问趋势">
            <div class="dnsr1-policy-section-head">
              <div><h3>近 24 小时趋势</h3><span class="dnsr1-policy-muted">每小时统计 · CDN 日志</span></div>
              <el-button size="mini" :icon="expanded ? 'el-icon-minus' : 'el-icon-full-screen'" @click="toggleExpanded">
                {{ expanded ? '退出放大' : '放大图表' }}
              </el-button>
            </div>
            <div class="dnsr1-policy-controls">
              <el-radio-group v-model="metric" size="mini" aria-label="趋势指标" @change="scheduleDraw">
                <el-radio-button v-for="item in metrics" :key="item.key" :label="item.key">{{ item.label }}</el-radio-button>
              </el-radio-group>
              <el-radio-group v-model="hours" size="mini" aria-label="图表时间范围" @change="setHours">
                <el-radio-button v-for="option in [24, 12, 6]" :key="option" :label="option">{{ option }} 小时</el-radio-button>
              </el-radio-group>
            </div>
            <canvas ref="chart" class="dnsr1-policy-canvas" :class="{ 'is-expanded': expanded }" role="img"
              :aria-label="'最近 ' + hours + ' 小时' + currentMetric.label + '趋势'" @mousemove="selectPoint" @click="selectPoint" />
            <label v-if="hours < 24" class="dnsr1-policy-pan">时间窗口
              <input type="range" min="0" :max="24 - hours" :value="offset" @input="pan">
            </label>
            <div v-if="activePoint" class="dnsr1-policy-point" aria-live="polite">
              <span>{{ shortTime(activePoint.start) }} – {{ shortTime(activePoint.end) }}</span>
              <span v-for="item in metrics" :key="item.key">{{ item.label }} <b>{{ displayMetric(item.key, activePoint[item.key]) }}</b></span>
            </div>
            <div v-if="!hasTrend" class="dnsr1-policy-muted">近 24 小时暂无访问日志</div>
          </section>
        </template>

        <section class="dnsr1-policy-settings" aria-label="每日独立 IP 限额">
          <div class="dnsr1-policy-section-head">
            <div><h3>每日独立 IP 限额</h3><span class="dnsr1-policy-muted">超过限额自动暂停解析 · 每日 00:00 重新计数</span></div>
            <el-tag :type="stats.enabled ? 'success' : 'info'" size="small">{{ stats.enabled ? '已启用' : '未启用' }}</el-tag>
          </div>
          <div class="dnsr1-policy-fields">
            <label class="dnsr1-policy-toggle">启用策略
              <el-switch v-model="enabled" :disabled="saving || !stats.attributable && !stats.enabled" aria-label="启用每日 IP 限额" />
            </label>
            <label>每日上限
              <el-input-number v-model="dailyLimit" :min="1" :max="maxLimit" :precision="0" :step="1"
                :controls="false" size="small" :disabled="saving || !stats.attributable" aria-label="每日独立 IP 上限" />
              <span class="dnsr1-policy-muted">IP / 日</span>
            </label>
            <div class="dnsr1-policy-presets">
              <el-button v-for="preset in [50, 100, 200]" :key="preset" size="mini" :plain="dailyLimit !== preset"
                :type="dailyLimit === preset ? 'primary' : undefined" :disabled="saving || !stats.attributable"
                @click="dailyLimit = preset">{{ preset }}</el-button>
            </div>
          </div>
          <div v-if="stats.attributable && enabled && validLimit" class="dnsr1-policy-progress">
            <el-progress :percentage="usedPercent" :show-text="false" :stroke-width="6" :color="overLimit ? '#d94a4a' : '#45494f'" />
            <span>今日 {{ number(stats.uniqueIps) }} / {{ number(dailyLimit) }} IP</span>
          </div>
          <el-alert v-if="overLimit && changed" title="今日访问已超过填写的限额，保存后将触发暂停解析" type="warning" :closable="false" show-icon />
        </section>
      </template>
    </div>
    <div slot="footer" class="dnsr1-policy-footer">
      <span class="dnsr1-policy-muted" v-if="stats && stats.attributable">更新于 {{ stats.updatedAt.slice(11) }}</span>
      <div>
        <el-button size="small" @click="visible = false">关闭</el-button>
        <el-button size="small" type="primary" :loading="saving" :disabled="!canSave" @click="save">保存策略</el-button>
      </div>
    </div>
  </el-dialog>
</template>

<script>
import { getAdminDnsRecordManualPolicy, setAdminDnsRecordManualPolicy } from '@/api/dnsr1/domain'

const metrics = [
  { key: 'uniqueIps', today: '今日独立 IP', label: '独立 IP', color: '#45494f' },
  { key: 'requestCount', today: '今日访问量', label: '访问量', color: '#0c8880' },
  { key: 'trafficBytes', today: '今日下行流量', label: '下行流量', color: '#45494f' }
]
const integer = new Intl.NumberFormat('zh-CN')

export default {
  name: 'ManualTrafficPolicy',
  props: { record: { type: Object, required: true } },
  data() {
    return {
      metrics, visible: true, expanded: false, stats: null, loading: false, loadError: false, saving: false,
      enabled: false, dailyLimit: 50, maxLimit: 2147483647, metric: 'uniqueIps', hours: 24, offset: 0, selected: 23,
      chartLeft: 56
    }
  },
  computed: {
    trend() { return this.stats ? this.stats.hourly : [] },
    points() { return this.trend.slice(this.offset, this.offset + this.hours) },
    activePoint() { return this.points[this.selected] },
    currentMetric() { return this.metrics.find(item => item.key === this.metric) },
    hasTrend() { return this.trend.some(point => point.requestCount > 0) },
    validLimit() { return Number.isInteger(this.dailyLimit) && this.dailyLimit > 0 && this.dailyLimit <= this.maxLimit },
    changed() {
      return !!this.stats && (this.enabled !== this.stats.enabled ||
        this.enabled && this.dailyLimit !== this.stats.dailyLimit)
    },
    canSave() {
      return this.changed && !this.loading && !this.saving && (!this.enabled || (this.validLimit && this.stats.attributable))
    },
    overLimit() { return this.enabled && this.validLimit && this.stats.uniqueIps > this.dailyLimit },
    usedPercent() { return Math.min(100, Math.round(this.stats.uniqueIps / this.dailyLimit * 100)) }
  },
  created() { this.load() },
  mounted() { window.addEventListener('resize', this.scheduleDraw) },
  beforeDestroy() { window.removeEventListener('resize', this.scheduleDraw) },
  methods: {
    load() {
      if (this.loading) return
      const keepEdits = this.changed
      this.loading = true
      this.loadError = false
      return getAdminDnsRecordManualPolicy(this.record.id).then(({ data }) => {
        if (!Array.isArray(data.hourly)) throw new Error('策略面板数据版本不匹配')
        this.stats = data
        if (!keepEdits) this.setForm(data)
        this.scheduleDraw()
      }).catch(() => { this.loadError = true }).finally(() => { this.loading = false })
    },
    setForm(data) {
      this.enabled = data.enabled
      this.dailyLimit = data.dailyLimit
    },
    save() {
      if (!this.canSave) return
      this.saving = true
      return setAdminDnsRecordManualPolicy(this.record.id, {
        enabled: this.enabled,
        dailyLimit: this.enabled ? this.dailyLimit : this.stats.dailyLimit
      }).then(({ data }) => {
        this.stats = data
        this.setForm(data)
        this.scheduleDraw()
        this.$modal.msgSuccess(data.enabled ? '策略已保存' : '策略已停用')
      }).catch(() => {}).finally(() => { this.saving = false })
    },
    number(value) { return integer.format(value || 0) },
    shortTime(value) { return value.slice(5, 16) },
    displayMetric(key, value) {
      if (key !== 'trafficBytes') return this.number(value)
      let size = Number(value) || 0
      const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB']
      let unit = 0
      while (size >= 1024 && unit < units.length - 1) {
        size /= 1024
        unit++
      }
      return size.toLocaleString('zh-CN', { maximumFractionDigits: unit ? 2 : 0 }) + ' ' + units[unit]
    },
    toggleExpanded() {
      this.expanded = !this.expanded
      this.scheduleDraw()
    },
    setHours(hours) {
      this.hours = hours
      this.offset = 24 - hours
      this.selected = hours - 1
      this.scheduleDraw()
    },
    pan(event) {
      this.offset = Number(event.target.value)
      this.scheduleDraw()
    },
    scheduleDraw() { this.$nextTick(this.draw) },
    selectPoint(event) {
      if (this.points.length < 2) return
      const width = event.currentTarget.clientWidth - this.chartLeft - 12
      if (width <= 0) return
      this.selected = Math.max(0, Math.min(this.points.length - 1,
        Math.round((event.offsetX - this.chartLeft) / width * (this.points.length - 1))))
      this.draw()
    },
    draw() {
      const canvas = this.$refs.chart
      if (!canvas || !canvas.clientWidth || !this.points.length) return
      const width = canvas.clientWidth
      const height = canvas.clientHeight
      const scale = window.devicePixelRatio || 1
      canvas.width = Math.round(width * scale)
      canvas.height = Math.round(height * scale)
      const context = canvas.getContext('2d')
      context.scale(scale, scale)
      const { key, color } = this.currentMetric
      const maximum = Math.max(0, ...this.points.map(point => point[key]))
      const unit = maximum ? Math.pow(10, Math.floor(Math.log10(maximum / 4))) : 1
      const step = Math.max(1, Math.ceil(maximum / 4 / unit) * unit)
      context.font = '11px system-ui, sans-serif'
      const labels = Array.from({ length: 5 }, (_, index) => this.displayMetric(key, step * index))
      const left = Math.max(46, Math.ceil(Math.max(...labels.map(label => context.measureText(label).width))) + 10)
      const right = width - 12, top = 14, bottom = height - 23
      this.chartLeft = left
      const x = index => left + index / (this.points.length - 1) * (right - left)
      const y = value => bottom - value / (step * 4) * (bottom - top)
      context.fillStyle = '#596980'
      for (let index = 0; index <= 4; index++) {
        const value = step * index
        const line = y(value)
        context.beginPath()
        context.moveTo(left, line)
        context.lineTo(right, line)
        context.strokeStyle = '#dce5f0'
        context.stroke()
        context.textAlign = 'right'
        context.fillText(labels[index], left - 6, line + 4)
      }
      const labelCount = width < 430 ? 4 : 6
      const lastIndex = this.points.length - 1
      for (let label = 0; label < labelCount; label++) {
        const index = Math.round(label * lastIndex / (labelCount - 1))
        context.textAlign = label === 0 ? 'left' : label === labelCount - 1 ? 'right' : 'center'
        context.fillText(this.points[index].start.slice(11, 16), x(index), height - 5)
      }
      context.beginPath()
      this.points.forEach((point, index) => {
        if (index === 0) context.moveTo(x(index), y(point[key]))
        else context.lineTo(x(index), y(point[key]))
      })
      context.strokeStyle = color
      context.lineWidth = 2
      context.stroke()
      context.lineTo(right, bottom)
      context.lineTo(left, bottom)
      context.closePath()
      const fill = context.createLinearGradient(0, top, 0, bottom)
      fill.addColorStop(0, color + '29')
      fill.addColorStop(1, color + '04')
      context.fillStyle = fill
      context.fill()
      if (this.activePoint) {
        context.beginPath()
        context.arc(x(this.selected), y(this.activePoint[key]), 4, 0, Math.PI * 2)
        context.fillStyle = color
        context.fill()
        context.strokeStyle = '#fff'
        context.stroke()
      }
    }
  }
}
</script>

<style>
.dnsr1-policy-dialog { border-radius: 12px; max-height: calc(95vh - 12px); display: flex; flex-direction: column; overflow: hidden; }
.dnsr1-policy-dialog.is-fullscreen { max-height: 100vh; }
.dnsr1-policy-dialog .el-dialog__header, .dnsr1-policy-dialog .el-dialog__footer { flex: 0 0 auto; }
.dnsr1-policy-dialog .el-dialog__body { padding: 8px 22px 16px; min-height: 0; overflow-y: auto; overscroll-behavior: contain; }
body:has(.dnsr1-policy-dialog) .table-view-switch.is-floating { visibility: hidden; }
.dnsr1-policy-dialog.is-fullscreen .dnsr1-policy-panel { max-width: 1160px; margin: auto; }
.dnsr1-policy-panel { color: #23344b; min-height: 78px; }
.dnsr1-policy-heading, .dnsr1-policy-section-head, .dnsr1-policy-footer {
  display: flex; justify-content: space-between; align-items: flex-start; gap: 12px;
}
.dnsr1-policy-heading { align-items: center; margin-bottom: 14px; }
.dnsr1-policy-heading strong { font-size: 16px; overflow-wrap: anywhere; }
.dnsr1-policy-muted { color: #5b6b80; font-size: 12px; line-height: 1.65; }
.dnsr1-policy-kpis { display: grid; grid-template-columns: repeat(3,minmax(0,1fr)); gap: 10px; }
.dnsr1-policy-kpis > div { background: #f6f7f8; border: 1px solid #e6e8eb; border-radius: 9px; padding: 12px; min-width: 0; }
.dnsr1-policy-kpis span { color: #465a76; font-size: 12px; display: block; }
.dnsr1-policy-kpis strong { display: block; font-size: clamp(16px,3vw,24px); margin-top: 5px; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
.dnsr1-policy-chart-section, .dnsr1-policy-settings { border: 1px solid #e6e8eb; border-radius: 9px; margin-top: 12px; padding: 12px; }
.dnsr1-policy-section-head h3 { font-size: 15px; line-height: 1.3; margin: 0 0 3px; }
.dnsr1-policy-controls, .dnsr1-policy-fields, .dnsr1-policy-point { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; }
.dnsr1-policy-controls { margin: 10px 0 6px; justify-content: space-between; }
.dnsr1-policy-canvas { width: 100%; height: 165px; display: block; cursor: crosshair; }
.dnsr1-policy-canvas.is-expanded { height: min(44vh, 470px); }
.dnsr1-policy-pan { display: flex; align-items: center; gap: 10px; color: #566a87; font-size: 12px; }
.dnsr1-policy-pan input { flex: 1; min-width: 0; accent-color: #45494f; }
.dnsr1-policy-point { min-height: 29px; gap: 4px 14px; padding: 4px 8px; border-radius: var(--r-md); background: #f6f7f8; font-size: 12px; color: #3a526f; }
.dnsr1-policy-fields { margin-top: 12px; }
.dnsr1-policy-fields label { display: flex; align-items: center; font-size: 13px; gap: 8px; }
.dnsr1-policy-fields .el-input-number { width: 130px; }
.dnsr1-policy-presets .el-button + .el-button { margin-left: 5px; }
.dnsr1-policy-progress { display: flex; align-items: center; gap: 10px; margin-top: 9px; font-size: 12px; color: #465a76; }
.dnsr1-policy-progress .el-progress { flex: 1; }
.dnsr1-policy-settings .el-alert, .dnsr1-policy-panel > .el-alert { margin-top: 9px; }
.dnsr1-policy-footer { align-items: center; justify-content: flex-end; flex-wrap: wrap; }
.dnsr1-policy-footer > span { margin-right: auto; }
.dnsr1-policy-footer .el-button.is-disabled { opacity: .55; }
@media (max-width: 520px) {
  .dnsr1-policy-dialog .el-dialog__header, .dnsr1-policy-dialog .el-dialog__body, .dnsr1-policy-dialog .el-dialog__footer { padding-left: 13px; padding-right: 13px; }
  .dnsr1-policy-kpis { gap: 6px; }
  .dnsr1-policy-kpis > div { padding: 9px 7px; }
  .dnsr1-policy-chart-section, .dnsr1-policy-settings { padding: 9px; }
  .dnsr1-policy-fields { gap: 9px 13px; }
  .dnsr1-policy-controls { gap: 6px; }
  .dnsr1-policy-controls .el-radio-button__inner { padding-left: 9px; padding-right: 9px; }
}
</style>
