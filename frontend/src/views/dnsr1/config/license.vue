<template>
  <div class="app-container license-page">
    <div class="page-head">
      <div>
        <div class="eyebrow">DNSR1 COMMERCIAL LICENSE</div>
        <h2>软件授权</h2>
        <p>查看当前服务器的授权状态，并完成激活、刷新、迁移解绑和版本权益查询。</p>
      </div>
      <el-button icon="el-icon-refresh" size="mini" :loading="loading" @click="loadStatus">刷新状态</el-button>
    </div>

    <div v-loading="loading">
      <section class="status-hero" :class="'is-' + statusMode.toLowerCase()">
        <div class="status-main">
          <span class="status-dot" />
          <div>
            <small>当前状态</small>
            <strong>{{ status.statusText || '正在读取' }}</strong>
            <p>{{ status.message || '请稍候。' }}</p>
          </div>
        </div>
        <el-tag :type="statusTagType" effect="dark">{{ statusMode }}</el-tag>
      </section>

      <el-alert
        v-if="statusMode === 'GRACE' || statusMode === 'FROZEN' || statusMode === 'CONFIGURATION_ERROR' || statusMode === 'CLOUD_RESTRICTED'"
        :title="statusMode === 'GRACE' ? '授权中心通信故障，当前处于宽限期' : '商业功能控制面已受限'"
        :description="statusMode === 'GRACE' ? '现有解析不受影响，请在宽限期结束前恢复网络并刷新授权。' : '现有 DNS 解析不会被停止；请检查授权、服务器时间或联系交付方。'"
        :type="statusMode === 'GRACE' ? 'warning' : 'error'"
        show-icon
        :closable="false"
        class="status-alert"
      />

      <div class="summary-grid">
        <div><span>产品</span><strong>{{ status.productName || 'DNSR1域名分发系统' }}</strong><em>中文别称：{{ status.productAlias || '白云域名分发系统' }}</em></div>
        <div><span>程序版本</span><strong>{{ status.clientVersion || '-' }}</strong><em>{{ status.appCode || 'dns-distributor' }}</em></div>
        <div><span>授权编号</span><strong>{{ status.licenseId || '未分配' }}</strong><em>安装标识 {{ status.installationId || '-' }}</em></div>
        <div><span>版本更新</span><strong>{{ status.updatesEligible ? '包含权益' : '暂无权益' }}</strong><em>由卖方授权套餐决定</em></div>
      </div>

      <div class="content-grid">
        <el-card shadow="never" class="panel-card activation-card">
          <div slot="header" class="card-head">
            <div><strong>激活授权</strong><span>授权码仅用于本次请求，不会保存到配置或日志。</span></div>
            <i class="el-icon-key" />
          </div>
          <el-form autocomplete="off" @submit.native.prevent>
            <el-form-item label="软件授权码">
              <el-input
                v-model.trim="licenseKey"
                type="password"
                show-password
                autocomplete="new-password"
                placeholder="粘贴卖方提供的授权码"
                maxlength="128"
                @keyup.enter.native="activate"
              />
            </el-form-item>
            <div class="button-row">
              <el-button
                v-hasPermi="['dnsr1:commercial:license:manage']"
                type="primary"
                :loading="actionLoading === 'activate'"
                :disabled="licenseKey.length < 20"
                @click="activate"
              >立即激活</el-button>
              <el-button
                v-hasPermi="['dnsr1:commercial:license:manage']"
                :loading="actionLoading === 'refresh'"
                @click="refreshLicense"
              >联网刷新</el-button>
            </div>
          </el-form>
          <div class="privacy-note"><i class="el-icon-lock" /> 本地只保存加密的安装凭证和签名租约，授权码不会落盘。</div>
        </el-card>

        <el-card shadow="never" class="panel-card">
          <div slot="header" class="card-head">
            <div><strong>授权时间与权益</strong><span>时间按中国标准时间显示。</span></div>
            <i class="el-icon-time" />
          </div>
          <el-descriptions :column="1" border size="small">
            <el-descriptions-item label="授权期限"><el-tag :type="status.permanent ? 'success' : 'info'">{{ status.licenseTerm || '期限授权' }}</el-tag></el-descriptions-item>
            <el-descriptions-item label="签发时间">{{ status.issuedAt || '-' }}</el-descriptions-item>
            <el-descriptions-item label="建议联网刷新">{{ status.refreshAfter || '-' }}</el-descriptions-item>
            <el-descriptions-item label="本次离线租约">{{ status.offlineUntil || '-' }}</el-descriptions-item>
            <el-descriptions-item label="断网故障宽限">{{ status.graceUntil || '-' }}</el-descriptions-item>
          </el-descriptions>
          <p v-if="status.permanent" class="license-term-note">永久授权不会在上述日期到期；“离线租约”和“故障宽限”仅表示客户端需要定期联网校验授权状态。</p>
          <div class="entitlement-list">
            <span v-if="!entitlementEntries.length">暂无已签名权益</span>
            <el-tag v-for="item in entitlementEntries" :key="item.key" size="small" type="info">{{ item.label }}：{{ item.value }}</el-tag>
          </div>
        </el-card>
      </div>

      <el-card shadow="never" class="panel-card cloud-card">
        <div slot="header" class="card-head">
          <div>
            <strong>授权云控与数据说明</strong>
            <span>用于授权状态、版本权益、异常取证和售后诊断；按安装实例独立记录。</span>
          </div>
          <el-tag :type="cloudTagType" size="small">{{ cloudStatusText }}</el-tag>
        </div>
        <div class="cloud-grid">
          <div><span>最近接收</span><strong>{{ status.cloudControlLastAcceptedAt || '尚未上报' }}</strong></div>
          <div><span>上报间隔</span><strong>{{ cloudIntervalText }}</strong></div>
          <div><span>证据编号</span><strong>{{ status.cloudControlReportId || '-' }}</strong></div>
          <div><span>云控原因</span><strong>{{ status.cloudControlReason || '无' }}</strong></div>
        </div>
        <el-alert
          title="上报范围公开可见"
          :description="status.cloudTelemetryScope || '仅同步站点、版本、健康状态和数量汇总，不上传个人资料、密码、密钥或业务正文。'"
          type="info"
          show-icon
          :closable="false"
        />
        <p class="cloud-policy">授权被暂停或吊销时，系统进入可恢复的限制模式：停止控制面写操作，不删除现有业务数据，并保留查看、备份和恢复通道。</p>
      </el-card>

      <el-card shadow="never" class="panel-card migration-card">
        <div class="migration-copy">
          <i class="el-icon-sort" />
          <div>
            <strong>迁移服务器或解绑授权</strong>
            <p>先在旧服务器停用授权，再保留业务备份并在新服务器安装。新服务器会生成新的安装标识，使用原授权码重新激活即可。</p>
          </div>
        </div>
        <el-button
          v-hasPermi="['dnsr1:commercial:license:manage']"
          type="danger"
          plain
          :disabled="statusMode === 'UNLICENSED' || statusMode === 'NOT_CONFIGURED'"
          :loading="actionLoading === 'deactivate'"
          @click="deactivate"
        >停用并解绑本机</el-button>
      </el-card>
    </div>
  </div>
</template>

<script>
import {
  getCommercialLicenseStatus,
  activateCommercialLicense,
  refreshCommercialLicense,
  deactivateCommercialLicense
} from '@/api/dnsr1/commercialLicense'

const entitlementLabels = {
  license_permanent: '永久授权',
  updates: '版本更新',
  offline_activation: '离线激活',
  max_nodes: '节点数',
  core_control: '核心控制台',
  open_api: '开放 API',
  seo: 'SEO 管理',
  ai_risk: 'AI 风控'
}

export default {
  name: 'Dnsr1CommercialLicense',
  data() {
    return {
      loading: false,
      actionLoading: '',
      licenseKey: '',
      status: {}
    }
  },
  computed: {
    statusMode() {
      return this.status.mode || 'UNLICENSED'
    },
    statusTagType() {
      if (this.statusMode === 'ACTIVE') return 'success'
      if (this.statusMode === 'GRACE') return 'warning'
      if (this.statusMode === 'NOT_CONFIGURED') return 'info'
      return 'danger'
    },
    cloudStatusText() {
      const labels = {
        ACTIVE: '云控正常',
        RESTRICTED: '已限制',
        UNREACHABLE: '暂时离线',
        NOT_REPORTED: '等待首次上报'
      }
      return labels[this.status.cloudControlStatus] || this.status.cloudControlStatus || '未启用'
    },
    cloudTagType() {
      if (this.status.cloudControlStatus === 'ACTIVE') return 'success'
      if (this.status.cloudControlStatus === 'RESTRICTED') return 'danger'
      return 'info'
    },
    cloudIntervalText() {
      const seconds = Number(this.status.cloudControlNextReportSeconds || 900)
      return this.status.cloudReportingEnabled ? `${Math.max(1, Math.round(seconds / 60))} 分钟` : '未启用'
    },
    entitlementEntries() {
      const values = this.status.entitlements || {}
      return Object.keys(values).map(key => ({
        key,
        label: entitlementLabels[key] || key,
        value: typeof values[key] === 'boolean' ? (values[key] ? '是' : '否') : values[key]
      }))
    }
  },
  created() {
    this.loadStatus()
  },
  methods: {
    loadStatus() {
      this.loading = true
      return getCommercialLicenseStatus().then(res => {
        this.status = res.data || {}
      }).finally(() => {
        this.loading = false
      })
    },
    activate() {
      if (this.licenseKey.length < 20) {
        this.$message.warning('请粘贴完整的软件授权码。')
        return
      }
      this.actionLoading = 'activate'
      activateCommercialLicense(this.licenseKey).then(res => {
        this.status = res.data || {}
        this.licenseKey = ''
        this.$message.success('软件授权已激活。')
      }).finally(() => {
        this.licenseKey = ''
        this.actionLoading = ''
      })
    },
    refreshLicense() {
      this.actionLoading = 'refresh'
      refreshCommercialLicense().then(res => {
        this.status = res.data || {}
        this.$message.success('授权状态已刷新。')
      }).finally(() => {
        this.actionLoading = ''
      })
    },
    deactivate() {
      this.$prompt('请输入迁移或解绑原因（可填写新服务器说明）', '停用并解绑本机', {
        confirmButtonText: '确认解绑',
        cancelButtonText: '取消',
        inputPlaceholder: '例如：迁移到新服务器',
        inputValidator: value => !value || value.length <= 128 || '原因不能超过 128 个字符'
      }).then(({ value }) => {
        this.actionLoading = 'deactivate'
        return deactivateCommercialLicense(value || '服务器迁移').then(res => {
          this.status = res.data || {}
          this.$message.success('当前服务器已解绑。')
        }).finally(() => {
          this.actionLoading = ''
        })
      }).catch(() => {})
    }
  }
}
</script>

<style scoped>
.license-page { color: #1f2937; }
.page-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; margin-bottom: 16px; }
.page-head h2 { margin: 4px 0 6px; font-size: 22px; color: #181b20; }
.page-head p { margin: 0; color: #64748b; font-size: 13px; line-height: 1.6; }
.eyebrow { color: #64748b; font-size: 12px; }
.status-hero { display: flex; align-items: center; justify-content: space-between; gap: 20px; padding: 20px 22px; border: 1px solid #cdd1d6; border-radius: 10px; background: linear-gradient(135deg, #fff 0%, #f6f7f8 100%); }
.status-main { display: flex; align-items: center; gap: 15px; min-width: 0; }
.status-dot { width: 12px; height: 12px; flex: 0 0 auto; border-radius: 50%; background: #45494f; box-shadow: 0 0 0 7px rgba(69, 73, 79, .1); }
.status-main small, .status-main strong, .status-main p { display: block; }
.status-main small { color: #64748b; font-size: 12px; }
.status-main strong { margin-top: 3px; color: #181b20; font-size: 22px; }
.status-main p { margin: 5px 0 0; color: #64748b; font-size: 13px; line-height: 1.5; }
.status-hero.is-active { border-color: #a7f3d0; background: linear-gradient(135deg, #fff 0%, #ecfdf5 100%); }
.status-hero.is-active .status-dot { background: #10b981; box-shadow: 0 0 0 7px rgba(16, 185, 129, .11); }
.status-hero.is-grace { border-color: #fde68a; background: linear-gradient(135deg, #fff 0%, #fffbeb 100%); }
.status-hero.is-grace .status-dot { background: #f59e0b; box-shadow: 0 0 0 7px rgba(245, 158, 11, .11); }
.status-hero.is-frozen .status-dot, .status-hero.is-configuration_error .status-dot, .status-hero.is-cloud_restricted .status-dot { background: #ef4444; box-shadow: 0 0 0 7px rgba(239, 68, 68, .1); }
.status-alert { margin-top: 12px; }
.summary-grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; margin: 14px 0; }
.summary-grid > div { min-width: 0; padding: 14px; border: 1px solid #e5e7eb; border-radius: var(--r-md); background: #fff; }
.summary-grid span, .summary-grid strong, .summary-grid em { display: block; }
.summary-grid span { color: #64748b; font-size: 12px; }
.summary-grid strong { margin: 7px 0 5px; overflow: hidden; color: #181b20; font-size: 16px; text-overflow: ellipsis; white-space: nowrap; }
.summary-grid em { overflow: hidden; color: #64748b; font-size: 12px; font-style: normal; text-overflow: ellipsis; white-space: nowrap; }
.content-grid { display: grid; grid-template-columns: 1.08fr .92fr; gap: 12px; }
.panel-card { border-color: #e5e7eb; }
.card-head { display: flex; align-items: center; justify-content: space-between; gap: 15px; }
.card-head strong, .card-head span { display: block; }
.card-head strong { color: #181b20; }
.card-head span { margin-top: 4px; color: #64748b; font-size: 12px; font-weight: 400; }
.card-head > i { color: #94a3b8; font-size: 20px; }
.button-row { display: flex; gap: 8px; }
.privacy-note { margin-top: 15px; padding: 10px 12px; border-radius: 7px; color: #475569; background: #f6f7f8; font-size: 12px; line-height: 1.6; }
.privacy-note i { margin-right: 4px; color: #10b981; }
.entitlement-list { display: flex; flex-wrap: wrap; gap: 7px; margin-top: 14px; color: #94a3b8; font-size: 12px; }
.license-term-note { margin: 12px 0 0; padding: 10px 12px; border-radius: var(--r-md); background: #f0f9eb; color: #4b6b3c; font-size: 12px; line-height: 1.65; }
.cloud-card { margin-top: 12px; }
.cloud-grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; margin-bottom: 12px; }
.cloud-grid > div { min-width: 0; padding: 11px 12px; border-radius: 7px; background: #f6f7f8; }
.cloud-grid span, .cloud-grid strong { display: block; }
.cloud-grid span { color: #64748b; font-size: 12px; }
.cloud-grid strong { margin-top: 5px; overflow: hidden; color: #181b20; font-size: 13px; text-overflow: ellipsis; white-space: nowrap; }
.cloud-policy { margin: 10px 0 0; color: #64748b; font-size: 12px; line-height: 1.7; }
.migration-card { margin-top: 12px; }
.migration-card ::v-deep .el-card__body { display: flex; align-items: center; justify-content: space-between; gap: 20px; }
.migration-copy { display: flex; align-items: flex-start; gap: 13px; min-width: 0; }
.migration-copy > i { margin-top: 2px; color: #45494f; font-size: 23px; }
.migration-copy strong { color: #181b20; }
.migration-copy p { margin: 6px 0 0; color: #64748b; font-size: 12px; line-height: 1.7; }
@media (max-width: 980px) { .summary-grid, .cloud-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); } .content-grid { grid-template-columns: 1fr; } }
@media (max-width: 600px) { .page-head, .status-hero, .migration-card ::v-deep .el-card__body { align-items: stretch; flex-direction: column; } .summary-grid, .cloud-grid { grid-template-columns: 1fr; } .status-main strong { font-size: 19px; } .button-row { flex-direction: column; } .button-row .el-button { margin-left: 0; } }
</style>
