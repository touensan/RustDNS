<template>
  <div class="app-container ai-domain-page">
    <el-form :model="queryParams" ref="queryForm" size="small" :inline="true" label-width="84px" class="domain-query">
      <el-form-item label="检测域名">
        <el-input v-model="queryParams.host" placeholder="域名关键词" clearable style="width: 210px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="对应用户">
        <el-input v-model="queryParams.userName" placeholder="用户名" clearable style="width: 150px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="风控标签">
        <el-select v-model="queryParams.riskLabelFilter" clearable style="width: 130px" @change="handleQuery">
          <el-option v-for="item in aiRiskLabelOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item>
        <el-button type="primary" icon="el-icon-search" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" @click="resetQuery">重置</el-button>
        <el-button icon="el-icon-download" @click="handleExportDomains">导出域名</el-button>
      </el-form-item>
    </el-form>

    <el-table v-loading="loading" :data="domainList" class="domain-table">
      <el-table-column label="检测域名" min-width="210" show-overflow-tooltip>
        <template slot-scope="scope">
          <el-dropdown trigger="click" @command="handleDomainCommand($event, scope.row)">
            <button type="button" class="domain-link" @click.stop="openUrlDirectory(scope.row)">
              {{ scope.row.host }}<i class="el-icon-arrow-down el-icon--right" />
            </button>
            <el-dropdown-menu slot="dropdown">
              <el-dropdown-item command="urls" icon="el-icon-menu">URL目录</el-dropdown-item>
              <el-dropdown-item command="tasks" icon="el-icon-search">检测列表</el-dropdown-item>
              <el-dropdown-item command="snapshots" icon="el-icon-folder-opened">快照管理</el-dropdown-item>
              <el-dropdown-item command="memory" icon="el-icon-tickets">记忆文件</el-dropdown-item>
              <el-dropdown-item v-if="canOpenMonitor(scope.row)" command="monitorPreview" icon="el-icon-data-line">解析监控</el-dropdown-item>
              <el-dropdown-item v-if="canOpenMonitor(scope.row)" command="monitorDomains" icon="el-icon-s-grid">域名列表</el-dropdown-item>
              <el-dropdown-item v-if="canOpenMonitor(scope.row)" command="monitorLogs" icon="el-icon-document">访问日志</el-dropdown-item>
            </el-dropdown-menu>
          </el-dropdown>
        </template>
      </el-table-column>
      <el-table-column label="用户" prop="userName" width="130" show-overflow-tooltip />
      <el-table-column label="来源" width="110" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="scope.row.sourceMode === 'RECORD' ? 'success' : 'info'">
            {{ sourceModeText(scope.row) }}
          </el-tag>
        </template>
      </el-table-column>
      <el-table-column label="AI检测" width="110" align="center">
        <template slot-scope="scope">
          <el-switch
            :value="scope.row.reviewEnabled === 1"
            :disabled="scope.row.switchLoading"
            @change="toggleReviewEnabled(scope.row, $event)"
          />
        </template>
      </el-table-column>
      <el-table-column label="检测规模" width="170">
        <template slot-scope="scope">
          <div>任务 {{ scope.row.taskCount || 0 }} / 候选 {{ scope.row.candidateCount || 0 }}</div>
          <div class="muted-line">快照 {{ scope.row.snapshotCount || 0 }} / 本地 {{ scope.row.localSnapshotCount || 0 }}</div>
        </template>
      </el-table-column>
      <el-table-column label="SPA证据" min-width="300">
        <template slot-scope="scope">
          <div v-if="hasSpaEvidence(scope.row)" class="spa-evidence-cell">
            <div class="spa-tag-row">
              <el-tag v-for="tag in spaEvidenceTags(scope.row)" :key="tag.label" size="mini" :type="tag.type">{{ tag.label }}</el-tag>
            </div>
            <div v-if="spaEvidenceRoutes(scope.row).length" class="spa-evidence-line">隐藏路由：{{ shortJoin(spaEvidenceRoutes(scope.row), 3) }}</div>
            <div v-if="spaEvidenceChunks(scope.row).length" class="spa-evidence-line">高危chunk：{{ shortJoin(spaEvidenceChunks(scope.row), 3) }}</div>
            <div v-if="spaEvidenceTerms(scope.row).length" class="spa-evidence-line">业务词：{{ shortJoin(spaEvidenceTerms(scope.row), 4) }}</div>
            <div class="spa-hint">日志未必出现这些路径，来源为 JS Router/静态组件。</div>
          </div>
          <span v-else class="muted-line">暂无SPA证据</span>
        </template>
      </el-table-column>
      <el-table-column label="风控" width="110" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="riskLabelType(scope.row.riskLabel)">{{ scope.row.riskLabel }}</el-tag>
          <div class="muted-line">风 {{ scope.row.maxRiskScore || 0 }} / 疑 {{ scope.row.maxSuspicionScore || 0 }}</div>
        </template>
      </el-table-column>
      <el-table-column label="站点判定与描述" min-width="360">
        <template slot-scope="scope">
          <button type="button" class="desc-btn" @click="openDescription(scope.row)">
            {{ scope.row.displayDescription || '-' }}
          </button>
        </template>
      </el-table-column>
      <el-table-column label="最近检测" prop="latestTime" width="160" align="center" />
      <el-table-column label="操作" width="250" fixed="right">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-menu" @click="openUrlDirectory(scope.row)">URL目录</el-button>
          <el-button size="mini" type="text" icon="el-icon-tickets" @click="openMemory(scope.row)">记忆文件</el-button>
          <el-button size="mini" type="text" icon="el-icon-refresh" @click="refreshSummary(scope.row)">刷新描述</el-button>
          <el-button size="mini" type="text" icon="el-icon-delete" class="danger-btn" @click="removeDomain(scope.row)">删除</el-button>
        </template>
      </el-table-column>
    </el-table>

    <div class="domain-mobile-list">
      <div v-for="row in domainList" :key="row.host" class="domain-card">
        <div class="domain-card-head">
          <button type="button" class="domain-link" @click="openUrlDirectory(row)">{{ row.host }}</button>
          <el-tag size="mini" :type="riskLabelType(row.riskLabel)">{{ row.riskLabel }}</el-tag>
        </div>
        <div class="domain-card-meta">
          <span>{{ sourceModeText(row) }}</span>
          <span>AI {{ row.reviewEnabled === 1 ? '开启' : '关闭' }}</span>
          <span>任务 {{ row.taskCount || 0 }}</span>
          <span>候选 {{ row.candidateCount || 0 }}</span>
          <span>快照 {{ row.snapshotCount || 0 }}</span>
          <span>本地 {{ row.localSnapshotCount || 0 }}</span>
        </div>
        <div v-if="hasSpaEvidence(row)" class="spa-evidence-cell mobile-spa-evidence">
          <div class="spa-tag-row">
            <el-tag v-for="tag in spaEvidenceTags(row)" :key="tag.label" size="mini" :type="tag.type">{{ tag.label }}</el-tag>
          </div>
          <div v-if="spaEvidenceRoutes(row).length" class="spa-evidence-line">隐藏路由：{{ shortJoin(spaEvidenceRoutes(row), 3) }}</div>
          <div v-if="spaEvidenceChunks(row).length" class="spa-evidence-line">高危chunk：{{ shortJoin(spaEvidenceChunks(row), 3) }}</div>
          <div v-if="spaEvidenceTerms(row).length" class="spa-evidence-line">业务词：{{ shortJoin(spaEvidenceTerms(row), 4) }}</div>
        </div>
        <button type="button" class="desc-btn domain-card-desc" @click="openDescription(row)">
          {{ row.displayDescription || '-' }}
        </button>
        <div class="domain-card-actions">
          <el-switch
            :value="row.reviewEnabled === 1"
            :disabled="row.switchLoading"
            @change="toggleReviewEnabled(row, $event)"
          />
          <el-button size="mini" type="primary" plain icon="el-icon-menu" @click="openUrlDirectory(row)">URL目录</el-button>
          <el-button size="mini" icon="el-icon-tickets" @click="openMemory(row)">记忆文件</el-button>
          <el-button size="mini" icon="el-icon-refresh" @click="refreshSummary(row)">刷新描述</el-button>
          <el-button size="mini" type="danger" plain icon="el-icon-delete" @click="removeDomain(row)">删除</el-button>
        </div>
      </div>
    </div>

    <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    <el-dialog :title="descTitle" :visible.sync="descOpen" width="760px" append-to-body>
      <div class="full-desc">{{ descText || '-' }}</div>
      <router-link v-for="id in observationRefs" :key="id" :to="{path: '/ai-detection/snapshots', query: {id: String(id)}}" style="display:inline-block;margin:8px 14px 0 0;color:#292d33">查看依据快照 #{{ id }}</router-link>
    </el-dialog>

    <el-dialog :title="memoryTitle" :visible.sync="memoryOpen" width="920px" append-to-body>
      <div v-loading="memoryLoading" class="memory-dialog">
        <div class="memory-meta">
          <span>{{ memoryData.memoryPath || '暂无记忆文件路径' }}</span>
          <el-tag v-if="memoryData.exists" size="mini" type="success">已生成</el-tag>
          <el-tag v-else size="mini" type="info">未生成</el-tag>
        </div>
        <pre class="memory-content">{{ memoryData.content || '暂无记忆内容' }}</pre>
      </div>
    </el-dialog>

    <el-dialog :title="urlDialogTitle" :visible.sync="urlDialogOpen" width="1080px" append-to-body class="url-dialog">
      <el-form :model="urlQuery" size="small" :inline="true" label-width="78px" class="url-query">
        <el-form-item label="URL">
          <el-input v-model="urlQuery.targetUrl" placeholder="URL关键词" clearable style="width: 240px" @keyup.enter.native="handleUrlQuery" />
        </el-form-item>
        <el-form-item label="形态">
          <el-input v-model="urlQuery.urlShape" placeholder="URL形态" clearable style="width: 180px" @keyup.enter.native="handleUrlQuery" />
        </el-form-item>
        <el-form-item label="类型">
          <el-select v-model="urlQuery.sourceType" clearable style="width: 120px" @change="handleUrlQuery">
            <el-option label="链接" value="URL" />
            <el-option label="网页" value="WEBPAGE" />
            <el-option label="SPA路由" value="SPA_ROUTE" />
            <el-option label="图片" value="IMAGE" />
            <el-option label="文本" value="TEXT" />
          </el-select>
        </el-form-item>
        <el-form-item label="风控">
          <el-select v-model="urlQuery.riskLabelFilter" clearable style="width: 120px" @change="handleUrlQuery">
            <el-option v-for="item in aiRiskLabelOptions" :key="item.value" :label="item.label" :value="item.value" />
          </el-select>
        </el-form-item>
        <el-form-item label="检测状态">
          <el-select v-model="urlQuery.detectionStatus" clearable style="width: 130px" @change="handleUrlQuery">
            <el-option v-for="item in detectionStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
          </el-select>
        </el-form-item>
        <el-form-item>
          <el-button type="primary" icon="el-icon-search" @click="handleUrlQuery">搜索</el-button>
          <el-button icon="el-icon-download" @click="handleExportUrls">导出URL</el-button>
        </el-form-item>
      </el-form>

      <el-table v-loading="urlLoading" :data="urlList" class="url-table">
        <el-table-column label="URL" min-width="300" show-overflow-tooltip>
          <template slot-scope="scope">
            <button type="button" class="url-link" @click="openBrowser(scope.row.openUrl)">{{ scope.row.openUrl || scope.row.targetUrl }}</button>
            <div class="muted-line">{{ scope.row.urlShape || '-' }}</div>
          </template>
        </el-table-column>
        <el-table-column label="SPA证据" min-width="300">
          <template slot-scope="scope">
            <div v-if="hasSpaEvidence(scope.row)" class="spa-evidence-cell">
              <div class="spa-tag-row">
                <el-tag v-for="tag in spaEvidenceTags(scope.row)" :key="tag.label" size="mini" :type="tag.type">{{ tag.label }}</el-tag>
              </div>
              <div v-if="spaEvidenceRoutes(scope.row).length" class="spa-evidence-line">隐藏路由：{{ shortJoin(spaEvidenceRoutes(scope.row), 3) }}</div>
              <div v-if="spaEvidenceChunks(scope.row).length" class="spa-evidence-line">高危chunk：{{ shortJoin(spaEvidenceChunks(scope.row), 3) }}</div>
              <div v-if="spaEvidenceTerms(scope.row).length" class="spa-evidence-line">业务词：{{ shortJoin(spaEvidenceTerms(scope.row), 4) }}</div>
              <div v-if="spaEvidenceDecodedUrls(scope.row).length" class="spa-evidence-line">解码URL：{{ shortJoin(spaEvidenceDecodedUrls(scope.row), 2) }}</div>
            </div>
            <span v-else class="muted-line">无</span>
          </template>
        </el-table-column>
        <el-table-column label="快照附件" min-width="220">
          <template slot-scope="scope">
            <div v-if="scope.row.fileLinks && scope.row.fileLinks.length" class="file-links">
              <a v-for="file in scope.row.fileLinks" :key="file.label + file.path" :href="fileUrl(file.path)" target="_blank" rel="noopener noreferrer">{{ file.label }}</a>
            </div>
            <span v-else class="muted-line">无本地附件</span>
          </template>
        </el-table-column>
        <el-table-column label="风控" width="90" align="center">
          <template slot-scope="scope">
            <el-tag size="mini" :type="riskLabelType(scope.row.riskLabel)">{{ scope.row.riskLabel }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="检测状态" width="110" align="center">
          <template slot-scope="scope">
            <el-tag size="mini" :type="detectionStatusType(scope.row.detectionStatus)">{{ scope.row.detectionStatusText || '未检测' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="摘要/描述词" min-width="320">
          <template slot-scope="scope">
            <button type="button" class="summary-btn" @click="openUrlSummary(scope.row)">
              <span class="summary-kind">{{ scope.row.displayKind || '摘要' }}</span>
              {{ scope.row.displaySummary || '-' }}
            </button>
          </template>
        </el-table-column>
        <el-table-column label="快照/检测" width="120" align="center">
          <template slot-scope="scope">
            <div>{{ scope.row.snapshotId || '-' }}</div>
            <div class="muted-line">{{ scope.row.taskId || scope.row.candidateId || '-' }}</div>
          </template>
        </el-table-column>
        <el-table-column label="时间" prop="eventTime" width="160" align="center" />
      </el-table>

      <div class="url-mobile-list">
        <div v-for="row in urlList" :key="(row.taskId || row.candidateId || row.snapshotId) + '-' + row.openUrl" class="url-card">
          <div class="url-card-head">
            <el-tag size="mini" :type="riskLabelType(row.riskLabel)">{{ row.riskLabel }}</el-tag>
            <el-tag size="mini" :type="detectionStatusType(row.detectionStatus)">{{ row.detectionStatusText || '未检测' }}</el-tag>
            <span>{{ row.sourceType || '-' }}</span>
          </div>
          <button type="button" class="url-link url-card-main" @click="openBrowser(row.openUrl)">{{ row.openUrl || row.targetUrl }}</button>
          <div v-if="hasSpaEvidence(row)" class="spa-evidence-cell mobile-spa-evidence">
            <div class="spa-tag-row">
              <el-tag v-for="tag in spaEvidenceTags(row)" :key="tag.label" size="mini" :type="tag.type">{{ tag.label }}</el-tag>
            </div>
            <div v-if="spaEvidenceRoutes(row).length" class="spa-evidence-line">隐藏路由：{{ shortJoin(spaEvidenceRoutes(row), 3) }}</div>
            <div v-if="spaEvidenceChunks(row).length" class="spa-evidence-line">高危chunk：{{ shortJoin(spaEvidenceChunks(row), 3) }}</div>
            <div v-if="spaEvidenceTerms(row).length" class="spa-evidence-line">业务词：{{ shortJoin(spaEvidenceTerms(row), 4) }}</div>
          </div>
          <button type="button" class="summary-btn mobile-summary" @click="openUrlSummary(row)">
            <span class="summary-kind">{{ row.displayKind || '摘要' }}</span>
            {{ row.displaySummary || '-' }}
          </button>
          <div v-if="row.fileLinks && row.fileLinks.length" class="file-links">
            <a v-for="file in row.fileLinks" :key="file.label + file.path" :href="fileUrl(file.path)" target="_blank" rel="noopener noreferrer">{{ file.label }}</a>
          </div>
        </div>
      </div>

      <pagination v-show="urlTotal > 0" :total="urlTotal" :page.sync="urlQuery.pageNum" :limit.sync="urlQuery.pageSize" @pagination="getUrlList" />
    </el-dialog>
  </div>
</template>

<script>
import { listAiDomain, listAiDomainUrl, refreshAiDomainSummary, updateAiDomainReviewEnabled, deleteAiDomain, getAiCommanderMemory } from '@/api/dnsr1/ai'
import { optionType, aiRiskLabelOptions } from '../components/options'
import { parseTime } from '@/utils/ruoyi'
import { exportRowsToExcel, loadPagedRows } from '@/utils/dnsr1Excel'

export default {
  name: 'Dnsr1AiDomains',
  data() {
    return {
      aiRiskLabelOptions,
      detectionStatusOptions: [
        { label: '已检测', value: 'DETECTED' },
        { label: '未检测', value: 'UNDETECTED' },
        { label: '排队中', value: 'QUEUED' },
        { label: '不检测', value: 'NOT_DETECT' },
        { label: '检测失败', value: 'FAILED' }
      ],
      loading: false,
      total: 0,
      domainList: [],
      queryParams: {
        pageNum: 1,
        pageSize: 10,
        host: undefined,
        userName: undefined,
        riskLabelFilter: undefined
      },
      descOpen: false,
      descTitle: '',
      descText: '',
      observationRefs: [],
      memoryOpen: false,
      memoryLoading: false,
      memoryTitle: '',
      memoryData: {},
      urlDialogOpen: false,
      urlDialogTitle: '',
      urlLoading: false,
      urlTotal: 0,
      urlList: [],
      currentHost: '',
      urlQuery: {
        pageNum: 1,
        pageSize: 10,
        host: undefined,
        targetUrl: undefined,
        urlShape: undefined,
        sourceType: undefined,
        riskLabelFilter: undefined,
        detectionStatus: undefined
      }
    }
  },
  created() {
    this.applyRouteQuery(this.$route.query || {})
    this.getList()
  },
  watch: {
    '$route.query'(query) {
      this.applyRouteQuery(query || {})
      this.handleQuery()
    }
  },
  methods: {
    parseTime,
    getList() {
      this.loading = true
      listAiDomain(this.queryParams).then(response => {
        this.domainList = response.rows || []
        this.total = response.total || 0
      }).finally(() => {
        this.loading = false
      })
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.queryParams = {
        pageNum: 1,
        pageSize: 10,
        host: undefined,
        userName: undefined,
        riskLabelFilter: undefined
      }
      this.getList()
    },
    applyRouteQuery(query) {
      if (query.host) this.queryParams.host = query.host
      if (query.fqdn) this.queryParams.host = query.fqdn
      if (query.riskLabel) this.queryParams.riskLabelFilter = query.riskLabel
    },
    riskLabelType(value) {
      return optionType(aiRiskLabelOptions, value)
    },
    detectionStatusType(value) {
      const map = {
        DETECTED: 'success',
        UNDETECTED: 'info',
        QUEUED: 'warning',
        NOT_DETECT: 'info',
        FAILED: 'danger'
      }
      return map[value] || 'info'
    },
    openUrlDirectory(row) {
      this.currentHost = row.host
      this.urlDialogTitle = 'URL目录 ' + row.host
      this.urlDialogOpen = true
      this.urlQuery = {
        pageNum: 1,
        pageSize: 10,
        host: row.host,
        targetUrl: undefined,
        urlShape: undefined,
        sourceType: undefined,
        riskLabelFilter: undefined,
        detectionStatus: undefined
      }
      this.getUrlList()
    },
    getUrlList() {
      if (!this.urlQuery.host) return
      this.urlLoading = true
      listAiDomainUrl(this.urlQuery).then(response => {
        this.urlList = response.rows || []
        this.urlTotal = response.total || 0
      }).finally(() => {
        this.urlLoading = false
      })
    },
    handleUrlQuery() {
      this.urlQuery.pageNum = 1
      this.getUrlList()
    },
    async handleExportDomains() {
      const rows = await loadPagedRows(listAiDomain, this.queryParams)
      exportRowsToExcel({
        fileName: `AI监控域名_${this.parseTime(new Date(), '{y}{m}{d}{h}{i}{s}')}.xlsx`,
        sheetName: 'AI监控域名',
        columns: [
          { label: '检测域名', value: row => row.host || '' },
          { label: '对应用户', value: row => row.userName || '' },
          { label: '来源', value: row => this.sourceModeText(row) },
          { label: 'AI检测', value: row => row.reviewEnabled === 1 ? '开启' : '关闭' },
          { label: '任务数', value: row => row.taskCount || 0 },
          { label: '候选数', value: row => row.candidateCount || 0 },
          { label: '快照数', value: row => row.snapshotCount || 0 },
          { label: '本地快照数', value: row => row.localSnapshotCount || 0 },
          { label: '风控标签', value: row => row.riskLabel || '' },
          { label: '最高分值', value: row => row.maxRiskScore || 0 },
          { label: '最高怀疑分', value: row => row.maxSuspicionScore || 0 },
          { label: 'SPA隐藏路由', value: row => this.shortJoin(this.spaEvidenceRoutes(row), 8) },
          { label: 'SPA高危chunk', value: row => this.shortJoin(this.spaEvidenceChunks(row), 8) },
          { label: 'SPA业务词', value: row => this.shortJoin(this.spaEvidenceTerms(row), 10) },
          { label: '总指挥描述', value: row => row.displayDescription || '' },
          { label: '最近检测', value: row => row.latestTime || '' }
        ],
        rows
      })
      this.$modal.msgSuccess('AI监控域名已导出')
    },
    sourceModeText(row) {
      return row && row.sourceMode === 'RECORD' ? '本站解析' : '用户自查'
    },
    canOpenMonitor(row) {
      return !!(row && (row.recordId || row.sourceMode === 'RECORD'))
    },
    async handleExportUrls() {
      if (!this.urlQuery.host) {
        this.$modal.msgWarning('请先打开一个域名的URL目录')
        return
      }
      const rows = await loadPagedRows(listAiDomainUrl, this.urlQuery)
      exportRowsToExcel({
        fileName: `AI监控URL_${this.urlQuery.host}_${this.parseTime(new Date(), '{y}{m}{d}{h}{i}{s}')}.xlsx`,
        sheetName: 'AI监控URL',
        columns: [
          { label: '检测域名', value: row => this.currentHost || this.urlQuery.host || '' },
          { label: 'URL', value: row => row.openUrl || row.targetUrl || '' },
          { label: 'URL形态', value: row => row.urlShape || '' },
          { label: '类型', value: row => row.sourceType || '' },
          { label: '风控标签', value: row => row.riskLabel || '' },
          { label: '检测状态', value: row => row.detectionStatusText || '' },
          { label: 'SPA隐藏路由', value: row => this.shortJoin(this.spaEvidenceRoutes(row), 8) },
          { label: 'SPA高危chunk', value: row => this.shortJoin(this.spaEvidenceChunks(row), 8) },
          { label: 'SPA业务词', value: row => this.shortJoin(this.spaEvidenceTerms(row), 10) },
          { label: '解码URL', value: row => this.shortJoin(this.spaEvidenceDecodedUrls(row), 8) },
          { label: '内容类型', value: row => row.displayKind || '摘要' },
          { label: '摘要/描述词', value: row => row.displaySummary || '' },
          { label: '快照ID', value: row => row.snapshotId || '' },
          { label: '任务ID', value: row => row.taskId || '' },
          { label: '候选ID', value: row => row.candidateId || '' },
          { label: '时间', value: row => row.eventTime || '' }
        ],
        rows
      })
      this.$modal.msgSuccess('AI监控URL已导出')
    },
    handleDomainCommand(command, row) {
      const host = row.host
      const map = {
        urls: null,
        memory: null,
        tasks: { path: '/ai-detection/tasks', query: { fqdn: host } },
        snapshots: { path: '/ai-detection/snapshots', query: { host } },
        monitorPreview: { path: '/resolve-monitor-report/preview', query: { view: 'preview', host } },
        monitorDomains: { path: '/resolve-monitor-report/domains', query: { view: 'domains', keyword: host } },
        monitorLogs: { path: '/resolve-monitor-report/access-logs', query: { view: 'accessLogs', host } }
      }
      if (command === 'urls') {
        this.openUrlDirectory(row)
      } else if (command === 'memory') {
        this.openMemory(row)
      } else if (!this.canOpenMonitor(row) && ['monitorPreview', 'monitorDomains', 'monitorLogs'].includes(command)) {
        this.$modal.msgWarning('该域名属于用户在线自查，不在本站解析域名列表中')
      } else if (map[command]) {
        this.$router.push(map[command])
      }
    },
    toggleReviewEnabled(row, value) {
      const nextValue = value ? 1 : 0
      const previous = row.reviewEnabled
      this.$set(row, 'switchLoading', true)
      this.$set(row, 'reviewEnabled', nextValue)
      updateAiDomainReviewEnabled({ host: row.host, reviewEnabled: nextValue }).then(() => {
        this.$modal.msgSuccess(nextValue === 1 ? 'AI检测已开启' : 'AI检测已关闭')
      }).catch(() => {
        this.$set(row, 'reviewEnabled', previous)
      }).finally(() => {
        this.$set(row, 'switchLoading', false)
      })
    },
    removeDomain(row) {
      this.$modal.confirm(`确认把 ${row.host} 从 AI检测域名列表删除吗？这不会删除本站解析记录。`).then(() => {
        return deleteAiDomain(row.host)
      }).then(() => {
        this.$modal.msgSuccess('已从检测列表移除')
        this.getList()
      }).catch(() => {})
    },
    refreshSummary(row) {
      refreshAiDomainSummary({ host: row.host, days: 7, forceModel: true }).then(() => {
        this.$modal.msgSuccess('总描述已刷新')
        this.getList()
      })
    },
    openDescription(row) {
      this.openTextDialog('站点判定与描述 ' + row.host, row.displayDescription || '')
      this.observationRefs = (row.siteObservation && row.siteObservation.snapshots) || []
    },
    openUrlSummary(row) {
      const title = (row.displayKind || '摘要') + ' ' + (row.openUrl || row.targetUrl || '')
      this.openTextDialog(title, row.displaySummary || '')
    },
    openTextDialog(title, text) {
      this.observationRefs = []
      this.descTitle = title
      this.descText = text || ''
      this.descOpen = true
    },
    openMemory(row) {
      this.memoryTitle = 'AI总指挥记忆文件 ' + row.host
      this.memoryOpen = true
      this.memoryLoading = true
      this.memoryData = {}
      getAiCommanderMemory({ host: row.host, recordId: row.recordId, maxChars: 120000 }).then(response => {
        this.memoryData = response.data || {}
      }).finally(() => {
        this.memoryLoading = false
      })
    },
    openBrowser(url) {
      if (!url) return
      window.open(url, '_blank', 'noopener,noreferrer')
    },
    fileUrl(url) {
      if (!url) return ''
      if (/^https?:\/\//i.test(url)) return url
      return process.env.VUE_APP_BASE_API + url
    },
    spaEvidence(row) {
      return row && row.spaEvidence ? row.spaEvidence : {}
    },
    hasSpaEvidence(row) {
      const evidence = this.spaEvidence(row)
      return Number(evidence.hasEvidence || 0) > 0
    },
    spaEvidenceTags(row) {
      const evidence = this.spaEvidence(row)
      const tags = []
      if (Number(evidence.routePathCount || 0) > 0) tags.push({ label: `路由 ${evidence.routePathCount}`, type: 'danger' })
      if (Number(evidence.chunkSignalCount || 0) > 0) tags.push({ label: `chunk ${evidence.chunkSignalCount}`, type: 'warning' })
      if (Number(evidence.businessTermCount || 0) > 0) tags.push({ label: `业务词 ${evidence.businessTermCount}`, type: 'warning' })
      if (Number(evidence.decodedUrlCount || 0) > 0) tags.push({ label: `解码URL ${evidence.decodedUrlCount}`, type: 'danger' })
      if (Number(evidence.spaSignalCount || 0) > 0) tags.push({ label: `SPA ${evidence.spaSignalCount}`, type: 'info' })
      return tags.length ? tags : [{ label: '静态证据', type: 'info' }]
    },
    spaEvidenceRoutes(row) {
      const evidence = this.spaEvidence(row)
      const suspicious = this.listValue(evidence.suspiciousRoutePaths)
      return suspicious.length ? suspicious : this.listValue(evidence.routePaths)
    },
    spaEvidenceChunks(row) {
      return this.listValue(this.spaEvidence(row).chunkSignals)
    },
    spaEvidenceTerms(row) {
      return this.listValue(this.spaEvidence(row).businessTerms)
    },
    spaEvidenceDecodedUrls(row) {
      return this.listValue(this.spaEvidence(row).decodedUrls)
    },
    listValue(value) {
      return Array.isArray(value) ? value.filter(item => item !== undefined && item !== null && String(item).trim()) : []
    },
    shortJoin(list, limit) {
      const values = this.listValue(list).slice(0, limit || 3).map(item => String(item))
      return values.join('、')
    }
  }
}
</script>

<style scoped>
.ai-domain-page {
  overflow-x: hidden;
}
.domain-link,
.url-link,
.desc-btn,
.summary-btn {
  max-width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: #45494f;
  cursor: pointer;
  text-align: left;
}
.domain-link,
.url-link {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  vertical-align: middle;
}
.desc-btn {
  display: -webkit-box;
  overflow: hidden;
  color: #344054;
  line-height: 1.5;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
}
.summary-btn {
  display: block;
  overflow: hidden;
  color: #344054;
  line-height: 1.5;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.summary-kind {
  display: inline-block;
  margin-right: 6px;
  padding: 0 6px;
  border-radius: var(--r-sm);
  background: #f2f4f7;
  color: #667085;
  font-size: 12px;
}
.domain-link:hover,
.url-link:hover,
.desc-btn:hover,
.summary-btn:hover {
  color: #45494f;
}
.danger-btn {
  color: #f56c6c;
}
.muted-line {
  color: #909399;
  font-size: 12px;
}
.full-desc {
  max-height: 62vh;
  overflow: auto;
  white-space: pre-wrap;
  line-height: 1.7;
  color: #344054;
}
.memory-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-bottom: 10px;
  color: #667085;
  word-break: break-all;
}
.memory-content {
  max-height: 64vh;
  overflow: auto;
  margin: 0;
  padding: 14px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #344054;
  white-space: pre-wrap;
  line-height: 1.6;
}
.file-links {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.file-links a {
  color: #45494f;
}
.spa-evidence-cell {
  min-width: 0;
  color: #344054;
  line-height: 1.5;
}
.spa-tag-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 4px;
}
.spa-evidence-line {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.spa-hint {
  margin-top: 3px;
  color: #b42318;
  font-size: 12px;
}
.mobile-spa-evidence {
  margin-top: 8px;
}
.domain-mobile-list,
.url-mobile-list {
  display: none;
}
@media (max-width: 768px) {
  .domain-query /deep/ .el-form-item,
  .url-query /deep/ .el-form-item {
    display: block;
    margin-right: 0;
  }
  .domain-query /deep/ .el-form-item__content,
  .domain-query /deep/ .el-input,
  .domain-query /deep/ .el-select,
  .url-query /deep/ .el-form-item__content,
  .url-query /deep/ .el-input,
  .url-query /deep/ .el-select {
    width: 100% !important;
  }
  .domain-table,
  .url-table {
    display: none;
  }
  .domain-mobile-list,
  .url-mobile-list {
    display: grid;
    gap: 10px;
  }
  .domain-card,
  .url-card {
    min-width: 0;
    padding: 12px;
    border: 1px solid #e5e9f2;
    border-radius: var(--r-md);
    background: #fff;
  }
  .domain-card-head,
  .domain-card-meta,
  .url-card-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .domain-card-head {
    justify-content: space-between;
  }
  .domain-card-head .domain-link {
    flex: 1 1 auto;
    min-width: 0;
    max-width: calc(100% - 72px);
    font-size: 15px;
    font-weight: 700;
  }
  .domain-card-meta {
    margin-top: 8px;
    color: #667085;
    font-size: 12px;
    line-height: 1.2;
  }
  .domain-card-meta span,
  .url-card-head span {
    max-width: 100%;
    padding: 3px 7px;
    border-radius: 999px;
    background: #f6f7f8;
    word-break: keep-all;
  }
  .domain-card-desc {
    display: -webkit-box;
    width: 100%;
    margin-top: 8px;
    color: #344054;
    font-size: 14px;
    font-weight: 600;
    line-height: 1.55;
    -webkit-line-clamp: 4;
    -webkit-box-orient: vertical;
    white-space: normal;
    word-break: break-word;
  }
  .domain-card-actions {
    display: grid;
    grid-template-columns: 58px repeat(2, minmax(0, 1fr));
    gap: 8px;
    margin-top: 10px;
  }
  .domain-card-actions .el-switch {
    align-self: center;
  }
  .domain-card-actions /deep/ .el-button {
    width: 100%;
    min-width: 0;
    margin-left: 0;
    padding: 7px 6px;
    text-align: center;
  }
  .domain-card-actions /deep/ .el-button span {
    display: inline-block;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    vertical-align: bottom;
    white-space: nowrap;
  }
  .spa-evidence-line {
    white-space: normal;
    word-break: break-word;
  }
  .url-card-main {
    display: block;
    margin: 8px 0;
    white-space: normal;
    word-break: break-all;
  }
  .mobile-summary {
    margin-top: 8px;
    white-space: normal;
    word-break: break-word;
  }
}
</style>
