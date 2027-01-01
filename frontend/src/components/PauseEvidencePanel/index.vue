<template>
  <div v-loading="loading" class="pause-evidence-panel">
    <section class="evidence-section">
      <div class="evidence-section-title">系统处置说明</div>
      <div class="evidence-domain">{{ evidence.fqdn || fallback.fqdn || '-' }}</div>
      <div class="evidence-reason">{{ evidence.pauseReason || fallback.pauseReason || '暂无暂停原因' }}</div>
    </section>

    <el-alert
      v-if="error"
      title="证据详情暂时无法读取"
      :description="error"
      type="warning"
      :closable="false"
      show-icon
    />
    <el-alert
      v-else-if="!loading"
      :title="evidence.conclusionLabel || '证据状态待确认'"
      :description="evidence.evidenceBoundary || '平台会明确区分规则线索与已封存原始证据。'"
      :type="evidence.pauseEligible ? 'success' : evidence.adjudicationState === 'REVOKED' ? 'info' : 'warning'"
      :closable="false"
      show-icon
    />

    <section v-if="evidence.evidenceAssessment" class="evidence-section evidence-grid-section">
      <div class="evidence-section-title">暂停依据核验</div>
      <div class="evidence-reason">{{ evidence.evidenceAssessment }}</div>
      <p v-if="evidence.pauseEligible">{{ evidence.verifiedFinding }}</p>
      <p v-if="evidence.pauseEligible" class="break-all">{{ evidence.verifiedPageUrl }} · {{ evidence.verifiedCaptureTime }}</p>
    </section>

    <section v-if="ruleEvidence" class="evidence-section evidence-grid-section">
      <div class="evidence-section-title">{{ evidence.pauseEligible ? '已核实的暂停依据' : '风险线索与历史命中' }}</div>
      <dl class="evidence-grid">
        <div><dt>规则</dt><dd>{{ ruleEvidence.title || ruleEvidence.ruleCode || '-' }}</dd></div>
        <div><dt>命中内容</dt><dd>{{ ruleEvidence.matchText || '-' }}</dd></div>
        <div class="span-full"><dt>证据 URL</dt><dd class="break-all">{{ ruleEvidence.targetUrl || '-' }}</dd></div>
        <div class="span-full"><dt>上下文</dt><dd>{{ ruleEvidence.matchDetail || '未留存具体上下文' }}</dd></div>
      </dl>
    </section>

    <section v-if="bundles.length" class="evidence-section">
      <div class="evidence-section-title">{{ evidence.pauseEligible ? '与问题对应的现场截图' : '留存快照（不能单独证明违规）' }}</div>
      <div v-for="bundle in bundles" :key="bundle.id || bundle.evidenceNo" class="evidence-bundle">
        <div class="bundle-head">
          <div>
            <strong>{{ bundle.title || evidenceTypeText(bundle.evidenceType) }}</strong>
            <div class="bundle-no">{{ bundle.evidenceNo || '-' }}</div>
            <router-link v-if="bundle.snapshotId" :to="{ path: '/ai-detection/snapshots', query: { id: String(bundle.snapshotId) } }">查看快照 #{{ bundle.snapshotId }} 明细</router-link>
            <div v-for="fact in (evidence.pauseFindings || []).filter(item => String(item.snapshotId) === String(bundle.snapshotId))" :key="fact.ruleId + fact.url" class="evidence-reason">
              {{ fact.url }} · 平台规则 #{{ fact.ruleId }}《{{ fact.ruleName }}》<br>{{ fact.observation }}
            </div>
          </div>
          <el-tag :type="bundle.sealStatus === 'READY' ? 'success' : 'warning'" size="mini">
            {{ bundle.sealStatus === 'READY' ? '原件完整性校验完成' : '未封存' }}
          </el-tag>
        </div>
        <dl class="evidence-grid compact">
          <div><dt>原件校验</dt><dd>{{ strengthText(bundle.evidenceStrength) }}</dd></div>
          <div><dt>采集方式</dt><dd>{{ sourceText(bundle.evidenceSource) }}</dd></div>
          <div><dt>封存时间</dt><dd>{{ bundle.sealedTime || '-' }}</dd></div>
          <div><dt>快照编号</dt><dd>{{ bundle.snapshotId || '-' }}</dd></div>
          <div class="span-full"><dt>清单 SHA-256</dt><dd class="hash-value">{{ bundle.evidenceSha256 || '-' }}</dd></div>
        </dl>
        <div class="screenshot-tools">
          <el-button v-if="mobileScreenshot(bundle)" type="text" size="small" :disabled="!previewUrls[bundle.id]" @click="loadScreenshot(bundle, mobileScreenshot(bundle), '手机现场')">手机现场</el-button>
          <el-button type="text" size="small" :disabled="!previewUrls[bundle.id]" @click="loadScreenshot(bundle, bundle.screenshotUrl, '桌面现场')">桌面现场</el-button>
          <el-button type="text" size="small" :disabled="!previewUrls[bundle.id]" @click="openScreenshot($event)">放大原图</el-button>
        </div>
        <div class="screenshot-note">当前：{{ selectedScenes[bundle.id] || '桌面现场' }}；原图可继续缩放</div>
        <el-image
          v-if="bundle.screenshotUrl"
          class="evidence-screenshot"
          :src="previewUrls[bundle.id]"
          :preview-src-list="previewUrls[bundle.id] ? [previewUrls[bundle.id]] : []"
          fit="contain"
          lazy
        />
        <el-collapse v-if="artifacts(bundle).length" class="artifact-collapse">
          <el-collapse-item :title="'原始文件与校验值（' + artifacts(bundle).length + '）'">
            <div v-for="artifact in artifacts(bundle)" :key="artifact.path" class="artifact-row">
              <div class="artifact-main">
                <span class="artifact-kind">{{ artifact.kind || 'FILE' }}</span>
                <a :href="fileUrl(artifact.path)" target="_blank" rel="noopener noreferrer" class="artifact-path">
                  {{ artifact.relativePath || artifact.path }}
                </a>
              </div>
              <div class="artifact-meta">{{ formatBytes(artifact.bytes) }} · SHA-256 {{ artifact.sha256 || '-' }}</div>
            </div>
          </el-collapse-item>
        </el-collapse>
      </div>
    </section>

    <div v-if="!loading && !bundles.length" class="legacy-note">
      该记录没有新版逐文件哈希证据包。历史规则文字只能作为线索，不能替代页面、脚本、截图及校验值。
    </div>
  </div>
</template>

<script>
import request from '@/utils/request'
export default {
  name: 'PauseEvidencePanel',
  props: {
    evidence: { type: Object, default: () => ({}) },
    fallback: { type: Object, default: () => ({}) },
    loading: { type: Boolean, default: false },
    error: { type: String, default: '' }
  },
  data() { return { previewUrls: {}, selectedScenes: {} } },
  watch: { bundles: { immediate: true, handler(bundles) { (bundles || []).forEach(bundle => { if (bundle.id && bundle.screenshotUrl && !this.previewUrls[bundle.id]) this.loadScreenshot(bundle, bundle.screenshotUrl, '桌面现场') }) } } },
  beforeDestroy() { Object.values(this.previewUrls).forEach(url => URL.revokeObjectURL(url)) },
  computed: {
    sealReady() {
      return this.evidence && this.evidence.sealState === 'SEALED'
    },
    ruleEvidence() {
      return (this.evidence && this.evidence.ruleEvidence) || null
    },
    bundles() {
      return (this.evidence && this.evidence.evidenceBundles) || []
    }
  },
  methods: {
    mobileScreenshot(bundle) {
      const image = this.artifacts(bundle).find(item => /(?:controlled-render|origin-direct-render)-client-mobile\.png$/.test(item.path || ''))
      return (image && image.path) || ''
    },
    loadScreenshot(bundle, resource, label) {
      if (!bundle.id || !resource) return
      return request({ url: '/dnsr1/risk/admin/pause-evidence/artifacts/' + bundle.id, method: 'get', params: { resource }, responseType: 'blob', hideErrorMessage: true }).then(blob => {
        const previous = this.previewUrls[bundle.id]
        this.$set(this.previewUrls, bundle.id, URL.createObjectURL(blob))
        this.$set(this.selectedScenes, bundle.id, label)
        if (previous) URL.revokeObjectURL(previous)
      }).catch(() => this.$message.warning('截图暂时无法读取，请使用已留存的原图复核'))
    },
    openScreenshot(event) {
      const image = event.currentTarget.closest('.evidence-bundle').querySelector('.evidence-screenshot img')
      if (image) image.click()
    },
    artifacts(bundle) {
      return (bundle && bundle.payload && bundle.payload.artifacts) || []
    },
    fileUrl(path) {
      if (!path) return ''
      if (/^https?:\/\//i.test(path)) return path
      return (process.env.VUE_APP_BASE_API || '') + path
    },
    evidenceTypeText(type) {
      return type === 'ORIGIN_SNAPSHOT' ? '暂停后源站直连核验' : '暂停前原始文件封存包（完整性校验）'
    },
    strengthText(value) {
      const map = { STRONG: '原件完整性（非违规结论）', SUPPLEMENTAL: '事后补充核验', WEAK: '弱线索', LEGACY: '历史未封存' }
      return map[value] || value || '-'
    },
    sourceText(value) {
      const map = { PRE_PAUSE_SNAPSHOT: '暂停前公网快照', POST_PAUSE_ORIGIN_DIRECT: '暂停后源 IP + 原 Host' }
      return map[value] || value || '-'
    },
    formatBytes(value) {
      const bytes = Number(value || 0)
      if (bytes < 1024) return bytes + ' B'
      if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB'
      return (bytes / 1024 / 1024).toFixed(1) + ' MB'
    }
  }
}
</script>

<style scoped>
.screenshot-tools { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 8px; }
.screenshot-note { color: #606266; font-size: 12px; }
.pause-evidence-panel { min-height: 160px; color: #303133; }
.evidence-section { margin-bottom: 18px; }
.evidence-section-title { margin-bottom: 10px; font-size: 14px; font-weight: 700; color: #172033; }
.evidence-domain { margin-bottom: 10px; font-size: 16px; font-weight: 700; word-break: break-all; }
.evidence-reason { padding: 14px 16px; border: 1px solid #e5e9f0; border-radius: var(--r-md); background: #f6f7f8; line-height: 1.75; white-space: pre-wrap; word-break: break-word; }
.evidence-grid-section { margin-top: 18px; }
.evidence-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px 18px; margin: 0; }
.evidence-grid.compact { margin-top: 12px; }
.evidence-grid div { min-width: 0; }
.evidence-grid .span-full { grid-column: 1 / -1; }
.evidence-grid dt { margin-bottom: 4px; color: #909399; font-size: 12px; }
.evidence-grid dd { margin: 0; line-height: 1.6; word-break: break-word; }
.break-all, .hash-value { word-break: break-all; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; }
.evidence-bundle { margin-top: 12px; padding: 16px; border: 1px solid #dfe6ee; border-radius: 10px; background: #fff; }
.bundle-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
.bundle-no { margin-top: 4px; color: #909399; font-size: 12px; }
.evidence-screenshot { display: block; width: 100%; max-height: 360px; margin-top: 14px; border: 1px solid #e5e9f0; border-radius: var(--r-md); background: #f6f7f8; }
.artifact-collapse { margin-top: 12px; }
.artifact-row { padding: 10px 0; border-bottom: 1px solid #eef1f5; }
.artifact-row:last-child { border-bottom: 0; }
.artifact-main { display: flex; align-items: center; gap: 8px; min-width: 0; }
.artifact-kind { flex: 0 0 auto; color: #606266; font-size: 11px; }
.artifact-path { overflow: hidden; color: #138a72; text-overflow: ellipsis; white-space: nowrap; }
.artifact-meta { margin-top: 5px; color: #909399; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 11px; line-height: 1.5; word-break: break-all; }
.legacy-note { padding: 14px 16px; border: 1px solid #f2d7a6; border-radius: var(--r-md); background: #fff8e8; color: #8a5a10; line-height: 1.7; }
@media (max-width: 640px) {
  .evidence-grid { grid-template-columns: 1fr; }
  .evidence-grid .span-full { grid-column: auto; }
  .evidence-bundle { padding: 13px; }
  .bundle-head { align-items: stretch; flex-direction: column; }
  .artifact-main { align-items: flex-start; flex-direction: column; }
  .artifact-path { width: 100%; white-space: normal; word-break: break-all; }
}
</style>
