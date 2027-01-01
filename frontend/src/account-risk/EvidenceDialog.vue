<template>
  <el-dialog title="解析留存证据" :visible="visible" @close="$emit('close')" width="820px" append-to-body custom-class="risk-dialog">
    <div v-loading="loading" class="account-evidence">
      <el-alert v-if="error" :title="error" type="error" :closable="false" show-icon />
      <template v-else-if="!loading">
        <h3>{{ clean(evidence.fqdn) || '解析 #' + recordId }}</h3>
        <p class="evidence-reason">{{ clean(evidence.pauseReason) || '暂无暂停原因' }}</p>
        <el-alert :title="clean(evidence.conclusionLabel) || '证据状态待确认'" :description="clean(evidence.evidenceBoundary) || '规则线索和已封存原始证据分别展示。'" :type="evidence.sealState === 'SEALED' ? 'success' : 'warning'" :closable="false" show-icon />
        <div v-if="evidence.ruleEvidence" class="evidence-rule"><strong>{{ clean(evidence.ruleEvidence.title || evidence.ruleEvidence.ruleCode) }}</strong><p>{{ clean(evidence.ruleEvidence.matchDetail || evidence.ruleEvidence.matchText) }}</p></div>
        <article v-for="bundle in bundles" :key="bundle.id" class="evidence-bundle-card"><div class="reason-top"><strong>{{ bundle.evidenceSource === 'POST_PAUSE_ORIGIN_DIRECT' ? '暂停后源站核验' : '留存页面证据' }}</strong><el-tag :type="bundle.sealStatus === 'READY' ? 'success' : 'warning'" size="mini">{{ bundle.sealStatus === 'READY' ? '已校验封存' : '未完成封存' }}</el-tag></div><p class="field-note">{{ bundle.evidenceSource === 'POST_PAUSE_ORIGIN_DIRECT' ? '通过指定源站与原 Host 取得的补充证据，不代表公开 DNS 当前可访问。' : '以采集时间和封存状态为准，不将后续页面变化追溯为原始证据。' }}</p><el-image v-if="images[bundle.id]" :src="images[bundle.id]" :preview-src-list="[images[bundle.id]]" fit="contain" class="account-evidence-image" /><p v-else-if="imageErrors[bundle.id]" class="field-note">截图暂时无法读取，可刷新后重试。</p><p v-else-if="bundle.screenshotUrl" class="field-note">正在安全读取截图…</p><el-collapse><el-collapse-item title="证据编号与校验信息"><div class="key-value"><span>证据编号</span><strong>{{ clean(bundle.evidenceNo) || bundle.id }}</strong></div><div class="key-value"><span>快照编号</span><strong>{{ bundle.snapshotId || '—' }}</strong></div><div class="key-value"><span>封存时间</span><strong>{{ clean(bundle.sealedTime) || '—' }}</strong></div><p class="evidence-hash">SHA-256 {{ bundle.evidenceSha256 || '未提供' }}</p></el-collapse-item></el-collapse></article>
        <el-empty v-if="!bundles.length" description="暂无已封存原始证据包，历史规则文字只能作为线索" :image-size="80" />
      </template>
    </div>
  </el-dialog>
</template>
<script>
import { getRecordEvidence, getEvidenceImage } from './api'
export default {
  name: 'AccountRiskEvidenceDialog',
  props: { visible: Boolean, recordId: { type: [Number, String], default: '' }, clean: { type: Function, required: true } },
  data() { return { loading: false, error: '', evidence: {}, images: {}, imageErrors: {}, sequence: 0 } },
  computed: { bundles() { return Array.isArray(this.evidence.evidenceBundles) ? this.evidence.evidenceBundles : [] } },
  watch: { visible(value) { if (value) this.load(); else { this.sequence++; this.revoke() } }, recordId() { if (this.visible) this.load() } },
  beforeDestroy() { this.sequence++; this.revoke() },
  methods: {
    revoke() { Object.keys(this.images).forEach(key => URL.revokeObjectURL(this.images[key])); this.images = {}; this.imageErrors = {} },
    async load() {
      const seq = ++this.sequence; this.revoke(); this.loading = true; this.error = ''; this.evidence = {}
      try {
        const response = await getRecordEvidence(this.recordId)
        if (seq !== this.sequence) return
        this.evidence = response.data || {}
        this.bundles.filter(bundle => bundle.id && bundle.screenshotUrl).forEach(bundle => {
          getEvidenceImage(bundle.id, bundle.screenshotUrl).then(blob => {
            if (seq !== this.sequence) return
            if (!(blob instanceof Blob) || !blob.size || /(?:json|html)/i.test(blob.type)) throw new Error('证据图片不可用')
            this.$set(this.images, bundle.id, URL.createObjectURL(blob))
          }).catch(() => { if (seq === this.sequence) this.$set(this.imageErrors, bundle.id, true) })
        })
      } catch (error) { if (seq === this.sequence) this.error = this.clean(error.message || '证据读取失败') } finally { if (seq === this.sequence) this.loading = false }
    }
  }
}
</script>
<style scoped>
.account-evidence{min-height:160px}.evidence-reason,.evidence-rule p{line-height:1.8;white-space:pre-wrap;overflow-wrap:anywhere;color:#65778e}.evidence-rule{margin:20px 0}.evidence-bundle-card{padding:18px;border:1px solid #e4eaf3;border-radius:10px;margin-top:17px}.account-evidence-image{display:block;width:100%;max-height:400px;border:1px solid #e6ecf4;border-radius:8px;margin:16px 0}.evidence-hash{font-family:monospace;font-size:12px;overflow-wrap:anywhere;color:#7e8da2}.key-value strong{font-weight:500;overflow-wrap:anywhere}
</style>
