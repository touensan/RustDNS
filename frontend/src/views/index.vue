<template>
  <div>
    <dnsr1-user-center v-if="!isAdminDashboard" />
    <div v-else class="app-container admin-dashboard">
      <main class="dashboard-workspace" v-loading="loading">
        <header class="dashboard-navigation">
          <nav class="dashboard-tabs" role="tablist" aria-label="管理员仪表盘视图">
            <button
              v-for="view in dashboardViews"
              :key="view.key"
              type="button"
              role="tab"
              :aria-selected="activeView === view.key ? 'true' : 'false'"
              :class="{ active: activeView === view.key }"
              @click="switchDashboardView(view.key)"
            >
              <span>{{ view.label }}</span>
            </button>
          </nav>
          <div v-if="activeView !== 'operations'" class="hero-controls">
            <div>
              <el-select aria-label="统计时间" v-model="rangeDays" size="small" @change="applyRange">
                <el-option v-for="item in rangeOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
              <el-button size="small" icon="el-icon-refresh" :loading="loading" @click="refreshActiveView">刷新</el-button>
            </div>
          </div>
        </header>

        <template v-if="activeView === 'home'">
          <setup-guide v-if="showSetupGuide" />
          <section class="summary-grid" aria-label="平台数据概览">
            <article v-for="item in summaryCards" :key="item.key" class="summary-card">
              <span>{{ item.label }}</span>
              <strong :class="{ 'is-text': item.text }">{{ item.value }}</strong>
              <small>{{ item.hint }}</small>
            </article>
          </section>

          <section class="dashboard-panel quick-panel">
            <div class="panel-heading">
              <h2>快捷管理</h2>
            </div>
            <console-shortcuts :items="visibleQuickActions" @select="goAction" />
          </section>

          <el-row :gutter="16" class="dashboard-bottom">
            <el-col :xs="24" :lg="16">
              <section class="dashboard-panel records-panel">
                <div class="panel-heading panel-heading--row">
                  <h2>最近解析</h2>
                  <el-button type="text" @click="goPath('/record-admin/record-list?tab=active')">查看全部</el-button>
                </div>
                <div v-if="recentRecords.length" class="record-list">
                  <div class="record-list-head" aria-hidden="true">
                    <span>完整域名</span>
                    <span>类型</span>
                    <span>状态</span>
                    <span>记录值</span>
                  </div>
                  <router-link
                    v-for="item in recentRecords"
                    :key="item.id"
                    class="record-row"
                    to="/record-admin/record-list?tab=active"
                  >
                    <strong>{{ item.fqdn || '未填写域名' }}</strong>
                    <span>{{ item.recordType || '-' }}</span>
                    <span><el-tag size="mini" :type="optionType(recordStatusOptions, item.status)">{{ optionLabel(recordStatusOptions, item.status) }}</el-tag></span>
                    <em>{{ item.recordValue || '-' }}</em>
                  </router-link>
                </div>
                <div v-else class="dashboard-empty">暂无解析记录。用户创建解析后会显示在这里。</div>
              </section>
            </el-col>

            <el-col :xs="24" :lg="8">
              <section class="dashboard-panel status-panel status-panel--light">
                <div class="panel-heading status-heading">
                  <h2>今日概况</h2>
                </div>
                <button
                  v-for="item in statusRows"
                  :key="item.key"
                  type="button"
                  class="status-row"
                  @click="goPath(item.path)"
                >
                  <span>{{ item.label }}</span>
                  <strong :class="item.tone">{{ item.value }}</strong>
                </button>
              </section>
            </el-col>
          </el-row>
        </template>

        <template v-else-if="activeView === 'traffic'">
          <section class="summary-grid analytic-summary" aria-label="流量数据概览">
            <article v-for="item in trafficMetricCards" :key="item.key" class="summary-card metric-card">
              <span>{{ item.label }}</span><strong>{{ item.value }}</strong><small>{{ item.hint }}</small>
            </article>
          </section>
          <el-row :gutter="16" class="analytics-row">
            <el-col :xs="24" :lg="16">
              <section class="dashboard-panel analytic-panel">
                <div class="panel-heading panel-heading--row">
                  <h2>访问趋势</h2>
                  <span class="range-caption">{{ dateRangeLabel }}</span>
                </div>
                <div ref="trendChart" class="trend-chart" />
              </section>
            </el-col>
            <el-col :xs="24" :lg="8">
              <section class="dashboard-panel rank-panel">
                <div class="panel-heading panel-heading--row"><h2>热门页面</h2></div>
                <div v-if="topPages.length" class="rank-list">
                  <div v-for="(item, index) in topPages" :key="`${item.visitPath}-${index}`" class="rank-row">
                    <b>{{ index + 1 }}</b><span><strong>{{ item.pageTitle || item.visitPath }}</strong><small>{{ item.visitPath }}</small></span><em>{{ formatPoints(item.pageViews) }}</em>
                  </div>
                </div>
                <div v-else class="compact-empty">当前区间暂无页面访问</div>
              </section>
            </el-col>
          </el-row>
          <section class="traffic-insights">
            <article class="dashboard-panel insight-panel" v-for="group in trafficInsightGroups" :key="group.key">
              <div class="panel-heading"><h2>{{ group.title }}</h2></div>
              <div v-if="group.rows.length" class="insight-list">
                <div v-for="(item, index) in group.rows" :key="index"><span>{{ item.label }}</span><strong>{{ formatPoints(item.value) }}</strong></div>
              </div>
              <div v-else class="compact-empty">当前区间暂无数据</div>
            </article>
          </section>
        </template>

        <template v-else-if="activeView === 'finance'">
          <section class="summary-grid" aria-label="财务数据概览">
            <article v-for="item in financeSnapshotCards" :key="item.key" class="summary-card finance-card">
              <span>{{ item.label }}</span><strong class="is-text">{{ item.value }}</strong><small>{{ item.hint }}</small>
            </article>
          </section>
          <el-row :gutter="16" class="analytics-row">
            <el-col :xs="24" :lg="16">
              <section class="dashboard-panel analytic-panel">
                <div class="panel-heading panel-heading--row"><h2>支付趋势</h2><span class="range-caption">{{ dateRangeLabel }}</span></div>
                <div ref="trendChart" class="trend-chart" />
              </section>
            </el-col>
            <el-col :xs="24" :lg="8">
              <section class="dashboard-panel rank-panel">
                <div class="panel-heading panel-heading--row"><h2>支付渠道</h2></div>
                <div v-if="paymentChannels.length" class="rank-list">
                  <div v-for="(item, index) in paymentChannels" :key="`${item.paymentType}-${index}`" class="rank-row rank-row--finance">
                    <b>{{ index + 1 }}</b><span><strong>{{ paymentChannelLabel(item) }}</strong><small>{{ formatPoints(item.orders) }} 笔订单</small></span><em>{{ formatCurrency(item.amount) }}</em>
                  </div>
                </div>
                <div v-else class="compact-empty">当前区间暂无支付</div>
              </section>
            </el-col>
          </el-row>
          <section class="dashboard-panel package-panel">
            <div class="panel-heading panel-heading--row"><h2>热门套餐</h2><el-button type="text" @click="goPath('/finance/orders')">查看订单</el-button></div>
            <div v-if="topPackages.length" class="package-grid">
              <article v-for="(item, index) in topPackages" :key="`${item.packageName}-${index}`"><span>{{ item.packageName }}</span><strong>{{ formatCurrency(item.amount) }}</strong><small>{{ formatPoints(item.orders) }} 笔 · {{ formatPoints(item.users) }} 位用户</small></article>
            </div>
            <div v-else class="compact-empty compact-empty--wide">当前区间暂无套餐成交</div>
          </section>
        </template>

        <template v-else>
          <runtime-overview v-if="canReadServer" embedded @refresh="loadDashboard" />
          <section class="dashboard-panel ops-detail-panel">
            <div class="panel-heading panel-heading--row">
              <h2>解析记录状态</h2>
              <el-button v-if="!canReadServer" size="small" icon="el-icon-refresh" @click="loadDashboard">刷新</el-button>
            </div>
            <div class="ops-state-grid">
              <article v-for="item in opsStateRows" :key="item.key">
                <span>{{ item.label }}</span><strong>{{ item.value }}</strong>
              </article>
            </div>
          </section>
          <section v-if="visibleOpsActions.length" class="dashboard-panel quick-panel ops-quick-panel">
            <div class="panel-heading"><h2>运维工具</h2></div>
            <console-shortcuts :items="visibleOpsActions" @select="goAction" />
          </section>
        </template>
      </main>
    </div>
  </div>
</template>

<script>
import ConsoleShortcuts from '@/components/ConsoleShortcuts'
import SetupGuide from '@/components/SetupGuide'
import { isRoutePathBlocked } from '@/utils/featureFlags'
import * as echarts from 'echarts'
import { mapGetters } from 'vuex'
import Dnsr1UserCenter from './dnsr1/center/index'
import { getAdminDashboardOverview } from '@/api/dnsr1/dashboard'
import RuntimeOverview from './monitor/server/index'
import { formatAmount, formatPoints } from '@/utils/dnsr1Format'
import { optionLabel, optionType, recordStatusOptions } from './dnsr1/components/options'

function localDateValue(date) {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
}

function themeColor(variable, fallback) {
  if (typeof window === 'undefined') return fallback
  return window.getComputedStyle(document.body).getPropertyValue(variable).trim() || fallback
}

function colorAlpha(color, alpha) {
  const value = String(color || '').replace('#', '')
  if (!/^[0-9a-f]{6}$/i.test(value)) return color
  const channels = [0, 2, 4].map(index => parseInt(value.slice(index, index + 2), 16))
  return `rgba(${channels.join(',')},${alpha})`
}

export default {
  name: 'Index',
  components: { RuntimeOverview, ConsoleShortcuts, SetupGuide, Dnsr1UserCenter },
  data() {
    const today = localDateValue(new Date())
    return {
      loading: false,
      dashboardRequestId: 0,
      chart: null,
      activeView: 'home',
      dashboardViews: [
        { key: 'home', label: '管理首页' },
        { key: 'traffic', label: '流量统计' },
        { key: 'finance', label: '财务统计' },
        { key: 'operations', label: '运维监控' }
      ],
      rangeDays: 1,
      rangeStart: today,
      rangeEnd: today,
      rangeOptions: [
        { label: '今天', value: 1 },
        { label: '近七天', value: 7 },
        { label: '近三十天', value: 30 }
      ],
      sensitiveMasked: false,
      rangeMetrics: {},
      total: {},
      risk: {},
      traffic: {},
      trafficTrend: { labels: [], pageViews: [], visitors: [], sessions: [] },
      businessTrend: { labels: [], registrations: [], rechargeAmount: [], dnsRecords: [] },
      trafficSites: [],
      siteDomains: [],
      locations: [],
      sources: [],
      devices: [],
      pages: [],
      finance: {
        range: {},
        snapshots: {},
        trend: { labels: [], amount: [], orders: [], users: [] },
        channels: [],
        packages: []
      },
      recent: { visits: [], records: [], orders: [], risks: [] },
      recordStatusOptions,
      quickActions: [
        { title: '用户列表', desc: '查看用户与账户信息', icon: 'el-icon-user', path: '/users/list', permission: 'dnsr1:user:profile:list' },
        { title: '域名列表', desc: '管理主域名与套餐', icon: 'el-icon-menu', path: '/dns-config/domain-list', permission: 'dnsr1:domain:list' },
        { title: '解析管理', desc: '查询和处理解析记录', icon: 'el-icon-connection', path: '/record-admin/record-list?tab=active', permission: 'dnsr1:domain:record:list' },
        { title: '充值订单', desc: '查看订单与补单状态', icon: 'el-icon-s-order', path: '/finance/orders', permission: 'dnsr1:payment:order:list' },
        { title: '检测任务', desc: '处理风险检测结果', icon: 'el-icon-search', path: '/ai-detection/risk-tasks', permission: 'dnsr1:risk:task:list' },
        { title: '站点配置', desc: '调整站点与服务设置', icon: 'el-icon-setting', path: '/site/settings', permission: 'dnsr1:system:config:list' }
      ].filter(item => !isRoutePathBlocked(item.path)),
      opsActions: [
        { title: '服务监控', desc: '查看主机负载与资源趋势', icon: 'el-icon-monitor', path: '/monitor/server', permission: 'monitor:server:list' },
        { title: '缓存监控', desc: '查看 Redis 使用情况', icon: 'el-icon-odometer', path: '/monitor/cache', permission: 'monitor:cache:list' },
        { title: '操作日志', desc: '追踪后台管理操作', icon: 'el-icon-document', path: '/logs/operlog', permission: 'monitor:operlog:list' },
        { title: '风险任务', desc: '处理检测与风控结果', icon: 'el-icon-warning-outline', path: '/ai-detection/risk-tasks', permission: 'dnsr1:risk:task:list' }
      ].filter(item => !isRoutePathBlocked(item.path))
    }
  },
  computed: {
    ...mapGetters(['roles', 'permissions']),
    isAdminDashboard() {
      const roles = this.roles || []
      const permissions = this.permissions || []
      return roles.includes('admin') || roles.includes('demo_admin') || permissions.includes('*:*:*') || permissions.includes('dnsr1:dashboard:admin:view')
    },
    // Only the owner of a fresh site needs this; it disappears with the first record.
    showSetupGuide() {
      return this.isRootAdmin && this.total.dnsRecords != null && Number(this.total.dnsRecords) === 0
    },
    isRootAdmin() {
      return (this.roles || []).includes('admin') || (this.permissions || []).includes('*:*:*')
    },
    visibleQuickActions() {
      if (this.isRootAdmin) return this.quickActions
      return this.quickActions.filter(item => (this.permissions || []).includes(item.permission))
    },
    visibleOpsActions() {
      return this.opsActions.filter(item => ['/monitor/server', '/logs/operlog'].includes(item.path) &&
        (this.isRootAdmin || (this.permissions || []).includes(item.permission)))
    },
    summaryCards() {
      const snapshot = this.finance.snapshots || {}
      return [
        { key: 'users', label: '用户总数', value: formatPoints(this.total.registeredUsers), hint: '平台累计注册账户' },
        { key: 'records', label: '解析数量', value: formatPoints(this.total.dnsRecords), hint: `启用 ${formatPoints(this.total.activeDnsRecords)} 条` },
        { key: 'orders', label: '今日订单', value: formatPoints(this.rangeMetrics.paidOrders), hint: '支付成功订单' },
        { key: 'income', label: '今日收入', value: this.formatCurrency(snapshot.todayAmount != null ? snapshot.todayAmount : this.rangeMetrics.rechargeAmount), hint: '今日支付成功金额', text: true }
      ]
    },
    recentRecords() {
      return (this.recent.records || []).slice(0, 5)
    },
    trafficMetricCards() {
      return [
        { key: 'visitors', label: '访客', value: formatPoints(this.traffic.visitors), hint: '同一浏览器去重' },
        { key: 'pageViews', label: '页面浏览', value: formatPoints(this.traffic.pageViews), hint: '页面真实打开量' },
        { key: 'sessions', label: '访问会话', value: formatPoints(this.traffic.sessions), hint: '连续访问过程' },
        { key: 'activeVisitors', label: '活跃访客', value: formatPoints(this.traffic.activeVisitors), hint: '产生有效停留的访客' }
      ]
    },
    financeSnapshotCards() {
      const snapshot = this.finance.snapshots || {}
      return [
        { key: 'today', label: '今天收入', value: this.formatCurrency(snapshot.todayAmount), hint: `${formatPoints(snapshot.todayOrders)} 笔成交` },
        { key: 'yesterday', label: '昨天收入', value: this.formatCurrency(snapshot.yesterdayAmount), hint: `${formatPoints(snapshot.yesterdayOrders)} 笔成交` },
        { key: 'week', label: '近七天收入', value: this.formatCurrency(snapshot.weekAmount), hint: `${formatPoints(snapshot.weekOrders)} 笔成交` },
        { key: 'total', label: '累计收入', value: this.formatCurrency(snapshot.totalAmount), hint: `${formatPoints(snapshot.totalOrders)} 笔成交` }
      ]
    },
    canReadServer() {
      return this.visibleOpsActions.some(item => item.path === '/monitor/server')
    },
    topPages() {
      return (this.pages || []).slice(0, 6)
    },
    trafficInsightGroups() {
      const locationLabel = item => [item.country, item.province, item.city].filter(Boolean).join(' · ') || '待解析'
      return [
        { key: 'sources', title: '访问来源', rows: (this.sources || []).slice(0, 5).map(item => ({ label: item.source || '直接访问', value: item.visitors })) },
        { key: 'devices', title: '设备环境', rows: (this.devices || []).slice(0, 5).map(item => ({ label: [item.device, item.browser].filter(Boolean).join(' · ') || '未知设备', value: item.visitors })) },
        { key: 'locations', title: '访客地区', rows: (this.locations || []).slice(0, 5).map(item => ({ label: locationLabel(item), value: item.visitors })) }
      ]
    },
    paymentChannels() {
      return (this.finance.channels || []).slice(0, 6)
    },
    topPackages() {
      return (this.finance.packages || []).slice(0, 8)
    },
    recentRisks() {
      return (this.recent.risks || []).slice(0, 5)
    },
    opsStateRows() {
      const count = key => this.total[key] == null ? '—' : formatPoints(this.total[key]) + ' 条'
      return [
        { key: 'total', label: '全部记录', value: count('dnsRecords') },
        { key: 'active', label: '已启用', value: count('activeDnsRecords') },
        { key: 'paused', label: '已暂停', value: count('pausedDnsRecords') }
      ]
    },
    dateRangeLabel() {
      const option = this.rangeOptions.find(item => item.value === this.rangeDays)
      return option ? option.label : `${this.rangeStart} 至 ${this.rangeEnd}`
    },
    statusRows() {
      return [
        { key: 'newUsers', label: '新增用户', value: formatPoints(this.rangeMetrics.registeredUsers), path: '/users/list', tone: '' },
        { key: 'paidOrders', label: '成交订单', value: formatPoints(this.rangeMetrics.paidOrders), path: '/finance/orders', tone: '' },
        { key: 'pausedRecords', label: '暂停解析', value: formatPoints(this.total.pausedDnsRecords), path: '/record-admin/record-list?tab=active', tone: Number(this.total.pausedDnsRecords || 0) > 0 ? 'is-warning' : '' },
        { key: 'pendingRisk', label: '风险待处理', value: formatPoints(this.risk.pendingTasks), path: '/ai-detection/risk-tasks', tone: Number(this.risk.pendingTasks || 0) > 0 ? 'is-danger' : '' }
      ].filter(item => !['risk', 'highRisk', 'pendingRisk'].includes(item.key))
    }
  },
  created() {
    if (!this.isAdminDashboard && this.$route.path === '/index') {
      this.$router.replace('/account/console')
    }
  },
  mounted() {
    if (this.isAdminDashboard) {
      this.loadDashboard()
      window.addEventListener('resize', this.resizeChart)
      this.modeObserver = new MutationObserver(() => this.renderActiveChart())
      this.modeObserver.observe(document.documentElement, { attributes: true, attributeFilter: ['data-console-mode'] })
    }
  },
  beforeDestroy() {
    window.removeEventListener('resize', this.resizeChart)
    if (this.modeObserver) this.modeObserver.disconnect()
    if (this.chart) this.chart.dispose()
  },
  methods: {
    optionLabel,
    optionType,
    formatPoints,
    formatCurrency(value) {
      if (typeof value === 'string' && /^\*+$/.test(value)) return '********'
      return '¥' + formatAmount(value)
    },
    formatPercent(value) {
      if (value == null || value === '') return '--'
      const number = Number(value)
      return Number.isFinite(number) ? `${number.toFixed(1)}%` : '--'
    },
    switchDashboardView(key) {
      if (key === this.activeView) return
      if (this.chart) {
        this.chart.dispose()
        this.chart = null
      }
      this.activeView = key
      this.$nextTick(this.renderActiveChart)
    },
    applyRange(days) {
      const end = new Date()
      end.setHours(0, 0, 0, 0)
      const start = new Date(end)
      start.setDate(start.getDate() - Number(days || 1) + 1)
      this.rangeStart = localDateValue(start)
      this.rangeEnd = localDateValue(end)
      this.loadDashboard()
    },
    refreshActiveView() {
      this.loadDashboard()
    },
    loadDashboard() {
      const requestId = ++this.dashboardRequestId
      this.loading = true
      getAdminDashboardOverview({ days: this.rangeDays, startDate: this.rangeStart, endDate: this.rangeEnd }).then(response => {
        if (requestId !== this.dashboardRequestId) return
        const data = response.data || {}
        this.sensitiveMasked = data.sensitiveMasked === true
        this.rangeDays = Number(data.rangeDays || this.rangeDays)
        this.rangeStart = data.rangeStart || this.rangeStart
        this.rangeEnd = data.rangeEnd || this.rangeEnd
        this.rangeMetrics = data.range || data.today || {}
        this.total = data.total || {}
        this.risk = data.risk || {}
        this.traffic = data.traffic || {}
        this.trafficTrend = data.trafficTrend || this.trafficTrend
        this.businessTrend = data.businessTrend || this.businessTrend
        this.trafficSites = data.trafficSites || []
        this.siteDomains = data.siteDomains || []
        this.locations = data.locations || []
        this.sources = data.sources || []
        this.devices = data.devices || []
        this.pages = data.pages || []
        this.finance = Object.assign({ range: {}, snapshots: {}, trend: { labels: [], amount: [], orders: [], users: [] }, channels: [], packages: [] }, data.finance || {})
        this.recent = Object.assign({ visits: [], records: [], orders: [], risks: [] }, data.recent || {})
        this.$nextTick(this.renderActiveChart)
      }).finally(() => {
        if (requestId === this.dashboardRequestId) this.loading = false
      })
    },
    renderActiveChart() {
      if (!['traffic', 'finance'].includes(this.activeView)) return
      const chartElement = Array.isArray(this.$refs.trendChart) ? this.$refs.trendChart[0] : this.$refs.trendChart
      if (!chartElement) return
      if (this.chart) this.chart.dispose()
      this.chart = echarts.init(chartElement)
      const isTraffic = this.activeView === 'traffic'
      const source = isTraffic ? this.trafficTrend : (this.finance.trend || {})
      const primary = themeColor('--c-muted', '#59626e')
      const accent = themeColor('--c-chart', '#c79500')
      const navigation = '#1f242b'
      const muted = themeColor('--c-muted', '#59626e')
      const border = themeColor('--c-line', '#dcdfe4')
      const background = themeColor('--c-line', '#dcdfe4')
      const series = isTraffic
        ? [
            { name: '页面浏览', type: 'line', symbol: 'none', data: source.pageViews || [], lineStyle: { width: 2, color: primary }, areaStyle: { color: colorAlpha(primary, .1) } },
            { name: '访客', type: 'line', symbol: 'none', data: source.visitors || [], lineStyle: { width: 2, color: accent } }
          ]
        : [
            { name: '支付金额', type: 'line', symbol: 'none', data: source.amount || [], lineStyle: { width: 2, color: accent }, areaStyle: { color: colorAlpha(accent, .1) }, yAxisIndex: 0 },
            { name: '成交订单', type: 'bar', barMaxWidth: 18, data: source.orders || [], itemStyle: { color: primary, borderRadius: 0 }, yAxisIndex: 1 }
          ]
      this.chart.setOption({
        color: [primary, accent],
        tooltip: { trigger: 'axis', backgroundColor: navigation, borderWidth: 0, textStyle: { color: '#fff' } },
        legend: { top: 2, right: 6, itemWidth: 12, itemHeight: 8, textStyle: { color: muted } },
        grid: { top: 46, left: 18, right: isTraffic ? 18 : 28, bottom: 12, containLabel: true },
        xAxis: { type: 'category', boundaryGap: !isTraffic, data: source.labels || [], axisLine: { lineStyle: { color: border } }, axisTick: { show: false }, axisLabel: { color: muted, fontSize: 12 } },
        yAxis: isTraffic
          ? { type: 'value', minInterval: 1, splitLine: { lineStyle: { color: background } }, axisLabel: { color: muted, fontSize: 12 } }
          : [
              { type: 'value', splitLine: { lineStyle: { color: background } }, axisLabel: { color: muted, fontSize: 12 } },
              { type: 'value', minInterval: 1, splitLine: { show: false }, axisLabel: { color: muted, fontSize: 12 } }
            ],
        series
      })
    },
    resizeChart() {
      if (this.chart) this.chart.resize()
    },
    paymentChannelLabel(item) {
      const value = String(item.paymentType || item.gatewayCode || '').toLowerCase()
      if (value.includes('alipay')) return '支付宝'
      if (value.includes('wechat') || value.includes('wxpay')) return '微信支付'
      if (value.includes('qq')) return 'QQ 钱包'
      return item.paymentType || item.gatewayCode || '其他渠道'
    },
    riskLevelLabel(level) {
      const labels = { CRITICAL: '严重风险', HIGH: '高风险', MEDIUM: '中风险', LOW: '低风险', SAFE: '安全' }
      return labels[String(level || '').toUpperCase()] || '待判断'
    },
    riskTagType(level) {
      const types = { CRITICAL: 'danger', HIGH: 'danger', MEDIUM: 'warning', LOW: 'info', SAFE: 'success' }
      return types[String(level || '').toUpperCase()] || 'info'
    },
    goAction(item) {
      this.goPath(item.path)
    },
    goPath(path) {
      if (!path || this.$route.path === path) return
      this.$router.push(path).catch(() => {})
    }
  }
}
</script>

<style scoped>
.dashboard-navigation { display: flex; align-items: flex-end; justify-content: space-between; margin-bottom: 16px; border-bottom: 1px solid var(--c-line); }
.dashboard-tabs { display: flex; min-width: 0; overflow-x: auto; }
.dashboard-tabs button {
  height: 42px; margin-right: 28px; padding: 0 2px; border: 0; border-bottom: 3px solid transparent;
  background: transparent; color: var(--c-muted); font: inherit; font-size: 14px; white-space: nowrap; cursor: pointer;
}
.dashboard-tabs button:hover { color: var(--c-ink); }
.dashboard-tabs button.active { border-bottom-color: var(--c-mark); color: var(--c-ink); font-weight: 600; }
.hero-controls { flex: none; padding-bottom: 8px; }
.hero-controls > div { display: flex; }
.hero-controls .el-select { width: 120px; margin-right: 8px; }

.summary-card, .dashboard-panel { border: 1px solid var(--c-line); border-radius: 6px; background: var(--c-panel); }
h2 { margin: 0; font-size: 15px; font-weight: 600; line-height: 1.5; }

/* One strip with dividers instead of four floating cards. */
.summary-grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); margin-bottom: 16px; border: 1px solid var(--c-line); border-radius: 6px; background: var(--c-panel); }
.summary-card { display: flex; flex-direction: column; min-width: 0; padding: 16px 20px; border: 0; border-radius: 0; background: transparent; }
.summary-card + .summary-card { border-left: 1px solid var(--c-line); }
.summary-card span { color: var(--c-muted); font-size: 13px; }
.summary-card strong { margin: 4px 0 2px; overflow: hidden; font-size: 24px; font-weight: 600; line-height: 1.35; text-overflow: ellipsis; white-space: nowrap; font-variant-numeric: tabular-nums; }
.summary-card small { overflow: hidden; color: var(--c-muted); font-size: 13px; text-overflow: ellipsis; white-space: nowrap; }

.quick-panel { margin-bottom: 16px; padding: 14px 20px; }
.quick-panel .shortcut-strip { margin: 0 -8px; }
.panel-heading { margin-bottom: 8px; }
.panel-heading--row { display: flex; align-items: center; justify-content: space-between; min-height: 48px; margin-bottom: 0; padding: 8px 20px; border-bottom: 1px solid var(--c-line); }
.range-caption { color: var(--c-muted); font-size: 13px; }
.dashboard-bottom > .el-col, .analytics-row > .el-col { margin-bottom: 16px; }

.record-list-head, .record-row { display: grid; grid-template-columns: minmax(180px, 1.35fr) 72px 84px minmax(150px, 1fr); grid-column-gap: 12px; align-items: center; width: 100%; padding: 0 20px; text-align: left; }
.record-list-head { min-height: 38px; background: var(--c-raised); color: var(--c-muted); font-size: 13px; }
.record-row { min-height: 46px; border: 0; border-top: 1px solid var(--c-line); background: transparent; color: var(--c-ink); font: inherit; font-size: 14px; cursor: pointer; }
.record-row:hover, .status-row:hover { background: var(--c-raised); }
.record-row strong, .record-row em { overflow: hidden; font-style: normal; text-overflow: ellipsis; white-space: nowrap; }
.record-row strong { font-weight: 500; }

.status-panel .panel-heading { margin: 0; padding: 13px 20px; border-bottom: 1px solid var(--c-line); }
.status-row { display: flex; align-items: center; justify-content: space-between; width: 100%; min-height: 48px; padding: 0 20px; border: 0; border-bottom: 1px solid var(--c-line); background: transparent; color: var(--c-ink); font: inherit; font-size: 14px; cursor: pointer; }
.status-row:last-child { border-bottom: 0; }
.status-row strong { font-size: 16px; font-weight: 600; font-variant-numeric: tabular-nums; }
.status-row strong.is-warning { color: var(--c-warn); }
.status-row strong.is-danger { color: var(--c-bad); }

.trend-chart { width: 100%; height: 280px; padding: 8px 12px; }
.rank-list, .insight-list { padding: 0 20px 6px; }
.rank-row { display: grid; grid-template-columns: 22px minmax(0, 1fr) auto; grid-column-gap: 8px; align-items: center; min-height: 52px; border-bottom: 1px solid var(--c-line); }
.rank-row:last-child, .insight-list > div:last-child { border-bottom: 0; }
.rank-row > b { color: var(--c-muted); font-weight: 400; }
.rank-row > span { display: flex; flex-direction: column; min-width: 0; }
.rank-row strong, .rank-row small, .insight-list span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.rank-row strong { font-weight: 500; }
.rank-row small { color: var(--c-muted); font-size: 12px; }
.rank-row em, .insight-list strong { font-style: normal; font-weight: 500; font-variant-numeric: tabular-nums; }
.traffic-insights { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); grid-gap: 16px; }
.insight-panel .panel-heading { margin: 0; padding: 13px 20px; border-bottom: 1px solid var(--c-line); }
.insight-list > div { display: flex; align-items: center; justify-content: space-between; min-height: 42px; border-bottom: 1px solid var(--c-line); }

.package-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); grid-gap: 0 20px; padding: 6px 20px 12px; }
.package-grid article { display: flex; flex-direction: column; padding: 10px 0; }
.package-grid span, .package-grid small { color: var(--c-muted); font-size: 13px; }
.package-grid strong { margin: 2px 0; font-size: 18px; font-weight: 600; }
.ops-detail-panel { margin: 16px 0; }
.ops-state-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); }
.ops-state-grid article { display: flex; align-items: center; justify-content: space-between; padding: 14px 20px; }
.ops-state-grid article + article { border-left: 1px solid var(--c-line); }
.ops-state-grid span { color: var(--c-muted); }
.ops-state-grid strong { font-weight: 600; }
.dashboard-empty, .compact-empty { padding: 40px 20px; color: var(--c-muted); font-size: 14px; text-align: center; }

@media (max-width: 1180px) {
  .traffic-insights { grid-template-columns: 1fr; }
}
@media (max-width: 767px) {
  .dashboard-navigation { display: block; border-bottom: 0; }
  .dashboard-tabs { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); border-bottom: 1px solid var(--c-line); }
  .dashboard-tabs button { margin: 0; padding: 0; }
  .hero-controls { padding: 12px 0 0; }
  .hero-controls .el-select { flex: 1; width: auto; }
  .summary-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .summary-card { padding: 12px 14px; }
  .summary-card strong { font-size: 20px; }
  .summary-card:nth-child(odd) { border-left: 0; }
  .summary-card:nth-child(n + 3) { border-top: 1px solid var(--c-line); }
  .quick-panel { padding: 12px 14px; }
  .panel-heading--row, .status-row, .status-panel .panel-heading, .insight-panel .panel-heading { padding-left: 14px; padding-right: 14px; }
  .rank-list, .insight-list { padding-left: 14px; padding-right: 14px; }
  .record-list-head { display: none; }
  .record-row { grid-template-columns: minmax(0, 1fr) auto; padding: 0 14px; }
  .record-row > span:first-of-type, .record-row em { display: none; }
  .ops-state-grid { grid-template-columns: 1fr; }
  .ops-state-grid article { padding: 12px 14px; }
  .ops-state-grid article + article { border-left: 0; border-top: 1px solid var(--c-line); }
  .trend-chart { height: 240px; padding: 6px 4px; }
}
</style>
