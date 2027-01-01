<template>
  <div v-if="enabled && checked && !ready" class="render-environment-alert">
    <el-alert
      title="截图环境未就绪，AI 检测暂时无法保存网页快照"
      :description="statusDescription"
      type="warning"
      :closable="false"
      show-icon
    />
    <div class="render-environment-actions">
      <el-button type="warning" icon="el-icon-download" :loading="repairing" @click="repair">
        {{ repairing ? '正在安装，请勿关闭页面' : '一键安装并检查' }}
      </el-button>
      <el-button icon="el-icon-document" @click="detailOpen = true">查看环境详情</el-button>
      <el-button icon="el-icon-refresh" :loading="loading" @click="check">重新检查</el-button>
    </div>

    <el-dialog title="截图渲染环境" :visible.sync="detailOpen" width="720px" custom-class="render-env-dialog" append-to-body>
      <div v-if="repairing" class="repair-progress">
        <div class="repair-progress-head"><strong>{{ repairStage }}</strong><span>{{ repairProgress }}%</span></div>
        <el-progress :percentage="repairProgress" :stroke-width="12" :status="repairProgress === 100 ? 'success' : undefined" />
        <p>安装任务在服务器后台执行，可以保留此窗口查看进度；请勿重复点击。</p>
      </div>
      <el-descriptions :column="1" size="small" border>
        <el-descriptions-item label="状态">{{ environment.status || '未就绪' }}</el-descriptions-item>
        <el-descriptions-item label="Node">{{ environment.nodeVersion || '-' }}</el-descriptions-item>
        <el-descriptions-item label="Playwright">{{ environment.playwrightPackage || '-' }} {{ environment.playwrightVersion || '' }}</el-descriptions-item>
        <el-descriptions-item label="Chromium">{{ browserText }}</el-descriptions-item>
        <el-descriptions-item label="中文字体">{{ fontText }}</el-descriptions-item>
        <el-descriptions-item label="浏览器目录">{{ environment.browserDir || environment.configuredBrowserDir || '-' }}</el-descriptions-item>
      </el-descriptions>
      <div v-if="environment.installCommand" class="manual-command">
        <strong>服务器备用安装命令</strong>
        <el-input :value="environment.installCommand" type="textarea" readonly :autosize="{ minRows: 2, maxRows: 5 }" />
        <p>一键安装失败时，通常是服务器缺少系统运行库或中文字体，请让服务器管理员用 root 执行上面的命令。</p>
      </div>
      <div slot="footer">
        <el-button @click="detailOpen = false">关闭</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { getAiSnapshotRenderEnv, repairAiSnapshotRenderEnv } from '@/api/dnsr1/ai'

export default {
  name: 'RenderEnvironmentAlert',
  props: {
    enabled: { type: Boolean, default: true }
  },
  data() {
    return {
      checked: false,
      loading: false,
      repairing: false,
      repairProgress: 0,
      repairStage: '',
      progressTimer: null,
      detailOpen: false,
      environment: {}
    }
  },
  computed: {
    ready() {
      return Boolean(this.environment.ready || this.environment.success || this.environment.status === 'READY')
    },
    statusDescription() {
      return this.environment.message || this.environment.error || '请先安装 Playwright、Chromium 和中文字体，完成后系统才能留存网页快照。'
    },
    browserText() {
      const browser = this.environment.browser || {}
      return browser.executablePath || browser.expectedPath || '-'
    },
    fontText() {
      const font = this.environment.cjkFont || {}
      return font.ready ? (font.family || font.file || '正常') : (font.error || '缺失')
    }
  },
  watch: {
    enabled: {
      immediate: true,
      handler(value) {
        if (value && !this.checked && !this.loading) this.check()
      }
    }
  },
  methods: {
    check() {
      this.loading = true
      return getAiSnapshotRenderEnv().then(response => {
        this.environment = response.data || {}
        this.checked = true
        this.$emit('status', this.environment)
      }).finally(() => {
        this.loading = false
      })
    },
    repair() {
      this.repairing = true
      this.detailOpen = true
      this.repairProgress = 5
      this.repairStage = '正在启动服务器安装任务'
      this.startProgress()
      repairAiSnapshotRenderEnv().then(response => {
        this.environment = response.data || {}
        this.checked = true
        this.$emit('status', this.environment)
        if (this.ready) {
          this.repairProgress = 100
          this.repairStage = '安装完成，启动检查通过'
          this.$modal.msgSuccess('截图环境已经安装并通过启动检查')
        } else {
          this.repairStage = '安装未通过，请查看下方错误详情'
          this.$modal.msgWarning(this.statusDescription)
        }
      }).catch(error => {
        this.repairStage = '安装任务失败，请查看错误后重试'
        this.detailOpen = true
        throw error
      }).finally(() => {
        this.stopProgress()
        this.repairing = false
      })
    },
    startProgress() {
      this.stopProgress()
      const stages = [
        [18, '正在检查 Node 与服务器权限'],
        [35, '正在准备 Playwright 运行依赖'],
        [58, '正在下载并安装 Chromium'],
        [76, '正在检查中文字体与系统运行库'],
        [90, '正在启动无头浏览器进行最终验证']
      ]
      this.progressTimer = window.setInterval(() => {
        const next = stages.find(item => item[0] > this.repairProgress)
        if (next) {
          this.repairProgress = next[0]
          this.repairStage = next[1]
        }
      }, 3500)
    },
    stopProgress() {
      if (this.progressTimer) window.clearInterval(this.progressTimer)
      this.progressTimer = null
    }
  },
  beforeDestroy() {
    this.stopProgress()
  }
}
</script>

<style scoped>
.render-environment-alert {
  margin-bottom: 16px;
  padding: 14px;
  border: 1px solid #f3d7a4;
  border-radius: 12px;
  background: #fffaf0;
}
.render-environment-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-top: 12px;
}
.manual-command {
  margin-top: 18px;
}
.manual-command strong {
  display: block;
  margin-bottom: 8px;
  color: #172033;
}
.manual-command p {
  margin: 8px 0 0;
  color: #7c8798;
  font-size: 12px;
  line-height: 1.6;
}
.repair-progress {
  margin-bottom: 18px;
  padding: 16px;
  border: 1px solid #e6e8eb;
  border-radius: 10px;
  background: #f6f7f8;
}
.repair-progress-head { display: flex; justify-content: space-between; margin-bottom: 10px; color: #172033; }
.repair-progress p { margin: 9px 0 0; color: #69788c; font-size: 12px; line-height: 1.6; }
@media (max-width: 767px) {
  /deep/ .render-env-dialog { width: 94% !important; }
  .render-environment-actions .el-button {
    width: 100%;
    margin-left: 0;
  }
}
</style>
