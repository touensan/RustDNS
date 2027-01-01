<template>
  <div class="app-container">
    <div v-loading="busy" class="plugin-panel">
      <div class="plugin-bar">
        <el-button type="primary" icon="el-icon-plus" :disabled="failed" @click="start">{{ dns ? '添加供应商' : account ? '添加账户' : '申请证书' }}</el-button>
        <el-input v-model.trim="keyword" clearable prefix-icon="el-icon-search" :placeholder="family === 'cert' && !account ? '搜索平台或域名' : '搜索平台'" />
        <el-button icon="el-icon-refresh" @click="refresh">刷新</el-button>
      </div>
      <el-alert v-if="failed" title="请检查管理员权限和 PHP CLI 环境，或刷新重试。" type="warning" :closable="false" />
      <div v-else class="platform-list">
        <div class="platform-row columns"><span>所属平台</span><span>状态</span><span>操作</span></div>
        <div v-for="row in rows" :key="row.value || row.code" class="platform-row">
          <div><strong>{{ row.label || row.name }}</strong><div v-if="row.domains" class="domain-names">{{ row.domains.join('、') }}</div></div>
          <span>{{ row.pending ? '待验证' : row.ready ? '已签发' : '已配置' }}</span>
          <div class="actions">
          <el-button v-if="account && (!dns || row.account)" type="text" @click="open(row.code, row)">修改</el-button>
          <el-button v-if="account" type="text" @click="use(row)">{{ dns ? '导入域名' : '证书订单' }}</el-button>
          <el-button v-else type="text" @click="open(row.code)">{{ row.pending ? '验证' : row.ready ? '查看证书' : '申请' }}</el-button>
          </div>
        </div>
        <p v-if="!rows.length">{{ keyword ? '没有匹配的账户' : dns ? '暂无供应商，请点击添加供应商' : account ? '暂无账户，请点击添加账户' : '暂无可用账户，请先添加账户' }}</p>
      </div>
      <footer v-if="catalog.php">共 {{ rows.length }} 个账户 · 支持 {{ options.length }} 个平台</footer>
      <el-dialog :visible.sync="visible" append-to-body :close-on-click-modal="false" :title="dns ? (editing ? '修改供应商账户' : '添加供应商') : account ? (configured(provider) ? '修改账户' : '添加账户') : $route.meta.title" width="min(560px, 94vw)" @closed="clear">
        <div v-loading="busy" class="provider-form">
          <p v-if="dns" style="margin:0 0 8px">DNS 供应商</p>
          <el-select :disabled="!!editing || busy" v-model="provider" filterable placeholder="搜索或选择供应商" @change="select">
            <el-option v-for="entry in available" :key="entry.code" :label="entry.name + (configured(entry.code) ? ' · 已配置' : '')" :value="entry.code" />
          </el-select>
          <section v-if="item && account">
          <p v-if="state.configured">已保存。重新连接时请完整填写，原密钥不会显示。</p>
          <p v-else-if="dns">同一家供应商可以添加多个账户，请用名称区分。</p><p v-else>请使用最小权限的密钥，面板接口需使用 HTTPS。</p>

          <el-form label-position="top" size="small" autocomplete="off">
            <el-form-item v-if="dns" label="账户名称" required><el-input v-model.trim="label" maxlength="48" placeholder="例如：官网域名、客户域名" /></el-form-item>
            <plugin-fields :fields="item.fields" :values="config" />
            <el-button type="primary" icon="el-icon-connection" :disabled="(dns && !label) || busy || !!state.pending" @click="execute('save')">{{ family === 'cert' ? '注册或验证签发账号' : '验证并保存' }}</el-button>
          </el-form>
        </section>
        <section v-else-if="item">
          <el-form v-if="family === 'cert'" label-position="top" size="small">
            <template v-if="!state.pending">
              <el-form-item label="DNS 主域名"><el-input v-model.trim="root" placeholder="example.com" /></el-form-item>
              <el-button size="small" :disabled="!root" @click="names = '*.' + root + '\n' + root">填入通配符和主域名</el-button>
              <el-form-item label="证书域名，每行一个"><el-input v-model="names" type="textarea" :rows="3" placeholder="www.example.com" /></el-form-item>
              <p>提交后按提示添加验证记录，生效后再完成签发。每个账号可同时处理一个订单。</p>
              <el-button type="primary" :disabled="!state.configured || !root || !names.trim()" @click="execute('issue')">创建申请</el-button>
            </template>
            <template v-else>
              <p>{{ (state.domains || []).join('、') }}</p>
              <p>请在对应 DNS 服务商添加以下记录。验证完成后可手动删除。</p>
              <el-table :data="records"><el-table-column prop="name" label="主机" /><el-table-column prop="type" width="72" label="类型" /><el-table-column prop="value" label="记录值" /></el-table>
              <el-button type="primary" @click="execute('finish')">验证并签发</el-button>
              <el-button @click="execute('cancel')">取消订单</el-button>
            </template>
            <div v-if="state.ready"><p>请妥善保管私钥。再次签发将替换本站保存的上一份证书。</p><el-button icon="el-icon-download" @click="execute('download')">下载证书和私钥</el-button></div>
          </el-form>
        </section>
        </div>
      </el-dialog>
    </div>
  </div>
</template>
<script>
import { pluginCatalog, pluginAction, dnsAccounts } from '@/api/dnsr1/systemConfig'
import PluginFields from './PluginFields.vue'

function defaults(fields) {
  return fields.reduce((obj, f) => { obj[f.key] = f.value || ''; return obj }, {})
}
function download(name, text) {
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([text]))
  a.download = name
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 5000)
}
export default {
  components: { PluginFields },
  data: () => ({
    keyword: '', visible: false, states: {},
    catalog: {}, provider: '', state: {}, config: {}, editing: '', label: '',
    busy: false, failed: false, root: '', names: '',  seq: 0
  }),
  computed: {
    dns() { return this.family === 'dns' },
    family() { return this.$route.meta.family },
    account() { return this.$route.meta.account },
    options() {
      return Object.entries(this.plugins[this.family] || {}).map(([code, entry]) => ({
        code, name: this.dns && code === 'dnsmgr' ? '彩虹聚合 DNS' : entry.name, ...this.states[code]
      }))
    },
    available() { return this.options.filter(o => this.account || this.configured(o.code)) },
    rows() {
      if (this.dns) return dnsAccounts(this.catalog).filter(row => (row.label + row.code).toLowerCase().includes(this.keyword.toLowerCase()))
      return this.options.filter(row => this.configured(row.code) &&
        [row.name, row.code, ...(row.domains || [])].join(' ').toLowerCase().includes(this.keyword.toLowerCase()))
    },
    plugins() { return this.catalog.plugins || {} },
    item() { return (this.plugins[this.family] || {})[this.provider] },
    records() { return Object.values(this.state.records || {}).flat() }
  },
  created() { this.refresh() },
  methods: {
    async refresh() {
      this.busy = true
      this.failed = false
      try {
        this.catalog = (await pluginCatalog()).data
        if (!this.account && this.family === 'cert') {
          for (const { code } of this.options.filter(o => this.configured(o.code))) {
            const res = await pluginAction({ family: this.family, provider: code, action: 'state' })
            this.$set(this.states, code, res.data)
          }
        }
        const code = this.$route.query.provider
        if (!this.account && this.options.some(o => o.code === code && this.configured(code))) {
          this.open(code)
          this.$router.replace({ path: this.$route.path, query: {} })
        }
      } catch { this.failed = true } finally { this.busy = false }
    },
    start() {
      if (this.dns) {
        this.clear()
        this.visible = true
        return
      }
      const row = this.options.find(o => this.configured(o.code) !== this.account)
      if (row) return this.open(row.code)
      if (!this.account) return this.$router.push('/dns-config/' + this.family + '-accounts')
      this.$message.info('所有平台均已配置，请在列表中修改账户')
    },
    use({ code, value }) {
      if (this.family === 'dns') return this.$router.push({ path: '/dns-config/domain-list', query: { importFrom: value } })
      this.$router.push({ path: '/dns-config/orders', query: { provider: code } })
    },
    clear() {
      this.provider = ''
      this.editing = this.label = ''
      this.config = this.state = {}
      this.names = this.root = ''
      this.seq++
    },
    open(code, row) {
      this.editing = row && row.account || ''
      this.label = row && row.name || ''
      this.provider = code
      this.visible = true
      this.select()
    },
    configured(code) { if (this.dns) return !!this.editing; return (this.catalog.configured || []).includes('plugins.' + this.family + '.' + code) },
    async select() {
      this.config = defaults(this.item.fields)

      this.names = this.root = ''
      this.state = {}
      const seq = ++this.seq
      if (this.dns) { this.state = { configured: !!this.editing }; return }
      if (!this.configured(this.provider)) return
      const res = await pluginAction({ family: this.family, provider: this.provider, action: 'state' })
      if (seq === this.seq) this.state = res.data
    },
    async execute(action) {
      if (this.busy) return
      const { family, provider, config, root, names } = this
      const notices = { save: this.dns ? (this.editing ? '验证成功后更新当前账户。请确认新凭据仍属于原账户。' : '验证并添加该供应商账户？') : '将验证并替换此服务商的账号配置。签发账号可能需要注册并接受服务商条款。', issue: '将向签发机构提交真实订单，可能消耗额度或产生费用。', cancel: '确定取消待签发订单？', download: '请仅在可信设备上下载私钥。', finish: '验证通过后将签发证书并替换本账号保存的旧证书。' }
      try { await this.$confirm(notices[action], this.item.name) } catch { return }
      this.busy = true
      try {
        const input = { action, family, provider, confirm: true }
        if (action === 'save') input.config = config
        if (this.dns) Object.assign(input, { account: this.editing, label: this.label })
        if (action === 'issue') Object.assign(input, { root: root.toLowerCase(), domains: names.toLowerCase().trim().split(/\s+/) })
        const { data } = await pluginAction(input)
        if (this.dns) {
          this.visible = false
          this.$message.success('供应商账户已保存')
          return await this.refresh()
        }
        if (data && data.fullchain) {
          download('fullchain.pem', data.fullchain)
          download('private.key', data.private_key)
        }
        if (action === 'save' && !this.configured(provider)) this.catalog.configured.push('plugins.' + family + '.' + provider)
        this.$message.success('操作完成')
        if (action === 'save') this.visible = false
        else {
          await this.select()
          this.$set(this.states, provider, this.state)
        }
      } finally { this.busy = false }
    }
  }
}
</script>
<style scoped>

.platform-row { display:grid; grid-template-columns:minmax(0,1fr) 100px 150px; align-items:center; gap:10px; padding:10px 14px; border-bottom:1px solid var(--rd-stroke); color:var(--rd-text); font-size:14px; overflow-wrap:anywhere; }
.platform-row > :last-child { text-align:right; }
.columns { background:var(--c-raised); color:var(--c-muted); font-size:13px; }
.domain-names { margin-top:5px; font-size:13px; color:var(--rd-muted); }
.platform-list p { padding:24px 0; text-align:center; }
@media(max-width:600px) {
  .columns { display:none; }
  .platform-row:not(.columns) { grid-template-columns:1fr auto; padding:14px 12px 6px; border:1px solid var(--rd-stroke); border-radius: var(--r-md); margin-bottom:10px; }
  .actions { grid-column:1/-1; border-top:1px solid var(--rd-stroke); }
  .actions .el-button + .el-button { margin-left:18px; }
}
.plugin-bar { display:flex; align-items:center; gap:10px; margin-bottom:18px; }
.plugin-bar .el-input { max-width:320px; }
footer, p { font-size:13px; line-height:1.75; color:var(--rd-muted); margin:14px 0 0; overflow-wrap:anywhere; }
.provider-form { min-width:0; }
.provider-form .el-select { width:100%; }
section, .el-form { margin-top:16px; }
.el-table { margin-bottom:14px; }
@media(max-width:600px) { .plugin-bar { flex-wrap:wrap; } .plugin-bar .el-input { order:3; max-width:none; } }
</style>
