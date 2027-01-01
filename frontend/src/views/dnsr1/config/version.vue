<template>
  <div class="app-container version-page">
    <div class="version-head">
      <div>
        <div class="eyebrow">DNSR1 VERSION</div>
        <h2>版本迭代</h2>
      </div>
      <el-button type="primary" size="mini" icon="el-icon-refresh" :loading="loading" @click="loadOverview">刷新</el-button>
    </div>

    <div v-loading="loading">
      <div class="hero-grid">
        <div class="hero-item hero-version">
          <span class="hero-label">当前版本</span>
          <strong>{{ program.currentVersion || '-' }}</strong>
          <em>{{ readableStage }}</em>
        </div>
        <div class="hero-item">
          <span class="hero-label">最近更新</span>
          <strong>{{ latestChange.title || '-' }}</strong>
          <em>{{ latestChange.number || '-' }} · {{ latestChange.date || '-' }}</em>
        </div>
        <div class="hero-item">
          <span class="hero-label">构建时间</span>
          <strong>{{ program.buildTime || '-' }}</strong>
          <em>{{ program.project || 'dnsr1-platform' }}</em>
        </div>
        <div class="hero-item">
          <span class="hero-label">自动补库</span>
          <strong>{{ program.autoDatabaseUpgrade ? '已启用' : '未启用' }}</strong>
          <em>数据库会随程序启动自动补齐</em>
        </div>
      </div>

      <el-alert title="请通过宝塔 RustSite 插件升级 RustDNS" type="info" :closable="false" />
      <section v-if="false" class="version-section updater-section">
        <div class="section-title updater-title">
          <div>
            <span>程序更新</span>
            <small>在线更新与本地更新包走同一套完整性校验，应用前不会覆盖当前程序。</small>
          </div>
          <el-tag size="mini" :type="updateStatus.prepared ? 'success' : 'info'">
            {{ updateStatus.prepared ? '更新包已准备' : '等待检查' }}
          </el-tag>
        </div>
        <div class="update-grid">
          <article class="update-card">
            <div class="update-card-icon"><i class="el-icon-cloudy" /></div>
            <div class="update-card-body">
              <strong>在线更新</strong>
              <p>从授权中心查询当前授权可用版本，验证发布签名后下载并校验更新包。</p>
              <div v-if="onlineResult.message" class="update-result">
                {{ onlineResult.message }}
                <b v-if="onlineResult.latest && onlineResult.latest.version">{{ onlineResult.latest.version }}</b>
              </div>
              <div class="update-actions">
                <el-button size="mini" icon="el-icon-search" :loading="updateBusy === 'check'" @click="checkOnline">检查更新</el-button>
                <el-button type="primary" size="mini" icon="el-icon-download" :loading="updateBusy === 'online'" :disabled="onlineResult.available === false" @click="prepareOnline">下载并校验</el-button>
              </div>
            </div>
          </article>
          <article class="update-card">
            <div class="update-card-icon local"><i class="el-icon-folder-opened" /></div>
            <div class="update-card-body">
              <strong>本地更新包</strong>
              <p>适合授权中心暂不可达时使用。只接受官方完整 .tar.gz / .tgz 更新包。</p>
              <el-upload
                ref="localUpdateUpload"
                action="#"
                :auto-upload="false"
                :limit="1"
                accept=".tar.gz,.tgz,application/gzip"
                :on-change="selectLocalFile"
                :on-remove="removeLocalFile"
              >
                <el-button size="mini" icon="el-icon-folder-add">选择更新包</el-button>
              </el-upload>
              <div class="update-actions">
                <el-button type="primary" size="mini" icon="el-icon-upload2" :loading="updateBusy === 'local'" :disabled="!localFile" @click="prepareLocal">上传并校验</el-button>
              </div>
            </div>
          </article>
        </div>
        <div v-if="updateStatus.prepared" class="prepared-bar">
          <div>
            <i class="el-icon-circle-check" />
            <span>已准备 {{ updateStatus.preparedVersion || '-' }}（{{ updateStatus.preparedSource === 'ONLINE' ? '在线包' : '本地包' }}）</span>
            <small>{{ updateStatus.preparedStage || '' }}</small>
          </div>
          <el-button type="primary" size="mini" icon="el-icon-refresh" :loading="updateBusy === 'apply'" @click="applyUpdate">应用更新</el-button>
        </div>
      </section>

      <section class="version-section changelog-section">
        <div class="section-title">
          <span>更新日志</span>
          <el-tag size="mini" type="info">{{ changelog.length }} 条</el-tag>
        </div>
        <div v-if="changelog.length" class="log-list">
          <div v-for="item in changelog" :key="item.number || item.date + item.title" class="log-item">
            <div class="log-meta">
              <el-tag size="mini" effect="dark">{{ item.number || 'LOG' }}</el-tag>
              <span>{{ item.date || '-' }}</span>
              <span v-if="item.version" class="version-token">{{ item.version }}</span>
            </div>
            <div class="log-body">
              <div class="log-title">{{ item.title || '更新记录' }}</div>
              <p>{{ item.summary || '暂无简述' }}</p>
            </div>
            <el-button size="mini" icon="el-icon-document" @click="openLogDetail(item)">详细日志</el-button>
          </div>
        </div>
        <el-empty v-else description="暂无更新日志" />
      </section>

      <section class="version-section">
        <div class="section-title">
          <span>版本信息</span>
          <el-tag size="mini" type="success">{{ database.latestVersion || 'DB' }}</el-tag>
        </div>
        <el-descriptions :column="2" border size="small" class="info-descriptions">
          <el-descriptions-item label="程序版本">{{ program.currentVersion || '-' }}</el-descriptions-item>
          <el-descriptions-item label="程序阶段">{{ program.currentStage || '-' }}</el-descriptions-item>
          <el-descriptions-item label="构建阶段">{{ program.buildStage || '-' }}</el-descriptions-item>
          <el-descriptions-item label="阶段数量">{{ program.stageCount || 0 }}</el-descriptions-item>
          <el-descriptions-item label="数据库版本">{{ database.latestVersion || '-' }}</el-descriptions-item>
          <el-descriptions-item label="数据库状态">{{ dnsr1StatusText(database.latestStatus, 'migration') }}</el-descriptions-item>
          <el-descriptions-item label="日志来源" :span="2">{{ sourceText }}</el-descriptions-item>
        </el-descriptions>
      </section>

      <section class="version-section developer-section">
        <el-collapse>
          <el-collapse-item name="developer">
            <template slot="title">
              <span class="collapse-title">开发者信息与数据库迁移</span>
            </template>
            <el-descriptions :column="2" border size="small" class="info-descriptions developer-info">
              <el-descriptions-item label="JAR SHA256">{{ shortHash(program.jarSha256) }}</el-descriptions-item>
              <el-descriptions-item label="前端 SHA256">{{ shortHash(program.indexSha256) }}</el-descriptions-item>
              <el-descriptions-item label="迁移表">{{ database.historyTable || 'dnsr1_schema_history' }}</el-descriptions-item>
              <el-descriptions-item label="已应用迁移">{{ database.appliedCount || 0 }}</el-descriptions-item>
              <el-descriptions-item label="最新脚本" :span="2">{{ database.latestScript || '-' }}</el-descriptions-item>
            </el-descriptions>
            <el-table :data="migrationHistory" size="small" class="migration-table">
              <el-table-column label="版本" prop="version" width="90">
                <template slot-scope="scope">
                  <el-tag size="mini" :type="scope.row.status === 'APPLIED' ? 'success' : 'warning'">{{ scope.row.version || '-' }}</el-tag>
                </template>
              </el-table-column>
              <el-table-column label="脚本" prop="scriptName" min-width="280" show-overflow-tooltip />
              <el-table-column label="状态" width="100"><template slot-scope="scope">{{ dnsr1StatusText(scope.row.status, 'migration') }}</template></el-table-column>
              <el-table-column label="执行时间" prop="installedAt" width="170" />
              <el-table-column label="耗时(ms)" prop="executionMs" width="100" />
            </el-table>
          </el-collapse-item>
        </el-collapse>
      </section>
    </div>

    <el-dialog
      :title="detailTitle"
      :visible.sync="detailVisible"
      width="780px"
      append-to-body
      class="version-log-dialog"
    >
      <div class="detail-meta">
        <el-tag size="mini" effect="dark">{{ detailRow.number || 'LOG' }}</el-tag>
        <span>{{ detailRow.date || '-' }}</span>
        <span v-if="detailRow.version">{{ detailRow.version }}</span>
      </div>
      <div class="detail-summary">{{ detailRow.summary || detailRow.title || '-' }}</div>
      <pre class="detail-full">{{ detailRow.fullText || detailRow.summary || detailRow.title || '-' }}</pre>
    </el-dialog>

    <el-dialog title="服务器管理员执行" :visible.sync="commandVisible" width="720px" append-to-body>
      <el-alert title="当前程序用户没有被授予自动重启服务器的权限。更新包已校验并准备完成，请复制命令到服务器终端执行。" type="warning" :closable="false" show-icon />
      <el-input v-model="applyCommand" type="textarea" :rows="4" readonly class="command-box" />
    </el-dialog>
  </div>
</template>

<script>
import { isFeatureEnabled } from '@/utils/featureFlags'
import {
  applyPreparedUpdate,
  checkOnlineUpdate,
  getUpdateStatus,
  getVersionOverview,
  prepareLocalUpdate,
  prepareOnlineUpdate
} from '@/api/dnsr1/version'
import { dnsr1StatusText } from '@/utils/dnsr1Status'

export default {
  name: 'Dnsr1VersionIteration',
  data() {
    return {
      loading: false,
      updateBusy: '',
      overview: {},
      updateStatus: {},
      onlineResult: {},
      localFile: null,
      commandVisible: false,
      applyCommand: '',
      detailVisible: false,
      detailRow: {}
    }
  },
  computed: {
    program() {
      return this.overview.program || {}
    },
    database() {
      return this.overview.database || {}
    },
    migrationHistory() {
      return this.overview.migrationHistory || []
    },
    changelog() {
      return this.overview.changelog || []
    },
    latestChange() {
      return this.changelog[0] || {}
    },
    readableStage() {
      const stage = this.program.currentStage || ''
      if (!stage) {
        return '-'
      }
      return stage.replace(/^phase-/, '')
    },
    sourceText() {
      if (this.overview.sourceExists) {
        return this.overview.source || '-'
      }
      return this.overview.sourceMessage || '未找到客户更新日志'
    },
    detailTitle() {
      return this.detailRow.title ? `详细日志：${this.detailRow.title}` : '详细日志'
    }
  },
  created() {
    this.loadOverview()
    if (isFeatureEnabled('legacyUpdater')) this.loadUpdateStatus()
  },
  methods: {
    dnsr1StatusText,
    loadOverview() {
      this.loading = true
      getVersionOverview().then(res => {
        this.overview = res.data || {}
      }).finally(() => {
        this.loading = false
      })
    },
    loadUpdateStatus() {
      if (!isFeatureEnabled('legacyUpdater')) return
      getUpdateStatus().then(res => {
        this.updateStatus = res.data || {}
      })
    },
    checkOnline() {
      this.updateBusy = 'check'
      checkOnlineUpdate().then(res => {
        this.onlineResult = res.data || {}
        if (this.onlineResult.available) {
          this.$message.success('发现可用更新，可以下载并校验。')
        } else {
          this.$message.success(this.onlineResult.message || '当前已是最新版本。')
        }
      }).finally(() => { this.updateBusy = '' })
    },
    prepareOnline() {
      this.updateBusy = 'online'
      prepareOnlineUpdate().then(res => {
        this.updateStatus = res.data || {}
        this.onlineResult = Object.assign({}, this.onlineResult, res.data || {})
        this.$message.success((res.data && res.data.message) || '在线更新包已准备。')
      }).finally(() => { this.updateBusy = '' })
    },
    selectLocalFile(file) {
      this.localFile = file && file.raw ? file.raw : null
    },
    removeLocalFile() {
      this.localFile = null
    },
    prepareLocal() {
      if (!this.localFile) return
      this.updateBusy = 'local'
      prepareLocalUpdate(this.localFile).then(res => {
        this.updateStatus = res.data || {}
        this.$message.success((res.data && res.data.message) || '本地更新包已准备。')
      }).finally(() => { this.updateBusy = '' })
    },
    applyUpdate() {
      this.$confirm('系统会先备份当前程序文件，再应用已校验的更新包。是否继续？', '应用更新', { type: 'warning' }).then(() => {
        this.updateBusy = 'apply'
        return applyPreparedUpdate().then(res => {
          const result = res.data || {}
          this.updateStatus = result
          if (result.requiresAdministrator) {
            this.applyCommand = result.command || ''
            this.commandVisible = true
          } else {
            this.$message.success(result.message || '更新已应用，请稍后刷新。')
          }
        }).finally(() => { this.updateBusy = '' })
      }).catch(() => {})
    },
    openLogDetail(row) {
      this.detailRow = row || {}
      this.detailVisible = true
    },
    shortHash(hash) {
      if (!hash) {
        return '-'
      }
      return hash.length > 18 ? hash.slice(0, 18) + '...' : hash
    }
  }
}
</script>

<style scoped>
.version-page {
  color: #1f2937;
}

.version-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 14px;
}

.version-head h2 {
  margin: 3px 0 0;
  font-size: 22px;
  font-weight: 700;
}

.eyebrow {
  font-size: 12px;
  color: #64748b;
  letter-spacing: 0;
}

.hero-grid {
  display: grid;
  grid-template-columns: 1.25fr 1.25fr 1fr 1fr;
  gap: 10px;
  margin-bottom: 14px;
}

.hero-item {
  min-width: 0;
  padding: 14px;
  border: 1px solid #e5e7eb;
  border-radius: var(--r-md);
  background: #fff;
}

.hero-version {
  border-color: #cdd1d6;
  background: linear-gradient(135deg, #ffffff 0%, #f6f7f8 100%);
}

.hero-label {
  display: block;
  margin-bottom: 8px;
  font-size: 12px;
  color: #64748b;
}

.hero-item strong {
  display: block;
  font-size: 21px;
  line-height: 1.25;
  color: #181b20;
  word-break: break-word;
}

.hero-item em {
  display: block;
  margin-top: 7px;
  font-size: 12px;
  font-style: normal;
  color: #64748b;
  line-height: 1.45;
  word-break: break-word;
}

.version-section {
  margin-top: 14px;
  padding: 14px;
  border: 1px solid #e5e7eb;
  border-radius: var(--r-md);
  background: #fff;
}

.updater-title > div {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 5px;
}

.updater-title small {
  color: #64748b;
  font-size: 12px;
  font-weight: 500;
}

.update-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.update-card {
  display: flex;
  gap: 13px;
  padding: 16px;
  border: 1px solid var(--brand-border);
  border-radius: 12px;
  background: var(--brand-surface);
}

.update-card-icon {
  flex: 0 0 42px;
  width: 42px;
  height: 42px;
  display: grid;
  place-items: center;
  border-radius: 12px;
  color: var(--brand-primary-deep);
  background: var(--brand-primary-soft);
  font-size: 21px;
}

.update-card-icon.local {
  color: var(--brand-accent);
  background: var(--brand-accent-soft);
}

.update-card-body { min-width: 0; flex: 1; }
.update-card-body > strong { color: #172033; font-size: 15px; }
.update-card-body > p { min-height: 42px; margin: 7px 0 11px; color: #64748b; font-size: 12px; line-height: 1.65; }
.update-result { margin-bottom: 10px; color: #475569; font-size: 12px; }
.update-result b { margin-left: 6px; color: var(--brand-primary-deep); }
.update-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 10px; }
.update-card ::v-deep .el-upload-list__item { max-width: 360px; }

.prepared-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  margin-top: 12px;
  padding: 12px 14px;
  border: 1px solid rgba(var(--brand-accent-rgb), .28);
  border-radius: 11px;
  background: var(--brand-accent-soft);
}

.prepared-bar > div { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; color: #24453d; }
.prepared-bar i { color: var(--brand-accent); font-size: 18px; }
.prepared-bar small { color: #64748b; }
.command-box { margin-top: 16px; }

.section-title {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 12px;
  font-size: 15px;
  font-weight: 700;
}

.log-list {
  display: grid;
  gap: 10px;
}

.log-item {
  display: grid;
  grid-template-columns: 170px minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border: 1px solid #e5e7eb;
  border-radius: var(--r-md);
  background: #f6f7f8;
}

.log-meta {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
  color: #64748b;
  font-size: 12px;
}

.version-token {
  color: #45494f;
  font-weight: 700;
}

.log-body {
  min-width: 0;
}

.log-title {
  font-size: 14px;
  font-weight: 700;
  color: #111827;
  line-height: 1.45;
  word-break: break-word;
}

.log-body p {
  margin: 6px 0 0;
  color: #4b5563;
  line-height: 1.6;
  word-break: break-word;
}

.info-descriptions ::v-deep .el-descriptions-item__content {
  word-break: break-word;
}

.developer-section {
  padding: 0;
}

.developer-section ::v-deep .el-collapse {
  border: 0;
}

.developer-section ::v-deep .el-collapse-item__header {
  padding: 0 14px;
  border-bottom: 0;
  border-radius: var(--r-md);
  font-weight: 700;
}

.developer-section ::v-deep .el-collapse-item__wrap {
  border-bottom: 0;
}

.developer-section ::v-deep .el-collapse-item__content {
  padding: 0 14px 14px;
}

.collapse-title {
  color: #334155;
}

.developer-info {
  margin-bottom: 12px;
}

.migration-table {
  width: 100%;
}

.detail-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 10px;
  color: #64748b;
}

.detail-summary {
  padding: 10px 12px;
  margin-bottom: 12px;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #292d33;
  line-height: 1.6;
}

.detail-full {
  max-height: 58vh;
  overflow: auto;
  padding: 12px;
  margin: 0;
  border: 1px solid #e5e7eb;
  border-radius: var(--r-md);
  background: #181b20;
  color: #e5e7eb;
  white-space: pre-wrap;
  word-break: break-word;
  line-height: 1.7;
  font-family: Consolas, Monaco, 'Courier New', monospace;
}

@media (max-width: 1100px) {
  .hero-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .log-item {
    grid-template-columns: 150px minmax(0, 1fr) auto;
  }
}

@media (max-width: 640px) {
  .version-head {
    align-items: flex-start;
    flex-direction: column;
  }

  .hero-grid {
    grid-template-columns: 1fr;
  }

  .update-grid {
    grid-template-columns: 1fr;
  }

  .prepared-bar {
    align-items: flex-start;
    flex-direction: column;
  }

  .version-section {
    padding: 12px;
  }

  .version-head h2 {
    font-size: 20px;
  }

  .hero-item strong {
    font-size: 20px;
  }

  .log-item {
    grid-template-columns: 1fr;
    align-items: stretch;
  }

  .log-meta {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
  }
}
</style>
