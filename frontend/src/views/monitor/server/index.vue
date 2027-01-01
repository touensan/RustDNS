<template>
  <div :class="{ 'app-container': !embedded }">
    <section class="runtime-panel" aria-label="主机资源监控">
      <header>
        <div>
          <h2>主机资源监控</h2>
          <span v-if="updated && !failed">采样于 {{ updated }}</span>
        </div>
        <el-button size="small" icon="el-icon-refresh" :loading="loading" @click="refresh">刷新</el-button>
      </header>
      <el-alert v-if="failed" title="无法读取服务信息，请稍后刷新。" type="warning" :closable="false" />
      <template v-else>
        <div class="resource-list">
          <button v-for="m in metrics" :key="m.key" type="button" :aria-pressed="metric === m.key" @click="metric = m.key">
            <span>{{ m.label }}</span>
            <strong>{{ percent(value(latest, m.key)) }}</strong>
            <small>{{ m.key === 'cpu' ? '主机使用率' : capacity(latest[m.key]) }}</small>
          </button>
        </div>
        <div class="trend-head">
          <strong>{{ title }}趋势</strong>
          <div>
            <button v-for="h in [1,6,24]" :key="h" :aria-pressed="hours === h" type="button" @click="hours = h">{{ h }}小时</button>
          </div>
        </div>
        <div ref="chart" class="trend" :aria-label="title + '使用率变化'"></div>
        <p v-if="!points.length">暂无可用采样，暂时无法显示趋势。</p>
        <p v-else-if="points.length === 1">已取得首次采样，下一次采样后将显示曲线。</p>
        <p v-else>峰值 {{ percent(peak[1]) }} · {{ stamp(peak[0]) }} · {{ points.length }} 个采样点</p>
        <p>每分钟采样，保留 24 小时。{{ scope }}</p>
        <h2 class="env-title">服务与运行环境</h2>
        <dl>
          <div v-for="item in details" :key="item[0]">
            <dt>{{ item[0] }}</dt>
            <dd>{{ item[1] || '—' }}</dd>
          </div>
        </dl>
        <p>可用并行度是系统估算的服务进程可同时执行的任务数，受 CPU 配额等因素影响。</p>
      </template>
    </section>
  </div>
</template>

<script>
import * as echarts from 'echarts'
import { getServer } from '@/api/monitor/server'

export default {
  name: 'Server',
  props: { embedded: Boolean },
  data: () => ({ loading: false, failed: false, server: {}, hours: 1, metric: 'cpu', now: Date.now(),
    metrics: [
      { key: 'cpu', label: 'CPU', scope: '全机 CPU 在采样间隔内的平均使用率。' },
      { key: 'memory', label: '内存', scope: '已用内存按总量减去可用内存计算。' },
      { key: 'disk', label: '磁盘', scope: '统计 RustDNS 数据目录所在分区，容量为已用量 / 总量。' }
    ] }),
  computed: {
    history() { return this.server.history || [] },
    latest() { return this.history[this.history.length - 1] || {} },
    updated() { return this.latest.time ? this.stamp(this.latest.time * 1000) : '' },
    selected() { return this.metrics.find(m => m.key === this.metric) },
    scope() { return this.selected.scope },
    title() { return this.selected.label },
    series() {
      const pairs = []
      const start = this.now - this.hours * 3600000
      for (const sample of this.history) {
        const t = sample.time * 1000
        if (t < start) continue
        const last = pairs[pairs.length - 1]
        if (last && t - last[0] > 90000) pairs.push([last[0] + 60000, null])
        pairs.push([t, this.value(sample, this.metric)])
      }
      return pairs
    },
    points() { return this.series.filter(pair => pair[1] !== null) },
    peak() { return this.points.reduce((a,b) => a[1] > b[1] ? a : b) },
    details() {
      const { runtime = {}, sys = {}, cpu = {} } = this.server
      return [
        ['后端组件版本', runtime.version && [runtime.name, 'v' + runtime.version].filter(Boolean).join(' · ')],
        ['操作系统', sys.osName === 'linux' ? 'Linux' : sys.osName],
        ['处理器架构', sys.osArch],
        ['可用并行度', cpu.cpuNum]
      ]
    }
  },
  watch: {
    series() { this.$nextTick(this.draw) }
  },
  mounted() {
    this.observer = new ResizeObserver(() => this.chart && this.chart.resize())
    this.mode = new MutationObserver(() => this.draw())
    this.mode.observe(document.documentElement, { attributes: true, attributeFilter: ['data-console-mode'] })
    this.start()
  },
  activated() { this.start() },
  deactivated() { this.stop() },
  beforeDestroy() {
    this.stop()
    this.mode.disconnect()
    this.dispose()
  },
  methods: {
    start() {
      if (this.timer) return
      this.load()
      this.timer = setInterval(() => { if (!document.hidden) this.load() }, 60000)
    },
    stop() {
      clearInterval(this.timer)
      this.timer = null
    },
    dispose() {
      this.observer.disconnect()
      if (this.chart) this.chart.dispose()
      this.chart = null
    },
    stamp(ms) { return new Date(ms).toLocaleString('zh-CN', { hour12: false }) },
    value(sample, key) {
      const val = sample[key]
      if (key === 'cpu') return Number.isFinite(val) ? val : null
      return val && val[1] ? val[0] / val[1] * 100 : null
    },
    percent(n) { return n === null ? '—' : n.toFixed(1) + '%' },
    capacity(bytes) {
      return bytes ? bytes.map(v => (v / 1073741824).toFixed(1)).join(' / ') + ' GiB' : '未采集'
    },
    draw() {
      const el = this.$refs.chart
      if (!el || !this.timer) return
      if (!this.chart) {
        this.chart = echarts.init(el)
        this.observer.observe(el)
      }
      const css = getComputedStyle(el)
      const muted = css.getPropertyValue('--rd-muted').trim()
      const line = css.getPropertyValue('--rd-stroke').trim()
      this.chart.setOption({
        animation: false,
        grid: { top: 14, left: 44, right: 21, bottom: 26 },
        tooltip: { trigger: 'axis', confine: true, renderMode: 'richText',
          formatter: rows => rows.length ? this.stamp(rows[0].value[0]) + '\n' + this.title + '  ' + this.percent(rows[0].value[1]) : '' },
        xAxis: { type: 'time', min: this.now - this.hours * 3600000, max: this.now, splitNumber: 4,
          axisLabel: { color: muted, hideOverlap: true, formatter: '{HH}:{mm}' }, axisLine: { lineStyle: { color: line } } },
        yAxis: { type: 'value', min: 0, max: 100, interval: 25, axisLabel: { color: muted, formatter: '{value}%' },
          splitLine: { lineStyle: { color: line, type: 'dashed' } } },
        series: [{ type: 'line', data: this.series, showSymbol: this.points.length < 20, symbol: 'circle', symbolSize: 5,
          color: '#c79500', lineStyle: { width: 2 }, areaStyle: { color: '#c79500', opacity: 0.08 } }]
      })
    },
    refresh() {
      this.$emit('refresh')
      this.load()
    },
    async load() {
      if (this.loading) return
      this.loading = true
      try {
        this.server = (await getServer()).data || {}
        this.failed = !this.server.runtime
        this.now = Math.max(Date.now(), (this.latest.time || 0) * 1000)
      } catch {
        this.failed = true
      } finally {
        this.loading = false
        if (this.failed) this.dispose()
        else this.$nextTick(this.draw)
      }
    }
  }
}
</script>

<style scoped>
.runtime-panel { padding: 18px 20px; border: 1px solid var(--c-line); border-radius: 6px; background: var(--c-panel); color: var(--c-ink); }
.app-container > .runtime-panel { padding: 0; border: 0; }
header, .trend-head { display: flex; align-items: center; justify-content: space-between; }
header { margin-bottom: 16px; }
h2 { margin: 0; font-size: 15px; font-weight: 600; line-height: 1.5; }
header span, dt, p { color: var(--c-muted); font-size: 13px; }
p { margin: 8px 0 0; line-height: 1.65; }
button { border: 0; background: none; color: var(--c-muted); font: inherit; cursor: pointer; }
.resource-list { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); border: 1px solid var(--c-line); border-radius: 6px; }
.resource-list button { display: flex; flex-direction: column; padding: 14px 16px 11px; border-bottom: 3px solid transparent; text-align: left; font-size: 13px; }
.resource-list button + button { border-left: 1px solid var(--c-line); }
.resource-list button:hover { background: var(--c-raised); }
.resource-list button[aria-pressed=true] { border-bottom-color: var(--c-mark); color: var(--c-ink); }
.resource-list strong { margin: 4px 0 2px; color: var(--c-ink); font-size: 24px; font-weight: 600; font-variant-numeric: tabular-nums; }
.resource-list small { font-size: 13px; line-height: 1.45; }
.trend-head { margin-top: 20px; font-size: 14px; }
.trend-head strong { font-weight: 600; }
.trend-head button { padding: 6px 10px; border-bottom: 2px solid transparent; font-size: 13px; }
.trend-head button[aria-pressed=true] { border-bottom-color: var(--c-mark); color: var(--c-ink); font-weight: 600; }
.trend { height: 220px; margin-top: 10px; }
.env-title { margin: 22px 0 8px; padding-top: 18px; border-top: 1px solid var(--c-line); }
dl { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); margin: 0; }
dl div { padding: 6px 12px 6px 0; }
dd { margin: 2px 0 0; font-size: 15px; font-weight: 500; overflow-wrap: anywhere; }
@media (max-width: 767px) {
  .runtime-panel { padding: 14px; }
  .resource-list button { padding: 10px 8px 7px; }
  .resource-list strong { font-size: 18px; }
  .resource-list small { font-size: 12px; }
  .trend { height: 180px; }
  dl { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
</style>
