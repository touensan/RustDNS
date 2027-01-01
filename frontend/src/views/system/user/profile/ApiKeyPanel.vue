<template>
  <div v-loading="busy" class="api-key-panel">
    <div class="api-key-heading">
      <div class="api-key-switch">
        <span>{{ status.enabled ? 'API 已开启' : 'API 未开启' }}</span>
        <el-switch :value="!!status.enabled" :disabled="busy" active-color="#0baa91" aria-label="开启或关闭 API" @change="change($event ? 'create' : 'close')" />
      </div>
    </div>
    <template v-if="secret">
      <el-alert title="密钥只完整显示这一次，请立即复制保存" type="warning" :closable="false" show-icon />
      <el-input v-model="secret" class="api-key-value" readonly autocomplete="off">
        <el-button slot="append" icon="el-icon-document-copy" @click="copy">复制</el-button>
      </el-input>
    </template>
    <div v-else-if="status.enabled" class="api-key-meta">
      <span><b>当前密钥</b>尾号 {{ status.keyHint || '******' }}</span>
      <span><b>最近调用</b>{{ status.lastUsedTime ? parseTime(status.lastUsedTime) : '暂无调用记录' }}</span>
    </div>
    <div class="api-key-actions">
      <template v-if="status.enabled">
        <el-button type="warning" plain :loading="busy" @click="change('reset')">重置密钥</el-button>
        <el-button type="danger" plain :loading="busy" @click="change('close')">关闭 API</el-button>
      </template>
      <el-button v-else type="primary" icon="el-icon-key" :loading="busy" @click="change('create')">开启并生成密钥</el-button>
      <el-button icon="el-icon-document" @click="openDocs">API 文档</el-button>
    </div>
  </div>
</template>
<script>
import request from '@/utils/request'
export default {
  name: 'Dnsr1ApiKeyPanel',
  data() { return { status: {}, busy: false, secret: '' } },
  created() { this.change('read') },
  methods: {
    async change(action) {
      if (this.busy) return
      if (action === 'reset' || action === 'close') {
        const tip = action === 'reset' ? '重置后旧密钥会立即失效，确定继续吗？' : '关闭后当前 API 密钥会立即失效，确定关闭吗？'
        if (!await this.$modal.confirm(tip).then(() => true).catch(() => false)) return
      }
      this.busy = true
      try {
        const response = await request({
          url: '/dnsr1/api-key' + (action === 'reset' ? '/reset' : ''),
          method: { create: 'post', read: 'get', close: 'delete', reset: 'post' }[action]
        })
        const { apiKey, ...info } = response.data || {}
        this.status = action === 'close' ? {} : info
        this.secret = ['create', 'reset'].includes(action) ? apiKey || '' : ''
        if (action !== 'read') this.$modal.msgSuccess({ create: 'API 密钥已生成', close: 'API 已关闭', reset: 'API 密钥已重置' }[action])
      } finally { this.busy = false }
    },
    async copy() {
      try {
        await navigator.clipboard.writeText(this.secret)
        this.$modal.msgSuccess('密钥已复制')
      } catch (_) { this.$modal.msgError('复制失败，请手动复制') }
    },
    openDocs() { window.open('/api-docs.html', '_blank', 'noopener,noreferrer') }
  }
}
</script>
