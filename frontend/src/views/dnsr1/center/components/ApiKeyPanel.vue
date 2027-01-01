<template>
  <section class="api-key-panel" v-loading="apiKeyLoading">
    <div class="api-key-heading">
      <div>
        <span class="api-key-eyebrow">开发者接口</span>
        <h3>API 访问与密钥</h3>
        <p>默认关闭。开启后生成独立密钥，供下游系统安全对接本站。</p>
      </div>
      <div class="api-key-switch">
        <span>{{ apiKeyStatus.enabled ? 'API 已开启' : 'API 未开启' }}</span>
        <el-switch
          :value="Boolean(apiKeyStatus.enabled)"
          :disabled="apiKeyLoading"
          active-color="#0baa91"
          aria-label="开启或关闭 API"
          @change="toggleApiAccess"
        />
      </div>
    </div>

    <div class="api-key-guide">
      <div><i class="el-icon-key" /><span><b>独立密钥</b><small>无需提供账号密码</small></span></div>
      <div><i class="el-icon-lock" /><span><b>默认关闭</b><small>按需主动开启</small></span></div>
      <div><i class="el-icon-document" /><span><b>完整文档</b><small>查询、创建、修改与续费</small></span></div>
    </div>

    <el-alert v-if="apiKeyPlaintext" title="密钥只完整显示这一次，请立即复制保存" type="warning" :closable="false" show-icon />
    <el-input v-if="apiKeyPlaintext" v-model="apiKeyPlaintext" readonly class="api-key-value">
      <el-button slot="append" icon="el-icon-document-copy" @click="copyApiKey">复制</el-button>
    </el-input>
    <div v-else-if="apiKeyStatus.enabled" class="api-key-meta">
      <span><b>当前密钥</b>尾号 {{ apiKeyStatus.keyHint || '******' }}</span>
      <span v-if="apiKeyStatus.lastUsedTime"><b>最近调用</b>{{ parseTime(apiKeyStatus.lastUsedTime) }}</span>
      <span v-else><b>最近调用</b>暂无调用记录</span>
    </div>
    <div v-else class="api-key-empty">
      <i class="el-icon-connection" />
      <div><b>尚未开启 API</b><p>打开右上角开关后将立即生成密钥，完整密钥仅显示一次。</p></div>
    </div>

    <div class="api-key-actions">
      <el-button v-if="!apiKeyStatus.enabled" type="primary" icon="el-icon-key" :loading="apiKeyLoading" @click="createApiKey">开启并生成密钥</el-button>
      <el-button v-else type="warning" plain :loading="apiKeyLoading" @click="resetCurrentApiKey">重置密钥</el-button>
      <el-button v-if="apiKeyStatus.enabled" type="danger" plain :loading="apiKeyLoading" @click="closeApiKey">关闭 API</el-button>
      <el-button icon="el-icon-document" @click="openApiDocs">查看专业 API 文档</el-button>
    </div>
  </section>
</template>

<script>
import { disableApiKey, generateApiKey, getApiKeyStatus, resetApiKey } from '@/api/dnsr1/apiKey'
import { parseTime } from '@/utils/ruoyi'

export default {
  name: 'Dnsr1ApiKeyPanel',
  data() {
    return {
      apiKeyStatus: { enabled: false },
      apiKeyPlaintext: '',
      apiKeyLoading: false
    }
  },
  created() {
    this.loadApiKeyStatus()
  },
  methods: {
    parseTime,
    loadApiKeyStatus() {
      this.apiKeyLoading = true
      return getApiKeyStatus().then(response => {
        this.apiKeyStatus = response.data || { enabled: false }
      }).catch(() => {
        this.apiKeyStatus = { enabled: false }
      }).finally(() => {
        this.apiKeyLoading = false
      })
    },
    createApiKey() {
      this.apiKeyLoading = true
      generateApiKey().then(response => {
        const data = response.data || {}
        this.apiKeyStatus = data
        this.apiKeyPlaintext = data.apiKey || ''
        this.$modal.msgSuccess('API 密钥已生成')
      }).finally(() => { this.apiKeyLoading = false })
    },
    toggleApiAccess(enabled) {
      if (enabled) {
        this.createApiKey()
        return
      }
      this.closeApiKey()
    },
    resetCurrentApiKey() {
      this.$modal.confirm('重置后旧密钥会立即失效，确定继续吗？').then(() => {
        this.apiKeyLoading = true
        return resetApiKey().then(response => {
          const data = response.data || {}
          this.apiKeyStatus = data
          this.apiKeyPlaintext = data.apiKey || ''
          this.$modal.msgSuccess('API 密钥已重置')
        }).finally(() => { this.apiKeyLoading = false })
      }).catch(() => {})
    },
    closeApiKey() {
      this.$modal.confirm('关闭后当前 API 密钥会立即失效，确定关闭吗？').then(() => {
        this.apiKeyLoading = true
        return disableApiKey().then(() => {
          this.apiKeyStatus = { enabled: false }
          this.apiKeyPlaintext = ''
          this.$modal.msgSuccess('API 已关闭')
        }).finally(() => { this.apiKeyLoading = false })
      }).catch(() => {})
    },
    copyApiKey() {
      if (!this.apiKeyPlaintext) return
      navigator.clipboard.writeText(this.apiKeyPlaintext)
        .then(() => this.$modal.msgSuccess('密钥已复制'))
        .catch(() => this.$modal.msgError('复制失败，请手动复制'))
    },
    openApiDocs() {
      window.open('/api-docs.html', '_blank', 'noopener,noreferrer')
    }
  }
}
</script>

<style scoped>
.api-key-panel { padding: 26px; border: 1px solid var(--c-line); border-radius: var(--r-md); background: var(--brand-surface); }
.api-key-heading { display: flex; align-items: flex-start; justify-content: space-between; gap: 20px; }
.api-key-eyebrow { display: block; margin-bottom: 5px; color: var(--brand-muted); font-size: 12px; font-weight: 600; letter-spacing: 0; }
.api-key-heading h3 { margin: 0 0 6px; color: var(--brand-text); font-size: 24px; }
.api-key-heading p { margin: 0 0 18px; color: var(--brand-muted); }
.api-key-switch { display: flex; align-items: center; gap: 11px; padding: 10px 13px; border-radius: var(--r-md); background: var(--control-surface); color: var(--brand-text); font-size: 13px; font-weight: 600; white-space: nowrap; }
.api-key-guide { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; margin: 4px 0 20px; }
.api-key-guide > div { display: flex; align-items: center; gap: 11px; min-width: 0; padding: 14px; border: 1px solid var(--console-line); border-radius: var(--r-md); background: var(--control-surface); }
.api-key-guide i { display: grid; place-items: center; flex: 0 0 34px; width: 34px; height: 34px; border-radius: var(--r-md); background: var(--control-surface); color: var(--brand-muted); font-size: 16px; }
.api-key-guide b, .api-key-guide small { display: block; }
.api-key-guide b { color: var(--brand-text); font-size: 14px; }
.api-key-guide small { overflow: hidden; color: var(--brand-muted); font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }
.api-key-value { margin-top: 16px; }
.api-key-meta { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin: 12px 0; }
.api-key-meta span { padding: 14px; border-radius: var(--r-md); background: var(--control-surface); color: var(--brand-muted); }
.api-key-meta b { display: block; margin-bottom: 3px; color: var(--brand-text); font-size: 12px; }
.api-key-empty { display: flex; align-items: center; gap: 13px; margin: 12px 0; padding: 16px; border-radius: var(--r-md); background: var(--control-surface); color: var(--brand-muted); }
.api-key-empty > i { color: var(--brand-muted); font-size: 25px; }
.api-key-empty b { color: var(--brand-text); }
.api-key-empty p { margin: 3px 0 0; color: var(--brand-muted); font-size: 13px; }
.api-key-actions { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 18px; }
.api-key-actions .el-button { margin-left: 0; }
@media (max-width: 700px) {
  .api-key-panel { padding: 20px 16px; }
  .api-key-heading { display: block; }
  .api-key-switch { justify-content: space-between; width: 100%; margin-bottom: 18px; }
  .api-key-guide { grid-template-columns: 1fr; gap: 8px; }
  .api-key-guide > div { padding: 11px 12px; }
  .api-key-meta { grid-template-columns: 1fr; }
  .api-key-actions .el-button { width: 100%; }
}
</style>
