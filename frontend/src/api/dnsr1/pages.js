import { isFeatureEnabled } from '@/utils/featureFlags'
import request from '@/utils/request'

// Credentials are issued only by an authenticated DNSR1 session. Never send a CLI key here.
export function pagesRequest(path, method = 'get', data, options = {}) {
  return request({
    url: '/dnsr1/pages' + path,
    method,
    data,
    ...options,
    hideErrorMessage: true
  }).then(response => options.responseType === 'blob' ? response : response.data).catch(error => {
    const body = error && error.response && error.response.data
    throw new Error((body && body.msg) || '操作未确认，请先刷新项目状态再重试')
  })
}

// Keep the existing record dialog, pricing, membership guard and confirmation flow.
export const pagesRecordMixin = {
  data() {
    return { pagesCatalog: null, pagesMode: false, pagesConsent: false, pagesLoading: false, pagesRequestId: 0 }
  },
  computed: {
    wasHosted() {
      return !!(this.recordMode === 'edit' && this.pagesCatalog &&
        this.pagesCatalog.records.some(r => r.pages && String(r.recordId) === String(this.recordForm.id)))
    },
    pagesRegion() {
      const match = this.pagesCatalog && this.pagesCatalog.domains.find(d => String(d.domainId) === String(this.recordForm.domainId))
      return match ? (match.region === 'overseas' ? '海外' : '国内') : '平台'
    },
    pagesEligible() {
      return this.wasHosted || !!(this.pagesCatalog && this.pagesCatalog.enabled &&
        (this.recordForm.domainId ? this.pagesCatalog.domains.some(d => String(d.domainId) === String(this.recordForm.domainId)) : this.pagesCatalog.domains.length))
    }
  },
  mounted() {
    if (this.activeTab === 'records') this.refreshPagesCatalog()
  },
  watch: {
    activeTab(tab) { if (tab === 'records') this.refreshPagesCatalog() },
    recordOpen(open) {
      this.pagesConsent = false
      this.pagesMode = false
      if (!open) { this.pagesLoading = false; return }
      this.refreshPagesCatalog(true)
    },
    'recordForm.domainId'() {
      this.pagesConsent = false
      if (!this.pagesEligible) this.pagesMode = false
    },
    pagesMode(value) {
      this.pagesConsent = false
      if (value) this.recordForm.paymentType = 'balance'
      if (this.wasHosted) this.recordForm.recordValue = ''
      this.$nextTick(() => { if (this.$refs.recordForm) this.$refs.recordForm.clearValidate('recordValue') })
    }
  },
  methods: {
    async refreshPagesCatalog(dialog = false) {
      if (!isFeatureEnabled('pagesHosting')) {
        this.pagesMode = this.pagesConsent = this.pagesLoading = false
        this.pagesCatalog = null
        return
      }
      if (this.isRestrictedRole) return
      const form = this.recordForm
      const requestId = ++this.pagesRequestId
      if (dialog) this.pagesLoading = true
      try {
        const data = await pagesRequest('/me')
        if (requestId !== this.pagesRequestId) return
        this.pagesCatalog = data
        if (dialog && this.recordOpen && form === this.recordForm && this.wasHosted) this.pagesMode = true
      } catch (e) {
        if (dialog && requestId === this.pagesRequestId && form === this.recordForm && (this.wasHosted || form.recordValue === 'wyp-managed.invalid')) {
          this.recordOpen = false
          this.$modal.msgError(e.message)
        }
      } finally { if (dialog && form === this.recordForm) this.pagesLoading = false }
    },
    pagesValue(row) {
      return row.recordValue === 'wyp-managed.invalid' || (this.pagesCatalog && this.pagesCatalog.records.some(r => r.pages && String(r.recordId) === String(row.id)))
        ? '白云 Pages' : row.recordValue
    },
    savePagesTarget() {
      if (!isFeatureEnabled('pagesHosting')) return
      const row = this.recordForm
      const editing = this.recordMode === 'edit'
      if (this.pagesMode && (!this.pagesEligible || !this.pagesConsent)) {
        this.$modal.msgWarning('请确认使用白云 Pages 公开测试')
        return
      }
      if (!this.pagesMode && !['A', 'CNAME'].includes(row.recordType)) {
        this.$modal.msgWarning('请切换到 A 或 CNAME 解析')
        return
      }
      if (!editing && (!this.selectedPlan || this.needMorePoints > 0)) {
        this.$modal.msgWarning('请核对套餐及积分余额')
        return
      }
      this.recordSubmitting = true
      const data = {
        domainId: row.domainId, hostRecord: row.hostRecord, planId: row.planId,
        recordType: this.pagesMode ? 'PAGES' : row.recordType,
        points: editing ? this.pagesCatalog.editCost : this.selectedPlan.soldPoints,
        ttl: row.ttl, recordLine: '默认', publicConsent: this.pagesMode
      }
      if (!this.pagesMode) data.recordValue = row.recordValue
      pagesRequest('/records' + (editing ? '/' + row.id : ''), editing ? 'put' : 'post', data).then(() => {
        this.$modal.msgSuccess('保存成功')
        this.recordOpen = false
        this.getRecords()
        this.getBalance()
        this.refreshPagesCatalog()
        if (this.activeTab !== 'records') this.goConsoleTab('records')
      }).catch(e => this.$modal.msgError(e.message)).finally(() => { this.recordSubmitting = false })
    }
  }
}
