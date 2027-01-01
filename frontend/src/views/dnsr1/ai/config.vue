<template>
  <div class="app-container ai-config-page">
    <div class="ai-config-head">
      <div>
        <div class="ai-config-kicker">AI检测</div>
        <h2>AI配置</h2>
      </div>
      <div>
        <el-button icon="el-icon-view" :disabled="saasRiskManaged" @click="openTest">{{ saasRiskManaged ? '白云 SaaS 已接管' : '测试检测' }}</el-button>
        <el-button type="primary" icon="el-icon-check" :loading="saving" @click="saveConfig">保存配置</el-button>
      </div>
    </div>

    <render-environment-alert :enabled="form.ai.enabled === '1'" />

    <el-form v-loading="loading" :model="form" label-width="128px" class="ai-config-form" autocomplete="off">
      <div aria-hidden="true" style="position:absolute;left:-9999px;top:-9999px;width:1px;height:1px;overflow:hidden;opacity:0;pointer-events:none;">
        <input type="text" name="dnsr1-ai-config-guard-user" autocomplete="username">
        <input type="password" name="dnsr1-ai-config-guard-password" autocomplete="current-password">
      </div>
      <saas-takeover-notice
        v-if="saasRiskManaged"
        title="违规检测上游已由白云 SaaS 接管"
        description="检测接口、Token、模型入口与启用状态由白云主站统一维护，本页仍可编辑本站的 AI 输出规范、样本规则和快照留存策略。"
      />
      <template v-else>
      <div class="provider-box">
        <div class="provider-main">
          <span>检测方式</span>
          <el-radio-group v-model="form.ai.provider" size="small" @change="handleProviderChange">
            <el-radio-button label="LOCAL">本地检测</el-radio-button>
            <el-radio-button label="GENERAL">通用检测API</el-radio-button>
          </el-radio-group>
        </div>
        <div class="provider-note">
          {{ isLocal ? '本地检测为主用方案，支持聊天、文本、在线链接、图片和封禁样本生成。' : '通用检测API作为备选方案，仅保留基础URL任务配置。' }}
        </div>
      </div>

      <el-row :gutter="18">
        <el-col :xs="24" :md="12">
          <el-form-item label="AI检测启用">
            <el-switch v-model="form.ai.enabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
          </el-form-item>
        </el-col>
        <template v-if="isLocal">
          <el-col :xs="24">
            <el-form-item label="本地中转地址">
              <el-input
                v-model="form.ai.localBaseUrl"
                autocomplete="off"
                name="dnsr1-ai-config-local-base-url"
                v-autofill="{ name: 'ai-local-base-url', autocomplete: 'off' }"
                placeholder="填写中转服务根地址，支持 /v1"
              />
              <div class="form-tip">兼容 sub2api/OpenAI Chat Completions，可填根地址、/v1 或完整 /v1/chat/completions。</div>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="本地API Key">
              <el-input
                v-model="form.ai.localApiKey"
                autocomplete="new-password"
                name="dnsr1-ai-config-local-api-key"
                v-autofill="{ name: 'ai-local-api-key-protect', autocomplete: 'new-password' }"
                show-password
                placeholder="中转站 API Key"
              />
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="当前模型">
              <el-select v-model="form.ai.localModel" filterable allow-create default-first-option placeholder="输入或选择模型ID" style="width:100%">
                <el-option v-for="item in localModelOptions" :key="item" :label="item" :value="item" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24">
            <el-form-item label="模型列表">
              <el-input v-model="form.ai.localModels" type="textarea" :rows="5" placeholder="每行一个模型ID" />
              <div class="form-tip">测试会真实调用当前模型完成对话或检测，不是延迟测试。</div>
            </el-form-item>
          </el-col>
          <el-col :xs="24">
            <el-form-item label="访问日志抽样">
              <el-input v-model="form.ai.logSamplingRules" type="textarea" :rows="4" />
              <div class="form-tip">用于 CDN/宝塔访问URL采集说明：不同URL形态优先检测，随机查询参数与重复URL会抽样。</div>
            </el-form-item>
          </el-col>
        </template>
        <template v-else>
          <el-col :xs="24">
            <el-form-item label="通用API入口">
              <el-input v-model="form.risk.nodeRef" placeholder="https://你的AI检测接口域名/api.php" />
              <div class="form-tip">请填写最终 API 入口，通常以 api.php 结尾；不要填写 developer.php 文档地址。链接域名不代表最终接口域名。</div>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="通用API Key">
              <el-input
                v-model="form.risk.apiKey"
                placeholder="Authorization Bearer 使用的 API Key"
                v-autofill="{ name: 'risk-api-key', autocomplete: 'new-password' }"
                show-password
              />
            </el-form-item>
          </el-col>
        </template>
      </el-row>
      </template>
      <el-row :gutter="18">
        <el-col :xs="24">
          <el-form-item label="AI 角色与输出规范">
            <el-input v-model="form.ai.riskPrompt" type="textarea" :rows="8" placeholder="请在此配置 AI 的角色、判断原则与固定输出约束。" />
            <div class="form-tip sample-rule-tip">
              系统会先使用该配置作为 AI 的角色与输出规则，再追加样本库规则（全局样本优先，场景样本次之）。
            </div>
          </el-form-item>
        </el-col>
      </el-row>

      <div class="config-section">
        <div class="section-head">
          <div>
            <div class="section-kicker">证据留存</div>
            <h3>快照存储设置</h3>
          </div>
          <el-tag size="mini" type="info">0 天表示永久保留</el-tag>
        </div>
        <el-row :gutter="18">
          <el-col :xs="24" :md="8">
            <el-form-item label="到期清理">
              <el-input-number v-model="form.snapshot.retentionDays" :min="0" :max="3650" :step="1" controls-position="right" style="width:100%" />
              <div class="form-tip">按天清理已到期的快照文件；填 0 时不按到期时间自动清理。</div>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="8">
            <el-form-item label="固定存储">
              <el-input-number v-model="form.snapshot.fixedGb" :min="1" :max="100" :step="1" controls-position="right" style="width:100%" />
              <div class="form-tip">默认 10GB。普通快照会先进入回收站，空间超限时优先清理最旧回收站文件。</div>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="8">
            <el-form-item label="缓存缓冲">
              <el-input-number v-model="form.snapshot.cacheGb" :min="0" :max="20" :step="1" controls-position="right" style="width:100%" />
              <div class="form-tip">默认 2GB。当天新增快照可先占用缓冲，超过总额度后自动压回固定存储范围。</div>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="8">
            <el-form-item label="配额清理">
              <el-switch v-model="form.snapshot.recycleEnabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
              <div class="form-tip">关闭后仅执行到期清理，不按容量自动删除回收站旧文件。</div>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="16">
            <div class="snapshot-quota-preview">
              <div>
                <span>固定证据池</span>
                <strong>{{ form.snapshot.fixedGb || 0 }}GB</strong>
              </div>
              <div>
                <span>缓存缓冲</span>
                <strong>{{ form.snapshot.cacheGb || 0 }}GB</strong>
              </div>
              <div>
                <span>总额度</span>
                <strong>{{ snapshotTotalGb }}GB</strong>
              </div>
            </div>
            <div class="snapshot-capacity-panel">
              <div class="capacity-head">
                <span>当前容量</span>
                <el-button size="mini" icon="el-icon-refresh" :loading="storageLoading" @click="loadStorageOverview">刷新</el-button>
              </div>
              <div class="capacity-row">
                <span>总占用</span>
                <strong>{{ formatBytes(storageOverview.totalBytes) }} / {{ formatBytes(storageOverview.quotaBytes || snapshotTotalBytes) }}</strong>
              </div>
              <el-progress :percentage="storageUsedPercent" :stroke-width="12" :color="capacityProgressColor" />
              <div class="capacity-row muted">
                <span>回收站</span>
                <strong>{{ formatBytes(storageOverview.recycleBytes) }} / {{ formatBytes(storageOverview.recycleTargetBytes || snapshotFixedBytes) }}</strong>
              </div>
              <el-progress :percentage="storageRecyclePercent" :stroke-width="8" color="#67c23a" />
              <div class="capacity-meta">
                <span>文件 {{ storageOverview.fileCount || 0 }} 个</span>
                <span>回收站 {{ storageOverview.recycleFileCount || 0 }} 个</span>
                <span>可用 {{ formatBytes(storageAvailableBytes) }}</span>
              </div>
            </div>
          </el-col>
        </el-row>
      </div>
    </el-form>

    <el-dialog title="AI本地检测测试" :visible.sync="testOpen" width="760px" append-to-body>
      <el-form :model="testForm" label-width="96px">
        <el-row :gutter="12">
          <el-col :xs="24" :md="12">
            <el-form-item label="测试模式">
              <el-select v-model="testForm.mode" style="width:100%">
                <el-option label="检测模式" value="DETECT" />
                <el-option label="聊天模式" value="CHAT" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col v-if="testForm.mode === 'DETECT'" :xs="24" :md="12">
            <el-form-item label="检查来源">
              <el-select v-model="testForm.sourceType" style="width:100%">
                <el-option label="自动识别" value="auto" />
                <el-option label="文本内容" value="text" />
                <el-option label="在线链接/图片链接" value="url" />
                <el-option label="图片" value="image" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="模型ID">
              <el-input v-model="testForm.model" placeholder="留空使用当前模型" />
            </el-form-item>
          </el-col>
          <el-col v-if="testForm.mode === 'DETECT' && (testForm.sourceType === 'url' || testForm.sourceType === 'auto')" :xs="24">
            <el-form-item label="在线链接">
              <el-input v-model="testForm.targetUrl" placeholder="填写完整链接或图片链接" />
            </el-form-item>
          </el-col>
          <el-col v-if="testForm.mode === 'DETECT' && testForm.sourceType === 'image'" :xs="24">
            <el-form-item label="图片地址">
              <el-input v-model="testForm.imageUrl" placeholder="填写图片链接" />
            </el-form-item>
          </el-col>
          <el-col :xs="24">
            <el-form-item :label="testForm.mode === 'CHAT' ? '对话内容' : '检测内容'">
              <el-input v-model="testForm.contentText" type="textarea" :rows="5" placeholder="文本内容、图片补充说明，或聊天问题" />
            </el-form-item>
          </el-col>
        </el-row>
      </el-form>
      <div v-if="testResult" class="test-result">
        <pre>{{ formattedResult }}</pre>
      </div>
      <div slot="footer">
        <el-button type="primary" :loading="testing" @click="submitTest">开始测试</el-button>
        <el-button @click="testOpen = false">关闭</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { getSystemConfig, saveSystemConfig } from '@/api/dnsr1/systemConfig'
import { testAiDetection, getAiSnapshotStorageOverview } from '@/api/dnsr1/ai'
import RenderEnvironmentAlert from '@/views/dnsr1/ai/components/RenderEnvironmentAlert'
import SaasTakeoverNotice from '@/views/dnsr1/components/SaasTakeoverNotice'

const SAMPLE_ONLY_PROMPT = '样本库专用模式：AI 检测固定只读取“首页 / AI检测 / 封禁样本”中的样本文章。样本库没有写到的规则、关键词和禁用依据，一律不执行。'

export default {
  name: 'Dnsr1AiConfig',
  components: { RenderEnvironmentAlert, SaasTakeoverNotice },
  data() {
    return {
      loading: false,
      saving: false,
      testing: false,
      storageLoading: false,
      storageOverview: {},
      testOpen: false,
      testResult: null,
      saas: { enabled: '0', riskEnabled: '0' },
      form: {
        ai: { enabled: '0', provider: 'LOCAL', localBaseUrl: '', localApiKey: '', localModel: '', localModels: '', riskPrompt: SAMPLE_ONLY_PROMPT, logSamplingRules: '' },
        risk: { nodeRef: '', apiKey: '' },
        snapshot: { retentionDays: 0, fixedGb: 10, cacheGb: 2, recycleEnabled: '1' }
      },
      testForm: { mode: 'DETECT', sourceType: 'auto', targetUrl: '', imageUrl: '', contentText: 'DNSR1 AI检测测试', model: '' }
    }
  },
  computed: {
    isLocal() {
      return this.form.ai.provider === 'LOCAL'
    },
    saasRiskManaged() {
      return this.saas.enabled === '1' && this.saas.riskEnabled === '1'
    },
    localModelOptions() {
      const values = (this.form.ai.localModels || '').split(/[\n,，\s]+/).map(item => item.trim()).filter(Boolean)
      if (this.form.ai.localModel && values.indexOf(this.form.ai.localModel) === -1) {
        values.unshift(this.form.ai.localModel)
      }
      return values
    },
    snapshotTotalGb() {
      return Number(this.form.snapshot.fixedGb || 0) + Number(this.form.snapshot.cacheGb || 0)
    },
    snapshotFixedBytes() {
      return this.gbToBytes(this.form.snapshot.fixedGb, 10)
    },
    snapshotTotalBytes() {
      return this.gbToBytes(this.snapshotTotalGb, 12)
    },
    storageUsedPercent() {
      const quota = Number(this.storageOverview.quotaBytes || this.snapshotTotalBytes || 0)
      const used = Number(this.storageOverview.totalBytes || 0)
      return this.percent(used, quota)
    },
    storageRecyclePercent() {
      const target = Number(this.storageOverview.recycleTargetBytes || this.snapshotFixedBytes || 0)
      const used = Number(this.storageOverview.recycleBytes || 0)
      return this.percent(used, target)
    },
    storageAvailableBytes() {
      const quota = Number(this.storageOverview.quotaBytes || this.snapshotTotalBytes || 0)
      const used = Number(this.storageOverview.totalBytes || 0)
      return Math.max(0, quota - used)
    },
    capacityProgressColor() {
      const percent = this.storageUsedPercent
      if (percent >= 90) return '#f56c6c'
      if (percent >= 75) return '#e6a23c'
      return '#45494f'
    },
    formattedResult() {
      return JSON.stringify(this.testResult, null, 2)
    }
  },
  created() {
    this.loadConfig()
    this.loadStorageOverview()
  },
  methods: {
    loadConfig() {
      this.loading = true
      getSystemConfig().then(response => {
        const data = response.data || {}
        this.form.ai.enabled = data['ai.enabled'] || '0'
        this.form.ai.provider = data['ai.provider'] === 'GENERAL' ? 'GENERAL' : 'LOCAL'
        this.form.ai.localBaseUrl = data['ai.localBaseUrl'] || ''
        this.form.ai.localApiKey = data['ai.localApiKey'] || ''
        this.form.ai.localModel = data['ai.localModel'] || ''
        this.form.ai.localModels = data['ai.localModels'] || ''
        this.form.ai.riskPrompt = data['ai.riskPrompt'] || SAMPLE_ONLY_PROMPT
        this.form.ai.logSamplingRules = data['ai.logSamplingRules'] || ''
        this.form.risk.nodeRef = data['risk.nodeRef'] || ''
        this.form.risk.apiKey = data['risk.apiKey'] || ''
        this.saas.enabled = data['saas.enabled'] || '0'
        this.saas.riskEnabled = data['saas.riskEnabled'] || '0'
        this.form.snapshot.retentionDays = this.toNumber(data['ai.monitor.snapshotRetentionDays'], 0)
        const fixedBytes = this.toNumber(data['ai.monitor.snapshotRecycleBytes'], 10737418240)
        const quotaBytes = this.toNumber(data['ai.monitor.snapshotQuotaBytes'], fixedBytes + 2147483648)
        this.form.snapshot.fixedGb = this.bytesToGb(fixedBytes, 10)
        this.form.snapshot.cacheGb = Math.max(0, this.bytesToGb(Math.max(0, quotaBytes - fixedBytes), 2))
        this.form.snapshot.recycleEnabled = data['ai.monitor.snapshotRecycleEnabled'] || '1'
      }).finally(() => {
        this.loading = false
      })
    },
    loadStorageOverview() {
      this.storageLoading = true
      getAiSnapshotStorageOverview().then(response => {
        this.storageOverview = response.data || {}
      }).finally(() => {
        this.storageLoading = false
      })
    },
    saveConfig() {
      const localBaseUrl = (this.form.ai.localBaseUrl || '').trim()
      const localApiKey = (this.form.ai.localApiKey || '').trim()
      const localModel = (this.form.ai.localModel || '').trim()
      this.mergeLocalModelIntoList()
      const fixedBytes = this.gbToBytes(this.form.snapshot.fixedGb, 10)
      const cacheBytes = this.gbToBytes(this.form.snapshot.cacheGb, 2)
      this.saving = true
      const payload = {
        'ai.riskPrompt': this.form.ai.riskPrompt || SAMPLE_ONLY_PROMPT,
        'ai.logSamplingRules': this.form.ai.logSamplingRules,
        'ai.monitor.snapshotRetentionDays': String(this.toNumber(this.form.snapshot.retentionDays, 0)),
        'ai.monitor.snapshotRecycleEnabled': this.form.snapshot.recycleEnabled,
        'ai.monitor.snapshotRecycleBytes': String(fixedBytes),
        'ai.monitor.snapshotQuotaBytes': String(fixedBytes + cacheBytes),
      }
      if (!this.saasRiskManaged) {
        Object.assign(payload, {
          'ai.enabled': this.form.ai.enabled,
          'ai.provider': this.form.ai.provider,
          'ai.localBaseUrl': localBaseUrl,
          'ai.localApiKey': localApiKey,
          'ai.localModel': localModel,
          'ai.localModels': this.form.ai.localModels,
          'risk.nodeRef': this.form.risk.nodeRef,
          'risk.apiKey': this.form.risk.apiKey,
          'risk.configRef': ''
        })
      }
      saveSystemConfig(payload).then(() => {
        this.$modal.msgSuccess('保存成功')
        this.loadConfig()
        this.loadStorageOverview()
      }).finally(() => {
        this.saving = false
      })
    },
    handleProviderChange(value) {
      if (value === 'LOCAL' && !this.form.ai.localModel && this.localModelOptions.length) {
        this.form.ai.localModel = this.localModelOptions[0]
      }
    },
    mergeLocalModelIntoList() {
      const model = (this.form.ai.localModel || '').trim()
      if (!model) return
      const values = (this.form.ai.localModels || '').split(/[\n,，\s]+/).map(item => item.trim()).filter(Boolean)
      if (values.indexOf(model) === -1) values.unshift(model)
      this.form.ai.localModels = values.join('\n')
    },
    toNumber(value, fallback) {
      const number = Number(value)
      return Number.isFinite(number) ? number : fallback
    },
    bytesToGb(value, fallback) {
      const number = this.toNumber(value, 0)
      if (number <= 0) return fallback
      return Math.round(number / 1024 / 1024 / 1024)
    },
    gbToBytes(value, fallback) {
      const number = Math.max(0, this.toNumber(value, fallback))
      return Math.round(number * 1024 * 1024 * 1024)
    },
    percent(used, total) {
      if (!total || total <= 0) return 0
      return Math.max(0, Math.min(100, Math.round((Number(used || 0) / Number(total)) * 100)))
    },
    formatBytes(value) {
      const size = Number(value || 0)
      if (size >= 1024 * 1024 * 1024) return (size / 1024 / 1024 / 1024).toFixed(2) + 'GB'
      if (size >= 1024 * 1024) return (size / 1024 / 1024).toFixed(2) + 'MB'
      if (size >= 1024) return (size / 1024).toFixed(2) + 'KB'
      return size + 'B'
    },
    openTest() {
      this.testForm.model = this.form.ai.localModel
      this.testResult = null
      this.testOpen = true
    },
    submitTest() {
      const payload = {
        mode: this.testForm.mode,
        sourceType: this.testForm.sourceType,
        targetUrl: this.testForm.targetUrl,
        imageUrl: this.testForm.imageUrl,
        contentText: this.testForm.contentText,
        prompt: this.testForm.contentText,
        model: this.testForm.model
      }
      this.testing = true
      testAiDetection(payload).then(response => {
        this.testResult = response.data || response
        this.$modal.msgSuccess('测试完成')
      }).finally(() => {
        this.testing = false
      })
    }
  }
}
</script>

<style scoped>
.ai-config-head,
.provider-main {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.ai-config-head {
  margin-bottom: 14px;
}
.ai-config-head h2 {
  margin: 4px 0 0;
  font-size: 22px;
}
.ai-config-kicker {
  color: #45494f;
  font-size: 13px;
  font-weight: 700;
}
.provider-box {
  margin-bottom: 16px;
  padding: 14px;
  border: 1px solid #fff6c4;
  border-radius: var(--r-md);
  background: #f6f7f8;
}
.provider-main span {
  font-weight: 700;
  color: #172033;
}
.provider-note,
.form-tip {
  margin-top: 8px;
  color: #667085;
  font-size: 12px;
  line-height: 1.6;
}
.ai-config-form {
  padding: 16px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.sample-rule-box {
  padding: 14px 16px;
  border: 1px solid #fff6c4;
  border-radius: var(--r-md);
  background: #f6f7f8;
}
.config-section {
  margin-top: 14px;
  padding-top: 16px;
  border-top: 1px solid #edf1f7;
}
.policy-section .section-head p {
  max-width: 780px;
  margin: 6px 0 0;
  color: #667085;
  font-size: 13px;
  line-height: 1.6;
}
.policy-alert {
  margin-bottom: 14px;
}
.policy-card {
  min-height: 210px;
  padding: 16px;
  border: 1px solid #fff6c4;
  border-radius: 10px;
  background: #f6f7f8;
}
.policy-card > strong,
.policy-card > span,
.policy-card > small {
  display: block;
}
.policy-card > strong {
  color: #172033;
  font-size: 15px;
}
.policy-card > span {
  margin: 5px 0 14px;
  color: #667085;
  font-size: 12px;
}
.policy-card > small {
  margin-top: 10px;
  color: #667085;
  line-height: 1.55;
}
.policy-card-danger {
  border-color: #f6d3d0;
  background: #fff9f8;
}
.policy-pair {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid #e6e8eb;
  color: #344054;
  font-size: 13px;
}
.policy-pair b {
  font-weight: 600;
}
.policy-pair em {
  color: #45494f;
  font-style: normal;
  font-weight: 700;
}
@media (max-width: 991px) {
  .policy-card {
    min-height: 0;
    margin-bottom: 12px;
  }
}
.section-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}
.section-head h3 {
  margin: 3px 0 0;
  color: #172033;
  font-size: 16px;
}
.section-kicker {
  color: #45494f;
  font-size: 12px;
  font-weight: 700;
}
.snapshot-quota-preview {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  padding: 12px;
  border: 1px solid #fff6c4;
  border-radius: var(--r-md);
  background: #f6f7f8;
}
.snapshot-quota-preview div {
  min-width: 0;
}
.snapshot-quota-preview span {
  display: block;
  color: #667085;
  font-size: 12px;
}
.snapshot-quota-preview strong {
  display: block;
  margin-top: 4px;
  color: #172033;
  font-size: 20px;
}
.snapshot-capacity-panel {
  margin-top: 10px;
  padding: 12px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.capacity-head,
.capacity-row,
.capacity-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.capacity-head {
  margin-bottom: 10px;
  color: #172033;
  font-weight: 700;
}
.capacity-row {
  margin: 10px 0 6px;
  color: #344054;
  font-size: 13px;
}
.capacity-row.muted {
  color: #667085;
}
.capacity-meta {
  flex-wrap: wrap;
  justify-content: flex-start;
  margin-top: 10px;
  color: #667085;
  font-size: 12px;
}
.sample-rule-title {
  color: #172033;
  font-weight: 700;
}
.sample-rule-tip {
  margin-top: 6px;
}
.test-result {
  margin-top: 12px;
  padding: 12px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #181b20;
  color: #fff6c4;
}
.test-result pre {
  max-height: 320px;
  margin: 0;
  overflow: auto;
  white-space: pre-wrap;
}
@media (max-width: 768px) {
  .ai-config-head,
  .section-head {
    align-items: stretch;
    flex-direction: column;
  }
  .ai-config-head > div:last-child {
    display: flex;
    gap: 8px;
  }
  .ai-config-head .el-button {
    flex: 1;
    min-width: 0;
  }
  .ai-config-form {
    padding: 12px;
  }
  .snapshot-quota-preview {
    grid-template-columns: 1fr;
  }
  .capacity-row,
  .capacity-head {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>
