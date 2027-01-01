<template>
  <el-form v-loading="loading" :model="settings" label-width="128px" :label-position="$store.getters.device === 'mobile' ? 'top' : 'right'"
    class="config-form" autocomplete="off" @submit.native.prevent>
    <el-alert v-if="error" type="error" :title="error" :closable="false" class="mb8" />
    <template v-if="loaded">
      <el-alert class="mb8" :type="ready ? 'info' : 'warning'" :closable="false" show-icon
        :title="ready ? '沿用解析管理中的可用域名，根据备案信息自动分配国内或海外节点。' : '请检查服务器托管配置及外部调用开关。'" />
      <el-row :gutter="18" class="mb8">
        <el-col v-for="node in nodes" :key="node.region" :xs="24" :md="12">
          <el-form-item :label="node.region === 'domestic' ? '国内节点' : '海外节点'">
            <el-tag :type="node.online ? 'success' : 'info'" size="small">{{ node.online ? '在线' : '未连接' }}</el-tag>
            <span v-if="node.online" class="ml5">{{ node.sites }} 个站点 · {{ +(node.bytes / 1000000).toFixed(2) }} MB</span>
            <div v-if="node.online" class="el-form-item__tip">本次启动以来回源 {{ node.requests }} 次，发送 {{ +(node.served / 1000000).toFixed(2) }} MB</div>
          </el-form-item>
        </el-col>
      </el-row>
      <el-row :gutter="18">
        <el-col :xs="24" :md="12">
          <el-form-item label="静态托管">
            <el-switch v-model="settings.enabled" :disabled="!ready && !settings.enabled" active-text="允许新建和发布" />
            <div class="el-form-item__tip">关闭后，已经公开的作品仍可访问。</div>
          </el-form-item>
        </el-col>
        <el-col v-for="field in limits" :key="field.key" :xs="24" :md="12">
          <el-form-item :label="field.label">
            <el-input-number v-model="settings[field.key]" :min="field.min" :max="field.max" :precision="0" controls-position="right" />
            <span class="ml5">{{ field.unit }}</span>
            <div class="el-form-item__tip">{{ field.tip }}</div>
          </el-form-item>
        </el-col>
      </el-row>
    </template>
    <el-form-item>
      <el-button type="primary" icon="el-icon-check" :loading="saving" :disabled="!loaded || loading" @click="save">保存配置</el-button>
      <el-button icon="el-icon-refresh" :disabled="saving" :loading="loading" @click="load">刷新</el-button>
    </el-form-item>
  </el-form>
</template>

<script>
import { pagesRequest } from '@/api/dnsr1/pages'

export default {
  name: 'WhiteyunPagesSettings',
  data() {
    return {
      settings: {}, nodes: [], loading: false, saving: false, loaded: false, ready: false, error: '',
      limits: [
        { key: 'maxMB', label: '单次上传上限', min: 1, max: 100, unit: 'MB', tip: '每次最多 4096 个文件，两区合计 100 MB，流量不限。' },
        { key: 'maxProjects', label: '项目数量上限', min: 1, max: 100, unit: '个', tip: '按账号限制，切换回自有解析后释放名额。' },
        { key: 'dailyPublish', label: '发布次数上限', min: 1, max: 500, unit: '次', tip: '每个项目最近 24 小时内发布与回退的合计次数。' }
      ]
    }
  },
  created() { this.load() },
  methods: {
    apply(data) {
      this.settings = data.settings
      this.ready = data.ready
      this.nodes = data.nodes
      this.loaded = true
    },
    async load() {
      this.loading = true
      this.error = ''
      try { this.apply(await pagesRequest('/settings')) } catch (e) {
        this.error = e.message
        this.loaded = false
      } finally { this.loading = false }
    },
    async save() {
      if (this.saving || !this.loaded) return
      if (this.limits.some(field => !Number.isInteger(this.settings[field.key]))) {
        this.error = '请填写各项限制'
        return
      }
      this.saving = true
      this.error = ''
      try {
        this.apply(await pagesRequest('/settings', 'put', this.settings))
        this.$modal.msgSuccess('静态托管配置已保存')
      } catch (e) { this.error = e.message } finally { this.saving = false }
    }
  }
}
</script>
