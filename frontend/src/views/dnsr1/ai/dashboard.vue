<template>
  <div class="app-container ai-dashboard-page">
    <div class="ai-page-head">
      <div>
        <div class="ai-page-kicker">AI检测</div>
        <h2>检测大屏</h2>
      </div>
      <div class="head-actions">
        <el-button icon="el-icon-refresh" :loading="loading" @click="loadData">刷新</el-button>
        <el-button type="primary" icon="el-icon-magic-stick" :loading="summaryRefreshing" @click="refreshDomainSummary">刷新总描述词</el-button>
      </div>
    </div>

    <el-row :gutter="14" class="ai-metrics">
      <el-col v-for="item in metrics" :key="item.key" :xs="24" :sm="12" :lg="6">
        <div class="ai-metric" :class="'tone-' + item.tone">
          <span>{{ item.label }}</span>
          <strong>{{ item.value }}</strong>
          <em>{{ item.hint }}</em>
        </div>
      </el-col>
    </el-row>

    <el-row :gutter="14">
      <el-col :xs="24" :lg="15">
        <div class="ai-section">
          <div class="ai-section-head">
            <span>检测日志预览</span>
            <small>{{ accessLogs.message }}</small>
          </div>
          <el-table v-loading="loading" :data="accessLogs.rows || []" size="small">
            <el-table-column label="域名" min-width="150" show-overflow-tooltip>
              <template slot-scope="scope">
                <button v-if="rowHost(scope.row)" type="button" class="domain-link" @click.stop="openMonitor(scope.row, 'preview')">{{ rowHost(scope.row) }}</button>
                <span v-else>-</span>
              </template>
            </el-table-column>
            <el-table-column label="访问URL" min-width="280" show-overflow-tooltip>
              <template slot-scope="scope">
                <button
                  v-if="displayLogUrl(scope.row)"
                  type="button"
                  class="url-link"
                  @click.stop="openUrl(displayLogUrl(scope.row))"
                >{{ displayLogUrl(scope.row) }}</button>
                <span v-else>-</span>
              </template>
            </el-table-column>
            <el-table-column label="URL形态" min-width="220" show-overflow-tooltip>
              <template slot-scope="scope">{{ displayShape(scope.row) }}</template>
            </el-table-column>
            <el-table-column label="状态" prop="status" width="80" align="center" />
            <el-table-column label="IP" prop="ip" width="130" show-overflow-tooltip />
            <el-table-column label="时间" prop="time" width="160" show-overflow-tooltip />
          </el-table>
        </div>
      </el-col>
      <el-col :xs="24" :lg="9">
        <div class="ai-section">
          <div class="ai-section-head"><span>URL抽样形态</span><small>{{ accessLogs.sampledCount || 0 }} 条样本</small></div>
          <div v-if="!(accessLogs.shapeStats || []).length" class="ai-empty">暂无访问日志样本</div>
          <div v-for="item in accessLogs.shapeStats || []" :key="item.shape" class="shape-row">
            <button
              v-if="displayShapeUrl(item)"
              type="button"
              class="shape-link"
              @click.stop="openUrl(displayShapeUrl(item))"
            >{{ displayShape(item) }}</button>
            <span v-else>{{ displayShape(item) }}</span>
            <strong>{{ item.count }}</strong>
          </div>
        </div>
      </el-col>
    </el-row>

    <div class="ai-section">
      <div class="ai-section-head">
        <span>域名总描述词</span>
        <small>风险域名 {{ num(summaryStats.riskDomains) }} 个，最新 {{ summaryStats.latestSummaryTime || '-' }}</small>
      </div>
      <el-table v-loading="loading" :data="domainSummaries" size="small">
        <el-table-column label="汇总ID" prop="id" width="90" align="center" />
        <el-table-column label="域名" min-width="170" show-overflow-tooltip>
          <template slot-scope="scope">
            <button v-if="rowHost(scope.row)" type="button" class="domain-link" @click.stop="openMonitor(scope.row, 'preview')">{{ rowHost(scope.row) }}</button>
            <span v-else>-</span>
          </template>
        </el-table-column>
        <el-table-column label="风险" width="100" align="center">
          <template slot-scope="scope">
            <el-tag size="mini" :type="summaryRiskType(scope.row.riskLevel)">{{ summaryRiskText(scope.row.riskLevel) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="分值" prop="riskScore" width="80" align="center" />
        <el-table-column label="任务/快照" width="110" align="center">
          <template slot-scope="scope">{{ scope.row.taskCount || 0 }}/{{ scope.row.snapshotCount || 0 }}</template>
        </el-table-column>
        <el-table-column label="总描述词" min-width="360">
          <template slot-scope="scope">
            <div class="summary-cell">
              <button type="button" class="desc-btn" @click="openSummary(scope.row)">
                {{ scope.row.contentDescription || '-' }}
              </button>
              <el-button size="mini" type="text" icon="el-icon-tickets" @click.stop="openCommander(scope.row)">指挥记录</el-button>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="最近汇总" prop="lastSummaryTime" width="160" align="center" />
      </el-table>
    </div>

    <div class="ai-section">
      <div class="ai-section-head">
        <span>队列与最近检测</span>
        <small>描述词存在才算完成检测</small>
      </div>
      <el-table v-loading="loading" :data="recentTasks" size="small">
        <el-table-column label="检测ID" prop="id" width="90" align="center" />
        <el-table-column label="解析域名" min-width="170" show-overflow-tooltip>
          <template slot-scope="scope">
            <el-dropdown v-if="rowHost(scope.row)" trigger="click" @command="handleDomainCommand($event, scope.row)">
              <button type="button" class="domain-link">
                {{ rowHost(scope.row) }}<i class="el-icon-arrow-down el-icon--right" />
              </button>
              <el-dropdown-menu slot="dropdown">
                <el-dropdown-item command="monitorPreview" icon="el-icon-data-line">解析监控</el-dropdown-item>
                <el-dropdown-item command="monitorDomains" icon="el-icon-s-grid">域名列表</el-dropdown-item>
                <el-dropdown-item command="monitorLogs" icon="el-icon-document">访问日志</el-dropdown-item>
                <el-dropdown-item command="aiDomains" icon="el-icon-menu">任务域名</el-dropdown-item>
                <el-dropdown-item command="snapshots" icon="el-icon-folder-opened">快照管理</el-dropdown-item>
              </el-dropdown-menu>
            </el-dropdown>
            <span v-else>-</span>
          </template>
        </el-table-column>
        <el-table-column label="用户" prop="userName" width="120" show-overflow-tooltip />
        <el-table-column label="URL" min-width="240" show-overflow-tooltip>
          <template slot-scope="scope">
            <button
              v-if="displayLogUrl(scope.row)"
              type="button"
              class="url-link"
              @click.stop="openUrl(displayLogUrl(scope.row))"
            >{{ displayLogUrl(scope.row) }}</button>
            <span v-else>-</span>
          </template>
        </el-table-column>
        <el-table-column label="风控" width="90" align="center">
          <template slot-scope="scope"><el-tag size="mini" :type="riskLabelType(scope.row.riskLabel)">{{ scope.row.riskLabel || '-' }}</el-tag></template>
        </el-table-column>
        <el-table-column label="模型状态" width="100" align="center">
          <template slot-scope="scope">{{ dnsr1StatusText(scope.row.modelStatus, 'model') }}</template>
        </el-table-column>
        <el-table-column label="描述词" min-width="240" show-overflow-tooltip>
          <template slot-scope="scope">{{ scope.row.modelDescription || scope.row.modelSummary || '-' }}</template>
        </el-table-column>
        <el-table-column label="创建时间" prop="createTime" width="160" align="center" />
      </el-table>
    </div>

    <el-dialog :title="summaryTitle" :visible.sync="summaryOpen" width="720px" append-to-body>
      <div class="summary-dialog">
        <div class="summary-main">{{ summaryText || '-' }}</div>
        <div v-if="summaryRiskTextFull" class="summary-risk">{{ summaryRiskTextFull }}</div>
      </div>
    </el-dialog>

    <el-dialog :title="commanderTitle" :visible.sync="commanderOpen" width="920px" append-to-body>
      <div v-loading="commanderLoading" class="commander-dialog">
        <div class="commander-state">
          <el-tag size="small" :type="summaryRiskType(commanderState.riskLevel)">{{ summaryRiskText(commanderState.riskLevel) }}</el-tag>
          <span>分值 {{ commanderState.riskScore || 0 }}</span>
          <span>最近决策 {{ dnsr1StatusText(commanderState.lastDecision, 'decision') }}</span>
          <span>连续不可访问 {{ commanderState.consecutiveUnavailableCount || 0 }}</span>
        </div>
        <div class="commander-summary">{{ localizeDnsr1Text(commanderState.commanderSummary) || '暂无指挥官状态' }}</div>
        <el-table :data="commanderLogs" size="small" class="commander-table">
          <el-table-column label="时间" prop="createTime" width="160" />
          <el-table-column label="阶段" width="120">
            <template slot-scope="scope">{{ dnsr1StatusText(scope.row.phase, 'phase') }}</template>
          </el-table-column>
          <el-table-column label="决策" width="110">
            <template slot-scope="scope">
              <el-tag size="mini" :type="commanderDecisionType(scope.row.decision)">{{ dnsr1StatusText(scope.row.decision, 'decision') }}</el-tag>
            </template>
          </el-table-column>
          <el-table-column label="动作" width="150" show-overflow-tooltip>
            <template slot-scope="scope">{{ dnsr1StatusText(scope.row.finalAction, 'action') }}</template>
          </el-table-column>
          <el-table-column label="风险" width="90">
            <template slot-scope="scope">{{ summaryRiskText(scope.row.riskLevel) }}</template>
          </el-table-column>
          <el-table-column label="理由" min-width="280" show-overflow-tooltip>
            <template slot-scope="scope">{{ localizeDnsr1Text(scope.row.reason) }}</template>
          </el-table-column>
        </el-table>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { getAiOverview, refreshAiDomainSummary, listAiCommanderLogs } from '@/api/dnsr1/ai'
import { optionType, aiRiskLabelOptions } from '../components/options'
import { dnsr1StatusText, localizeDnsr1Text } from '@/utils/dnsr1Status'

export default {
  name: 'Dnsr1AiDashboard',
  data() {
    return {
      loading: false,
      summaryRefreshing: false,
      stats: {},
      summaryStats: {},
      domainSummaries: [],
      recentTasks: [],
      accessLogs: { rows: [], shapeStats: [] },
      summaryOpen: false,
      summaryTitle: '',
      summaryText: '',
      summaryRiskTextFull: '',
      commanderOpen: false,
      commanderLoading: false,
      commanderTitle: '',
      commanderState: {},
      commanderLogs: []
    }
  },
  computed: {
    metrics() {
      return [
        { key: 'domains', label: '检测域名数量', value: this.num(this.summaryStats.summaryDomains || this.stats.detectedDomains), hint: '已生成总描述词的域名', tone: 'blue' },
        { key: 'todayUrls', label: '今日检测URL', value: this.num(this.stats.todayUrls), hint: '今天创建的链接任务', tone: 'green' },
        { key: 'todayBad', label: '今日查处违规', value: this.num(this.stats.todayViolations), hint: '高风险/命中/违规', tone: 'red' },
        { key: 'weekBad', label: '一周查处违规', value: this.num(this.stats.weekViolations), hint: (this.stats.queuedTasks || 0) + ' 条队列中', tone: 'orange' }
      ]
    }
  },
  created() {
    this.loadData()
  },
  methods: {
    dnsr1StatusText,
    localizeDnsr1Text,
    loadData() {
      this.loading = true
      getAiOverview().then(response => {
        const data = response.data || {}
        this.stats = data.stats || {}
        this.summaryStats = data.summaryStats || {}
        this.domainSummaries = data.domainSummaries || []
        this.recentTasks = data.recentTasks || []
        this.accessLogs = data.accessLogs || { rows: [], shapeStats: [] }
      }).finally(() => {
        this.loading = false
      })
    },
    num(value) {
      return Number(value || 0).toLocaleString()
    },
    riskLabelType(value) {
      return optionType(aiRiskLabelOptions, value)
    },
    rowHost(row) {
      return this.primaryHost(row.host || row.domainName || row.fqdn || '')
    },
    primaryHost(value) {
      const text = String(value || '').trim()
      if (!text) return ''
      return text.split(/[,，\s]+/).filter(Boolean)[0] || text
    },
    displayLogUrl(row) {
      const target = String(row.openUrl || row.targetUrl || row.uri || '').trim()
      const host = this.rowHost(row)
      if (/^https?:\/\//i.test(target)) return target
      if (/^\/\//.test(target)) return window.location.protocol + target
      if (target && target.charAt(0) === '/' && host) return this.urlFromHost(host) + target
      return target || this.urlFromHost(host)
    },
    displayShape(row) {
      const shape = row.shape || row.urlShape || row.uri || '-'
      const host = this.rowHost(row)
      return host ? host + shape : shape
    },
    displayShapeUrl(row) {
      return row.openUrl || row.targetUrl || ''
    },
    handleDomainCommand(command, row) {
      const host = this.rowHost(row)
      if (!host) return
      const map = {
        monitorPreview: { path: '/resolve-monitor-report/preview', query: { view: 'preview', host } },
        monitorDomains: { path: '/resolve-monitor-report/domains', query: { view: 'domains', keyword: host } },
        monitorLogs: { path: '/resolve-monitor-report/access-logs', query: { view: 'accessLogs', host } },
        aiDomains: { path: '/ai-detection/risk-tasks', query: { view: 'domains', host } },
        snapshots: { path: '/ai-detection/snapshots', query: { host } }
      }
      if (map[command]) this.$router.push(map[command])
    },
    openMonitor(row, view) {
      const host = this.rowHost(row)
      if (!host) return
      const queryView = view === 'logs' ? 'accessLogs' : 'preview'
      const path = view === 'logs' ? '/resolve-monitor-report/access-logs' : '/resolve-monitor-report/preview'
      this.$router.push({ path, query: { view: queryView, host } })
    },
    openUrl(url) {
      if (!url) return
      window.open(url, '_blank', 'noopener,noreferrer')
    },
    urlFromHost(host) {
      return host ? 'http://' + host : ''
    },
    refreshDomainSummary() {
      this.summaryRefreshing = true
      refreshAiDomainSummary({ days: 7, limit: 80 }).then(response => {
        const data = response.data || {}
        this.$modal.msgSuccess('已刷新 ' + (data.success || 0) + ' 个域名总描述词')
        this.loadData()
      }).finally(() => {
        this.summaryRefreshing = false
      })
    },
    openSummary(row) {
      this.summaryTitle = '总描述词 ' + (row.host || '')
      this.summaryText = row.contentDescription || ''
      this.summaryRiskTextFull = row.riskSummary || ''
      this.summaryOpen = true
    },
    openCommander(row) {
      this.commanderTitle = 'AI指挥记录 ' + (row.host || '')
      this.commanderOpen = true
      this.commanderLoading = true
      this.commanderState = {}
      this.commanderLogs = []
      listAiCommanderLogs({ host: row.host, recordId: row.recordId, limit: 80 }).then(response => {
        const data = response.data || {}
        this.commanderState = data.state || {}
        this.commanderLogs = data.logs || []
      }).finally(() => {
        this.commanderLoading = false
      })
    },
    summaryRiskText(value) {
      return dnsr1StatusText(value, 'risk')
    },
    summaryRiskType(value) {
      if (value === 'CRITICAL' || value === 'HIT') return 'danger'
      if (value === 'HIGH') return 'warning'
      if (value === 'MEDIUM' || value === 'LOW') return 'info'
      return 'success'
    },
    commanderDecisionType(value) {
      if (value === 'EXECUTE' || value === 'FINALIZE') return 'primary'
      if (value === 'RULE_ONLY') return 'warning'
      if (value === 'SKIP') return 'info'
      return 'success'
    }
  }
}
</script>

<style scoped>
.ai-page-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 14px;
}
.head-actions {
  display: flex;
  gap: 8px;
}
.ai-page-head h2 {
  margin: 4px 0 0;
  font-size: 22px;
  color: #172033;
}
.ai-page-kicker {
  color: #45494f;
  font-size: 13px;
  font-weight: 700;
}
.ai-metrics {
  margin-bottom: 14px;
}
.ai-metric {
  min-height: 112px;
  padding: 18px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.ai-metric span,
.ai-metric em {
  display: block;
  color: #667085;
  font-style: normal;
}
.ai-metric strong {
  display: block;
  margin: 10px 0 6px;
  font-size: 28px;
  color: #172033;
}
.tone-blue { border-top: 3px solid #45494f; }
.tone-green { border-top: 3px solid #12b76a; }
.tone-red { border-top: 3px solid #f04438; }
.tone-orange { border-top: 3px solid #f79009; }
.ai-section {
  margin-bottom: 14px;
  padding: 14px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.ai-section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}
.ai-section-head span {
  font-weight: 700;
  color: #172033;
}
.ai-section-head small {
  color: #667085;
}
.shape-row {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  padding: 10px 0;
  border-bottom: 1px solid #eef2f7;
}
.shape-row span,
.shape-link {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.domain-link,
.url-link,
.shape-link {
  max-width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: #45494f;
  cursor: pointer;
  text-align: left;
  vertical-align: middle;
}
.domain-link:hover,
.url-link:hover,
.shape-link:hover {
  color: #45494f;
}
.ai-empty {
  padding: 24px 0;
  text-align: center;
  color: #98a2b3;
}
.desc-btn {
  display: -webkit-box;
  width: 100%;
  max-height: 58px;
  overflow: hidden;
  padding: 0;
  border: 0;
  background: transparent;
  color: #344054;
  text-align: left;
  line-height: 1.45;
  cursor: pointer;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
}
.desc-btn:hover {
  color: #45494f;
}
.summary-cell {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}
.summary-cell .desc-btn {
  flex: 1;
}
.summary-dialog {
  max-height: 60vh;
  overflow: auto;
  line-height: 1.7;
  color: #344054;
}
.summary-main,
.summary-risk {
  white-space: pre-wrap;
}
.summary-risk {
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid #e5e9f2;
  color: #667085;
}
.commander-dialog {
  min-height: 180px;
}
.commander-state {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin-bottom: 10px;
  color: #475467;
}
.commander-summary {
  margin-bottom: 12px;
  padding: 10px 12px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #344054;
  line-height: 1.6;
  white-space: pre-wrap;
}
.commander-table {
  margin-top: 8px;
}
</style>
