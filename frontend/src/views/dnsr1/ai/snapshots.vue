<template>
  <div class="app-container ai-snapshot-page">
    <section v-if="queryParams.id && !loading && snapshotList.length && String(snapshotList[0].id) === String(queryParams.id)">
      <p v-for="ref in snapshotList[0].pauseReferences" :key="ref.snapshotId + '-' + ref.ruleId" style="overflow-wrap:anywhere">
        {{ ref.evidenceType === 'ORIGIN_SNAPSHOT' ? '暂停后回源复核' : '暂停时封存' }} · 任务 #{{ ref.taskId }} · 平台规则 #{{ ref.ruleId }}《{{ ref.ruleName || '历史规则' }}》<br>{{ ref.url }}
      </p>
    </section>
    <el-form :model="queryParams" ref="queryForm" size="small" :inline="true" label-width="84px" class="snapshot-query">
      <el-form-item label="快照ID">
        <el-input v-model="queryParams.id" placeholder="快照ID" clearable style="width: 120px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="解析域名">
        <el-input v-model="queryParams.host" placeholder="域名关键词" clearable style="width: 180px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="URL">
        <el-input v-model="queryParams.targetUrl" placeholder="URL关键词" clearable style="width: 220px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="风控标签">
        <el-select v-model="queryParams.riskLabel" placeholder="全部" clearable style="width: 130px" @change="handleQuery">
          <el-option v-for="item in aiRiskLabelOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item label="文件状态">
        <el-select v-model="queryParams.fileState" placeholder="已留存" disabled style="width: 130px">
          <el-option label="已留存" value="RETAINED" />
        </el-select>
      </el-form-item>
      <el-form-item label="当前解析">
        <el-select v-model="queryParams.resolveStatus" placeholder="全部" clearable style="width: 120px" @change="handleQuery">
          <el-option label="正常" value="NORMAL" />
          <el-option label="暂停" value="PAUSED" />
          <el-option label="删除" value="DELETED" />
          <el-option label="未关联" value="UNASSOCIATED" />
        </el-select>
      </el-form-item>
      <el-form-item label="类型">
        <el-select v-model="queryParams.sourceType" placeholder="全部" clearable style="width: 120px" @change="handleQuery">
          <el-option label="网页" value="WEBPAGE" />
          <el-option label="文本" value="TEXT" />
          <el-option label="图片" value="IMAGE" />
          <el-option label="文档" value="DOCUMENT" />
        </el-select>
      </el-form-item>
      <el-form-item>
        <el-button type="primary" icon="el-icon-search" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" @click="resetQuery">重置</el-button>
      </el-form-item>
    </el-form>

    <div class="snapshot-toolbar">
      <el-button size="small" type="primary" plain icon="el-icon-download" :disabled="!selectedIds.length" @click="exportSelected">导出选中</el-button>
      <el-button size="small" type="danger" plain icon="el-icon-delete" :disabled="!selectedIds.length" @click="deleteSelected">删除选中</el-button>
      <el-button size="small" plain icon="el-icon-monitor" @click="checkRenderEnv">截图环境</el-button>
      <el-radio-group v-model="viewMode" size="mini" @change="handleViewModeChange">
        <el-radio-button label="domain">域名表格</el-radio-button>
        <el-radio-button label="table">明细表格</el-radio-button>
      </el-radio-group>
      <span class="toolbar-hint">已选 {{ selectedIds.length }} 条</span>
    </div>

    <el-table
      v-if="viewMode === 'domain'"
      key="snapshot-domain-table"
      v-loading="loading"
      :data="groupedSnapshotList"
      class="snapshot-domain-table"
      row-key="host"
      :expand-row-keys="expandedSnapshotDomains"
      @expand-change="handleSnapshotDomainExpand"
    >
      <el-table-column type="expand" width="48">
        <template slot-scope="scope">
          <div class="domain-inner-panel" v-loading="domainSnapshotState(scope.row.host).loading">
            <el-table :data="domainSnapshotState(scope.row.host).rows" size="mini" class="inner-table" height="380">
              <el-table-column width="54" align="center">
                <template slot-scope="inner">
                  <el-checkbox :value="isSelected(inner.row.id)" @change="checked => toggleSelection(inner.row, checked)" />
                </template>
              </el-table-column>
              <el-table-column label="预览" width="108" align="center">
                <template slot-scope="inner">
                  <button v-if="hasInlinePreview(inner.row)" type="button" class="table-preview" @click="previewSnapshot(inner.row)">
                    <secure-snapshot-image v-if="previewThumbPath(inner.row)" :snapshot-id="inner.row.id" :resource="previewThumbPath(inner.row)" alt="快照预览" />
                    <span v-else class="preview-mini-html"><i :class="previewMiniIcon(inner.row)"></i><span>{{ previewMiniLabel(inner.row) }}</span></span>
                  </button>
                  <span v-else class="muted-line">无预览</span>
                </template>
              </el-table-column>
              <el-table-column label="快照" width="130" show-overflow-tooltip>
                <template slot-scope="inner">
                  <div>#{{ inner.row.id }}</div>
                  <div class="muted-line">{{ inner.row.snapshotNo || '-' }}</div>
                </template>
              </el-table-column>
              <el-table-column label="URL / 文件" min-width="300" show-overflow-tooltip>
                <template slot-scope="inner">
                  <button v-if="displayUrl(inner.row)" type="button" class="url-link" @click.stop="openUrl(displayUrl(inner.row))">{{ displayUrl(inner.row) }}</button>
                  <div class="muted-line">{{ inner.row.snapshotDescription || inner.row.aiDescription || '-' }}</div>
                </template>
              </el-table-column>
              <el-table-column label="类型" width="100" align="center">
                <template slot-scope="inner">{{ inner.row.sourceType || '-' }}</template>
              </el-table-column>
              <el-table-column label="模式" width="110" align="center">
                <template slot-scope="inner">{{ inner.row.snapshotMode || '-' }}</template>
              </el-table-column>
              <el-table-column label="文件" width="130" align="center">
                <template slot-scope="inner">{{ inner.row.fileCount || 0 }} 个 / {{ formatBytes(inner.row.fileSize || 0) }}</template>
              </el-table-column>
              <el-table-column label="当前解析" width="100" align="center">
                <template slot-scope="inner">
                  <el-tag size="mini" :type="resolveStatusType(inner.row)">{{ inner.row.resolveStatusLabel || '未关联' }}</el-tag>
                </template>
              </el-table-column>
              <el-table-column label="风控" width="90" align="center">
                <template slot-scope="inner">
                  <el-tag size="mini" :type="riskLabelType(inner.row.riskLabel)">{{ inner.row.riskLabel || '-' }}</el-tag>
                </template>
              </el-table-column>
              <el-table-column label="创建时间" prop="createTime" width="150" show-overflow-tooltip />
              <el-table-column label="操作" width="210" align="center">
                <template slot-scope="inner">
                  <el-button size="mini" type="text" icon="el-icon-view" :disabled="!hasInlinePreview(inner.row)" @click="previewSnapshot(inner.row)">预览</el-button>
                  <el-button size="mini" type="text" icon="el-icon-folder-opened" @click="openFiles(inner.row)">文件</el-button>
                  <el-button size="mini" type="text" icon="el-icon-download" @click="exportRows([inner.row.id])">导出</el-button>
                  <el-button size="mini" type="text" icon="el-icon-delete" class="danger-link" @click="deleteRows([inner.row.id])">删除</el-button>
                </template>
              </el-table-column>
            </el-table>
            <el-pagination
              class="inner-pagination"
              small
              background
              layout="total, sizes, prev, pager, next"
              :total="domainSnapshotState(scope.row.host).total"
              :page-size="domainSnapshotState(scope.row.host).pageSize"
              :current-page="domainSnapshotState(scope.row.host).pageNum"
              :page-sizes="[5, 10, 20, 50]"
              @size-change="handleDomainSnapshotSizeChange(scope.row.host, $event)"
              @current-change="handleDomainSnapshotPageChange(scope.row.host, $event)"
            />
          </div>
        </template>
      </el-table-column>
      <el-table-column label="解析域名" min-width="220" show-overflow-tooltip>
        <template slot-scope="scope">
          <button type="button" class="domain-link domain-title" @click="openDomain(domainLatest(scope.row), 'aiTasks')">{{ scope.row.host }}</button>
          <el-tag size="mini" :type="resolveStatusType(scope.row)">{{ scope.row.resolveStatusLabel || '未关联' }}</el-tag>
          <div class="muted-line">最近快照 {{ domainLatest(scope.row).createTime || scope.row.latestTime || '-' }}</div>
        </template>
      </el-table-column>
      <el-table-column label="域名概况" width="250">
        <template slot-scope="scope">
          <div class="domain-stats">
            <el-tag size="mini">快照 {{ scope.row.totalCount || 0 }}</el-tag>
            <el-tag size="mini" type="success">本地 {{ scope.row.localCount }}</el-tag>
            <el-tag v-if="scope.row.riskCount" size="mini" type="danger">风险 {{ scope.row.riskCount }}</el-tag>
          </div>
        </template>
      </el-table-column>
      <el-table-column label="最近URL" min-width="360" show-overflow-tooltip>
        <template slot-scope="scope">
          <button v-if="displayUrl(domainLatest(scope.row))" type="button" class="url-link" @click.stop="openUrl(displayUrl(domainLatest(scope.row)))">
            {{ displayUrl(domainLatest(scope.row)) }}
          </button>
          <div class="muted-line">{{ domainLatest(scope.row).snapshotDescription || domainLatest(scope.row).aiDescription || '-' }}</div>
        </template>
      </el-table-column>
      <el-table-column label="操作" width="240" align="center">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-search" @click="openDomainDetail(scope.row)">明细</el-button>
          <el-button size="mini" type="text" icon="el-icon-view" :disabled="!hasInlinePreview(domainLatest(scope.row))" @click="previewSnapshot(domainLatest(scope.row))">预览</el-button>
          <el-button size="mini" type="text" icon="el-icon-download" @click="exportRows([domainLatest(scope.row).id])">导出最近</el-button>
        </template>
      </el-table-column>
    </el-table>

    <el-table key="snapshot-detail-table" v-else v-loading="loading" :data="snapshotList" class="snapshot-table" @selection-change="handleSelectionChange">
      <el-table-column type="selection" width="48" align="center" />
      <el-table-column label="预览" width="116" align="center">
        <template slot-scope="scope">
          <button v-if="hasInlinePreview(scope.row)" type="button" class="table-preview" @click="previewSnapshot(scope.row)">
            <secure-snapshot-image v-if="previewThumbPath(scope.row)" :snapshot-id="scope.row.id" :resource="previewThumbPath(scope.row)" alt="快照预览" />
            <span v-else class="preview-mini-html"><i :class="previewMiniIcon(scope.row)"></i><span>{{ previewMiniLabel(scope.row) }}</span></span>
          </button>
          <span v-else class="muted-line">无预览</span>
        </template>
      </el-table-column>
      <el-table-column label="快照" width="150" show-overflow-tooltip>
        <template slot-scope="scope">
          <div>#{{ scope.row.id }}</div>
          <div class="muted-line">{{ scope.row.snapshotNo || '-' }}</div>
        </template>
      </el-table-column>
      <el-table-column label="解析域名" min-width="180" show-overflow-tooltip>
        <template slot-scope="scope">
          <el-tag size="mini" :type="resolveStatusType(scope.row)">{{ scope.row.resolveStatusLabel || '未关联' }}</el-tag>
          <el-dropdown v-if="rowHost(scope.row)" trigger="click" @command="handleDomainCommand($event, scope.row)">
            <button type="button" class="domain-link">
              {{ rowHost(scope.row) }}<i class="el-icon-arrow-down el-icon--right" />
            </button>
            <el-dropdown-menu slot="dropdown">
              <el-dropdown-item command="monitorPreview" icon="el-icon-data-line">解析监控</el-dropdown-item>
              <el-dropdown-item command="monitorDomains" icon="el-icon-s-grid">域名列表</el-dropdown-item>
              <el-dropdown-item command="monitorLogs" icon="el-icon-document">访问日志</el-dropdown-item>
              <el-dropdown-item command="aiDomains" icon="el-icon-menu">检测域名</el-dropdown-item>
              <el-dropdown-item command="aiTasks" icon="el-icon-search">检测列表</el-dropdown-item>
            </el-dropdown-menu>
          </el-dropdown>
          <span v-else>-</span>
        </template>
      </el-table-column>
      <el-table-column label="URL" min-width="280" show-overflow-tooltip>
        <template slot-scope="scope">
          <button v-if="displayUrl(scope.row)" type="button" class="url-link" @click.stop="openUrl(displayUrl(scope.row))">
            {{ displayUrl(scope.row) }}
          </button>
          <span v-else>-</span>
        </template>
      </el-table-column>
      <el-table-column label="风控" width="90" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="riskLabelType(scope.row.riskLabel)">{{ scope.row.riskLabel || '-' }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column label="文件" width="150" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="scope.row.fileState === 'RETAINED' ? 'success' : 'info'">
            {{ scope.row.fileState === 'RETAINED' ? '已留存' : '已清理' }}
          </el-tag>
          <div class="muted-line">{{ scope.row.fileCount || 0 }} 个 / {{ formatBytes(scope.row.fileSize || 0) }}</div>
        </template>
      </el-table-column>
      <el-table-column label="类型/状态" width="120" align="center">
        <template slot-scope="scope">
          <div>{{ scope.row.sourceType || '-' }}</div>
          <div class="muted-line">{{ scope.row.snapshotMode || '-' }}</div>
        </template>
      </el-table-column>
      <el-table-column label="创建/过期" width="170" show-overflow-tooltip>
        <template slot-scope="scope">
          <div>{{ scope.row.createTime || '-' }}</div>
          <div class="muted-line">{{ scope.row.expireTime || '-' }}</div>
        </template>
      </el-table-column>
      <el-table-column label="操作" width="220" align="center" :fixed="isMobileTable ? false : 'right'">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-view" :disabled="!hasInlinePreview(scope.row)" @click="previewSnapshot(scope.row)">预览</el-button>
          <el-button size="mini" type="text" icon="el-icon-folder-opened" @click="openFiles(scope.row)">文件</el-button>
          <el-button size="mini" type="text" icon="el-icon-download" @click="exportRows([scope.row.id])">导出</el-button>
          <el-button size="mini" type="text" icon="el-icon-delete" class="danger-link" @click="deleteRows([scope.row.id])">删除</el-button>
        </template>
      </el-table-column>
    </el-table>

    <div v-if="viewMode === 'table'" class="snapshot-mobile-list">
      <div v-for="row in snapshotList" :key="row.id" class="snapshot-card">
        <div class="snapshot-card-head">
          <strong>#{{ row.id }}</strong>
          <el-tag size="mini" :type="resolveStatusType(row)">{{ row.resolveStatusLabel || '未关联' }}</el-tag>
          <el-tag size="mini" :type="riskLabelType(row.riskLabel)">{{ row.riskLabel || '-' }}</el-tag>
        </div>
        <button v-if="rowHost(row)" type="button" class="domain-link" @click="openDomain(row, 'monitorPreview')">{{ rowHost(row) }}</button>
        <button v-if="displayUrl(row)" type="button" class="url-link mobile-url" @click="openUrl(displayUrl(row))">{{ displayUrl(row) }}</button>
        <div class="snapshot-card-meta">
          <span>{{ row.fileState === 'RETAINED' ? '已留存' : '已清理' }}</span>
          <span>{{ row.fileCount || 0 }} 个</span>
          <span>{{ formatBytes(row.fileSize || 0) }}</span>
        </div>
        <div class="snapshot-card-actions">
          <el-button size="mini" :disabled="!hasInlinePreview(row)" @click="previewSnapshot(row)">预览</el-button>
          <el-button size="mini" @click="openFiles(row)">文件</el-button>
          <el-button size="mini" @click="exportRows([row.id])">导出</el-button>
          <el-button size="mini" type="danger" plain @click="deleteRows([row.id])">删除</el-button>
        </div>
      </div>
    </div>

    <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    <el-dialog :title="fileDialogTitle" :visible.sync="fileDialogOpen" width="760px" append-to-body>
      <div class="file-dialog">
        <div v-if="!fileRows.length" class="empty-files">本地文件已清理或未生成</div>
        <div v-for="file in fileRows" :key="file" class="file-row">
          <span>{{ file }}</span>
          <a :href="fileUrl(file)" target="_blank" rel="noopener noreferrer">打开</a>
        </div>
      </div>
    </el-dialog>

    <el-dialog :title="previewTitle" :visible.sync="previewOpen" width="1180px" append-to-body class="snapshot-preview-dialog">
      <div class="snapshot-inline-preview">
        <div class="preview-toolbar">
          <div class="preview-identity">
            <strong>{{ rowHost(previewRow) || '-' }}</strong>
            <span>{{ displayUrl(previewRow) || '-' }}</span>
          </div>
          <div class="preview-links">
            <a v-if="previewHtmlUrl(previewRow)" :href="previewHtmlUrl(previewRow)" target="_blank" rel="noopener noreferrer">新窗口打开HTML</a>
            <a v-if="previewRow.screenshotPath" :href="fileUrl(previewRow.screenshotPath)" target="_blank" rel="noopener noreferrer">打开截图</a>
            <a v-if="previewImageUrl(previewRow)" :href="previewImageUrl(previewRow)" target="_blank" rel="noopener noreferrer">打开图片</a>
            <a v-if="previewTextUrl(previewRow)" :href="previewTextUrl(previewRow)" target="_blank" rel="noopener noreferrer">打开文本</a>
            <a v-if="previewRow.assetManifestPath" :href="fileUrl(previewRow.assetManifestPath)" target="_blank" rel="noopener noreferrer">组件清单</a>
          </div>
        </div>
        <el-tabs v-if="hasInlinePreview(previewRow)" v-model="previewMode" class="preview-tabs">
          <el-tab-pane v-if="previewRow.screenshotPath" label="快照截图" name="screenshot">
            <secure-snapshot-image class="preview-large" :snapshot-id="previewRow.id" :resource="previewRow.screenshotPath" alt="网页截图" />
          </el-tab-pane>
          <el-tab-pane v-if="previewImageUrl(previewRow)" label="图片预览" name="image">
            <secure-snapshot-image class="preview-large preview-image" :snapshot-id="previewRow.id" :resource="previewRow.imagePath" alt="图片快照" />
          </el-tab-pane>
          <el-tab-pane v-if="previewHtmlUrl(previewRow)" label="HTML预览" name="html">
            <div class="preview-frame-wrap">
              <iframe
                class="preview-frame"
                :src="previewHtmlUrl(previewRow)"
                sandbox="allow-scripts allow-forms allow-popups"
                referrerpolicy="no-referrer"
              ></iframe>
            </div>
          </el-tab-pane>
          <el-tab-pane v-if="previewTextUrl(previewRow)" label="文本预览" name="text">
            <div class="preview-frame-wrap">
              <iframe
                class="preview-frame"
                :src="previewTextUrl(previewRow)"
                sandbox=""
                referrerpolicy="no-referrer"
              ></iframe>
            </div>
          </el-tab-pane>
          <el-tab-pane v-if="previewRow.assetManifestPath" label="组件清单" name="assets">
            <div class="asset-preview">
              <a :href="fileUrl(previewRow.assetManifestPath)" target="_blank" rel="noopener noreferrer">新窗口打开组件清单</a>
              <div class="form-tip">组件清单包含当前快照已提取的图片、脚本、iframe、跳转和环境差异证据文件。</div>
            </div>
          </el-tab-pane>
        </el-tabs>
        <div v-else class="preview-empty">暂无可直接预览的截图、图片、HTML、文本或组件清单，可打开文件查看。</div>
        <div class="preview-summary">{{ previewRow.snapshotDescription || previewRow.aiDescription || '-' }}</div>
      </div>
    </el-dialog>

    <el-dialog title="截图渲染环境" :visible.sync="renderEnvOpen" width="760px" append-to-body>
      <div v-loading="renderEnvLoading" class="render-env-dialog">
        <el-alert
          :type="renderEnvStatusType(renderEnv)"
          :title="renderEnvStatusText(renderEnv)"
          :description="renderEnv.message || renderEnv.error || '用于生成网页快照截图和离线HTML证据。'"
          show-icon
          :closable="false"
        />
        <el-descriptions :column="1" size="small" border class="render-env-desc">
          <el-descriptions-item label="Node">{{ renderEnv.nodeVersion || '-' }}</el-descriptions-item>
          <el-descriptions-item label="Playwright">{{ renderEnv.playwrightPackage || '-' }} {{ renderEnv.playwrightVersion || '' }}</el-descriptions-item>
          <el-descriptions-item label="Chromium">{{ renderEnvBrowser(renderEnv) }}</el-descriptions-item>
          <el-descriptions-item label="浏览器目录">{{ renderEnv.browserDir || renderEnv.configuredBrowserDir || '-' }}</el-descriptions-item>
        </el-descriptions>
        <div v-if="renderEnv.installCommand && !(renderEnv.ready || renderEnv.success)" class="render-env-command">
          <div class="command-head">
            <strong>服务器安装命令</strong>
            <el-button size="mini" type="primary" plain icon="el-icon-document-copy" @click="copyRenderInstallCommand">复制</el-button>
          </div>
          <el-input :value="renderEnv.installCommand" type="textarea" readonly :autosize="{ minRows: 2, maxRows: 5 }" />
        </div>
        <div class="render-env-actions">
          <el-button size="small" icon="el-icon-refresh" @click="checkRenderEnv">重新检查</el-button>
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { listAiSnapshot, listAiSnapshotDomain, deleteAiSnapshot, getAiSnapshotRenderEnv } from '@/api/dnsr1/ai'
import { optionType, aiRiskLabelOptions } from '../components/options'
import SecureSnapshotImage from '@/components/SecureSnapshotImage'

export default {
  name: 'Dnsr1AiSnapshots',
  components: { SecureSnapshotImage },
  data() {
    return {
      loading: false,
      total: 0,
      snapshotList: [],
      snapshotDomainList: [],
      selectedIds: [],
      viewMode: 'domain',
      aiRiskLabelOptions,
      queryParams: {
        pageNum: 1,
        pageSize: 10,
        id: undefined,
        host: undefined,
        targetUrl: undefined,
        riskLabel: undefined,
        fileState: 'RETAINED',
        sourceType: undefined,
        resolveStatus: undefined
      },
      fileDialogOpen: false,
      fileDialogTitle: '',
      fileRows: [],
      previewOpen: false,
      previewTitle: '',
      previewRow: {},
      previewMode: 'screenshot',
      renderEnvOpen: false,
      renderEnvLoading: false,
      renderEnv: {},
      domainSnapshots: {},
      expandedSnapshotDomains: []
    }
  },
  computed: {
    isMobileTable() {
      return this.$store.state.app.device === 'mobile' || (typeof window !== 'undefined' && window.innerWidth <= 768)
    },
    groupedSnapshotList() {
      return this.snapshotDomainList || []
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
    getList() {
      this.loading = true
      const request = this.viewMode === 'domain' ? listAiSnapshotDomain : listAiSnapshot
      request(this.queryParams).then(response => {
        if (this.viewMode === 'domain') {
          this.snapshotDomainList = response.rows || []
          this.snapshotList = []
        } else {
          this.snapshotList = response.rows || []
          this.snapshotDomainList = []
        }
        this.total = response.total || 0
        this.domainSnapshots = {}
        this.expandedSnapshotDomains = []
      }).finally(() => {
        this.loading = false
      })
    },
    handleViewModeChange() {
      this.queryParams.pageNum = 1
      this.selectedIds = []
      this.getList()
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.queryParams = {
        pageNum: 1,
        pageSize: 10,
        id: undefined,
        host: undefined,
        targetUrl: undefined,
        riskLabel: undefined,
        fileState: 'RETAINED',
        sourceType: undefined,
        resolveStatus: undefined
      }
      this.getList()
    },
    applyRouteQuery(query) {
      this.queryParams.id = query.id || query.snapshotId || undefined
      this.queryParams.host = query.host || undefined
      this.queryParams.targetUrl = query.url || undefined
      this.queryParams.riskLabel = query.riskLabel || undefined
      if (this.queryParams.id) {
        this.viewMode = 'table'
        this.queryParams.sourceType = undefined
        this.queryParams.resolveStatus = undefined
      }
    },
    handleSelectionChange(selection) {
      this.selectedIds = selection.map(item => item.id)
    },
    isSelected(id) {
      return this.selectedIds.includes(id)
    },
    toggleSelection(row, checked) {
      const id = row && row.id
      if (!id) return
      if (checked && !this.selectedIds.includes(id)) {
        this.selectedIds = this.selectedIds.concat(id)
      } else if (!checked) {
        this.selectedIds = this.selectedIds.filter(item => item !== id)
      }
    },
    riskLabelType(value) {
      return optionType(aiRiskLabelOptions, value)
    },
    resolveStatusType(row) {
      return { NORMAL: 'success', PAUSED: 'warning', DELETED: 'danger', UNASSOCIATED: 'info' }[row.resolveStatus] || 'info'
    },
    rowHost(row) {
      return this.primaryHost(row.host || row.domainName || row.fqdn || '')
    },
    primaryHost(value) {
      const text = String(value || '').trim()
      if (!text) return ''
      return text.split(/[,，\s]+/).filter(Boolean)[0] || text
    },
    displayUrl(row) {
      const target = String(row.openUrl || row.finalUrl || row.targetUrl || '').trim()
      const host = this.rowHost(row)
      if (/^https?:\/\//i.test(target)) return target
      if (/^\/\//.test(target)) return window.location.protocol + target
      if (target && target.charAt(0) === '/' && host) return 'http://' + host + target
      return target || (host ? 'http://' + host : '')
    },
    handleDomainCommand(command, row) {
      this.openDomain(row, command)
    },
    openDomain(row, command) {
      const host = this.rowHost(row)
      if (!host) return
      const map = {
        monitorPreview: { path: '/resolve-monitor-report/preview', query: { view: 'preview', host } },
        monitorDomains: { path: '/resolve-monitor-report/domains', query: { view: 'domains', keyword: host } },
        monitorLogs: { path: '/resolve-monitor-report/access-logs', query: { view: 'accessLogs', host } },
        aiDomains: { path: '/ai-detection/domains', query: { host } },
        aiTasks: { path: '/ai-detection/tasks', query: { fqdn: host } }
      }
      this.$router.push(map[command] || map.monitorPreview)
    },
    openUrl(url) {
      if (url) window.open(url, '_blank', 'noopener,noreferrer')
    },
    openFiles(row) {
      this.fileDialogTitle = '快照文件 #' + row.id
      this.fileRows = Array.isArray(row.filePaths) ? row.filePaths : []
      this.fileDialogOpen = true
    },
    previewSnapshot(row) {
      this.previewRow = row || {}
      this.previewTitle = '快照预览 #' + (row && row.id ? row.id : '')
      this.previewMode = this.defaultPreviewMode(row)
      this.previewOpen = true
    },
    defaultPreviewMode(row) {
      if (!row) return 'assets'
      if (row.screenshotPath) return 'screenshot'
      if (row.imagePath) return 'image'
      if (row.htmlPath) return 'html'
      if (row.textPath) return 'text'
      if (row.assetManifestPath) return 'assets'
      return 'assets'
    },
    hasInlinePreview(row) {
      return !!(row && (row.screenshotPath || row.imagePath || row.htmlPath || row.textPath || row.assetManifestPath))
    },
    previewHtmlUrl(row) {
      return row && row.htmlPath ? this.fileUrl(row.htmlPath) : ''
    },
    previewImageUrl(row) {
      return row && row.imagePath ? this.fileUrl(row.imagePath) : ''
    },
    previewTextUrl(row) {
      return row && row.textPath ? this.fileUrl(row.textPath) : ''
    },
    previewThumbPath(row) {
      return row ? (row.screenshotPath || row.imagePath || '') : ''
    },
    previewMiniLabel(row) {
      if (!row) return 'FILE'
      if (row.htmlPath) return 'HTML'
      if (row.textPath) return 'TXT'
      if (row.assetManifestPath) return 'JSON'
      return 'FILE'
    },
    previewMiniIcon(row) {
      if (!row) return 'el-icon-document'
      if (row.htmlPath) return 'el-icon-monitor'
      if (row.textPath) return 'el-icon-document'
      if (row.assetManifestPath) return 'el-icon-tickets'
      return 'el-icon-folder-opened'
    },
    fileUrl(url) {
      if (!url) return ''
      if (/^https?:\/\//i.test(url)) return url
      return process.env.VUE_APP_BASE_API + url
    },
    exportSelected() {
      this.exportRows(this.selectedIds)
    },
    domainSnapshotState(host) {
      const key = host || '未识别域名'
      if (!this.domainSnapshots[key]) {
        this.$set(this.domainSnapshots, key, {
          loading: false,
          loaded: false,
          rows: [],
          total: 0,
          pageNum: 1,
          pageSize: 10
        })
      }
      return this.domainSnapshots[key]
    },
    handleSnapshotDomainExpand(row, expandedRows) {
      const expanded = (expandedRows || []).some(item => item.host === row.host)
      this.expandedSnapshotDomains = expanded && row.host ? [row.host] : []
      if (expanded) {
        const state = this.domainSnapshotState(row.host)
        if (!state.loaded) this.loadDomainSnapshots(row.host)
      }
    },
    loadDomainSnapshots(host) {
      const state = this.domainSnapshotState(host)
      state.loading = true
      const params = Object.assign({}, this.queryParams, {
        pageNum: state.pageNum,
        pageSize: state.pageSize,
        host
      })
      listAiSnapshot(params).then(response => {
        state.rows = response.rows || []
        state.total = response.total || 0
        state.loaded = true
      }).finally(() => {
        state.loading = false
      })
    },
    handleDomainSnapshotSizeChange(host, size) {
      const state = this.domainSnapshotState(host)
      state.pageSize = size
      state.pageNum = 1
      this.loadDomainSnapshots(host)
    },
    handleDomainSnapshotPageChange(host, page) {
      const state = this.domainSnapshotState(host)
      state.pageNum = page
      this.loadDomainSnapshots(host)
    },
    openDomainDetail(group) {
      if (!group || !group.host) return
      this.queryParams.host = group.host
      this.queryParams.pageNum = 1
      this.viewMode = 'table'
      this.getList()
    },
    domainLatest(group) {
      if (group && group.latest) return group.latest
      const host = group && group.host ? group.host : ''
      return { host, createTime: group && group.latestTime }
    },
    exportRows(ids) {
      const list = (ids || []).filter(Boolean)
      if (!list.length) return
      this.$download.zip('/dnsr1/ai/admin/snapshots/export?ids=' + list.join(','), 'dnsr1-ai-snapshots.zip')
    },
    deleteSelected() {
      this.deleteRows(this.selectedIds)
    },
    deleteRows(ids) {
      const list = (ids || []).filter(Boolean)
      if (!list.length) return
      this.$modal.confirm('确认删除选中的快照和本地文件吗？').then(() => {
        return deleteAiSnapshot(list.join(','))
      }).then(() => {
        this.$modal.msgSuccess('删除成功')
        this.selectedIds = []
        this.getList()
      }).catch(() => {})
    },
    checkRenderEnv() {
      this.renderEnvOpen = true
      this.renderEnvLoading = true
      getAiSnapshotRenderEnv().then(response => {
        this.renderEnv = response.data || {}
      }).finally(() => {
        this.renderEnvLoading = false
      })
    },
    renderEnvStatusType(env) {
      if (env && (env.ready || env.success || env.status === 'READY')) return 'success'
      if (env && env.status === 'LAUNCH_FAILED') return 'warning'
      return 'error'
    },
    renderEnvStatusText(env) {
      if (env && (env.ready || env.success || env.status === 'READY')) return '截图渲染环境正常'
      if (env && env.status === 'MISSING_BROWSER') return '未检测到可用 Chromium'
      if (env && env.status === 'LAUNCH_FAILED') return 'Chromium 启动失败'
      if (env && env.status === 'UNAVAILABLE') return 'Playwright 组件缺失'
      return '截图渲染环境未就绪'
    },
    renderEnvBrowser(env) {
      const browser = (env && env.browser) || {}
      if (browser.executablePath) return (browser.source || 'chromium') + '：' + browser.executablePath
      return browser.expectedPath ? '未安装，预期位置：' + browser.expectedPath : '-'
    },
    copyRenderInstallCommand() {
      const command = this.renderEnv && this.renderEnv.installCommand
      if (!command) return
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(command).then(() => {
          this.$modal.msgSuccess('已复制安装命令')
        }).catch(() => {
          this.$modal.msgWarning('复制失败，请手动选择命令')
        })
      } else {
        this.$modal.msgWarning('当前浏览器不支持自动复制，请手动选择命令')
      }
    },
    formatBytes(value) {
      const size = Number(value || 0)
      if (size >= 1024 * 1024 * 1024) return (size / 1024 / 1024 / 1024).toFixed(2) + ' GB'
      if (size >= 1024 * 1024) return (size / 1024 / 1024).toFixed(2) + ' MB'
      if (size >= 1024) return (size / 1024).toFixed(2) + ' KB'
      return size + ' B'
    }
  }
}
</script>

<style scoped>
.snapshot-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin: 8px 0 12px;
}
.toolbar-hint,
.muted-line {
  color: #909399;
  font-size: 12px;
}
.domain-link,
.url-link {
  max-width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: #45494f;
  cursor: pointer;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
  vertical-align: middle;
}
.domain-link:hover,
.url-link:hover {
  color: #45494f;
}
.danger-link {
  color: #f56c6c;
}
.domain-inner-panel {
  padding: 12px 18px;
  background: #f6f7f8;
}
.inner-table {
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
}
.inner-pagination {
  margin-top: 10px;
  text-align: right;
}
.snapshot-domain-list {
  display: grid;
  gap: 12px;
}
.snapshot-domain-group {
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.snapshot-domain-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 14px;
  border-bottom: 1px solid #eef2f7;
}
.domain-title {
  display: block;
  max-width: 560px;
  font-weight: 700;
}
.domain-stats {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
}
.snapshot-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: 12px;
  padding: 12px;
}
.snapshot-tile {
  min-width: 0;
  border: 1px solid #edf1f7;
  border-radius: var(--r-md);
  background: #f6f7f8;
  padding: 10px;
}
.tile-check,
.tile-meta,
.tile-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.tile-check {
  justify-content: space-between;
  margin-bottom: 8px;
}
.snapshot-preview,
.table-preview {
  display: block;
  width: 100%;
  padding: 0;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #f6f7f8;
  cursor: pointer;
  overflow: hidden;
}
.snapshot-preview {
  aspect-ratio: 16 / 10;
}
.snapshot-preview img,
.table-preview img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}
.table-preview {
  width: 88px;
  height: 56px;
  margin: 0 auto;
}
.preview-mini-html {
  display: grid;
  place-items: center;
  height: 100%;
  color: #45494f;
  font-size: 12px;
  font-weight: 700;
}
.preview-mini-html i {
  margin-bottom: 2px;
  font-size: 16px;
}
.preview-mini-html span {
  line-height: 1;
}
.empty-preview {
  display: grid;
  place-items: center;
  color: #98a2b3;
  font-size: 13px;
}
.tile-url {
  display: block;
  margin: 8px 0 6px;
}
.tile-meta {
  color: #667085;
  font-size: 12px;
}
.tile-actions {
  margin-top: 8px;
}
.snapshot-preview-dialog /deep/ .el-dialog {
  max-width: calc(100vw - 32px);
}
.snapshot-inline-preview {
  display: grid;
  gap: 12px;
}
.preview-tabs /deep/ .el-tabs__content {
  overflow: visible;
}
.preview-toolbar {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding-bottom: 10px;
  border-bottom: 1px solid #eef2f7;
}
.preview-identity {
  min-width: 0;
  color: #344054;
  line-height: 1.6;
}
.preview-identity span {
  display: block;
  max-width: 760px;
  overflow: hidden;
  color: #667085;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.preview-large {
  width: 100%;
  max-height: 68vh;
  object-fit: contain;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #f6f7f8;
  min-height: 360px;
}
.preview-links {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
.preview-links a {
  color: #45494f;
}
.preview-frame-wrap {
  height: 68vh;
  min-height: 420px;
  overflow: hidden;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.preview-frame {
  width: 100%;
  height: 100%;
  border: 0;
  background: #fff;
}
.asset-preview {
  min-height: 180px;
  padding: 18px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #f6f7f8;
}
.asset-preview a {
  color: #45494f;
  font-weight: 700;
}
.form-tip {
  margin-top: 8px;
  color: #667085;
  font-size: 12px;
  line-height: 1.6;
}
.preview-empty {
  display: grid;
  min-height: 280px;
  place-items: center;
  border: 1px dashed #d7dde8;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #98a2b3;
}
.preview-summary {
  color: #667085;
  line-height: 1.6;
  word-break: break-word;
}
.file-dialog {
  max-height: 60vh;
  overflow: auto;
}
.file-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid #eef2f7;
}
.file-row span {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: #344054;
}
.file-row a {
  flex: 0 0 auto;
  color: #45494f;
}
.empty-files {
  padding: 28px 0;
  text-align: center;
  color: #98a2b3;
}
.render-env-dialog {
  min-height: 180px;
}
.render-env-desc {
  margin-top: 14px;
}
.render-env-command {
  margin-top: 14px;
}
.command-head,
.render-env-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 8px;
}
.render-env-command /deep/ textarea {
  font-family: Menlo, Monaco, Consolas, "Courier New", monospace;
  color: #344054;
}
.render-env-actions {
  justify-content: flex-end;
  margin-top: 14px;
  margin-bottom: 0;
}
.snapshot-mobile-list {
  display: none;
}
@media (max-width: 768px) {
  .ai-snapshot-page {
    padding: 10px;
    overflow-x: hidden;
  }
  .snapshot-query /deep/ .el-form-item {
    display: block;
    margin-right: 0;
  }
  .snapshot-query /deep/ .el-form-item__content,
  .snapshot-query /deep/ .el-input,
  .snapshot-query /deep/ .el-select {
    width: 100% !important;
  }
  .snapshot-table {
    display: none;
  }
  .snapshot-domain-table /deep/ .el-table__body-wrapper,
  .snapshot-domain-table /deep/ .el-table__header-wrapper {
    overflow-x: auto;
  }
  .snapshot-domain-table /deep/ .el-table__header,
  .snapshot-domain-table /deep/ .el-table__body {
    min-width: 900px;
  }
  .domain-inner-panel {
    padding: 8px;
    overflow-x: auto;
  }
  .inner-table {
    min-width: 980px;
  }
  .inner-pagination {
    min-width: 980px;
    text-align: left;
  }
  .snapshot-domain-head,
  .preview-toolbar {
    display: block;
  }
  .domain-stats {
    justify-content: flex-start;
    margin-top: 8px;
  }
  .snapshot-grid {
    grid-template-columns: 1fr;
  }
  .snapshot-preview-dialog /deep/ .el-dialog {
    width: calc(100vw - 20px) !important;
    max-width: calc(100vw - 20px);
    margin-top: 5vh !important;
  }
  .preview-identity span {
    white-space: normal;
    word-break: break-all;
  }
  .preview-links {
    margin-top: 8px;
  }
  .preview-frame-wrap {
    height: 58vh;
    min-height: 340px;
  }
  .snapshot-mobile-list {
    display: grid;
    gap: 10px;
  }
  .snapshot-card {
    padding: 12px;
    border: 1px solid #e5e9f2;
    border-radius: var(--r-md);
    background: #fff;
  }
  .snapshot-card-head,
  .snapshot-card-meta,
  .snapshot-card-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }
  .snapshot-card-head {
    justify-content: space-between;
  }
  .snapshot-card-meta {
    flex-wrap: wrap;
    color: #667085;
    font-size: 12px;
  }
  .mobile-url {
    display: block;
    margin: 6px 0;
  }
}
</style>
