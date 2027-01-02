<template>
  <div v-loading="loading" class="account-keys">
    <div class="keys-head">
      <p>用密钥可以在自己的程序里管理解析，不用登录后台。建议每个程序单独建一把，只勾选它需要的权限。</p>
      <div class="keys-actions">
        <el-button type="primary" icon="el-icon-plus" :disabled="activeCount >= 20" @click="openForm()">新建密钥</el-button>
        <a class="keys-doc" :href="docsUrl" target="_blank" rel="noopener">查看 API 文档</a>
      </div>
      <p v-if="activeCount >= 20" class="keys-limit">有效密钥最多 20 把，先停用不再使用的密钥。</p>
    </div>

    <ul v-if="shownKeys.length" class="keys-list">
      <li v-for="item in shownKeys" :key="item.id" :class="{ 'is-off': !item.active }">
        <div class="key-title">
          <strong>{{ item.name }}</strong>
          <el-tag v-if="item.revokedAt" size="mini" type="info">已停用</el-tag>
          <el-tag v-else-if="!item.active" size="mini" type="warning">已过期</el-tag>
          <code>{{ item.keyPrefix }}…</code>
        </div>
        <dl>
          <div><dt>权限</dt><dd>{{ scopeText(item) }}</dd></div>
          <div><dt>域名</dt><dd>{{ domainText(item) }}</dd></div>
          <div><dt>有效期</dt><dd>{{ item.expiresAt ? localTime(item.expiresAt) : '永久' }}</dd></div>
          <div><dt>最近使用</dt><dd>{{ item.lastUsedAt ? localTime(item.lastUsedAt) : '还没用过' }}</dd></div>
        </dl>
        <div v-if="!item.revokedAt" class="key-buttons">
          <el-button v-if="item.active" size="small" @click="openForm(item)">修改</el-button>
          <el-button size="small" @click="revoke(item)">停用</el-button>
        </div>
      </li>
    </ul>
    <div v-else-if="!loading" class="keys-empty">
      <p v-if="failed">密钥列表没有加载出来。<el-button type="text" @click="load">重新加载</el-button></p>
      <p v-else>还没有密钥。新建后，把它放进请求头 <code>X-API-Key</code> 就能调用接口。</p>
    </div>
    <el-button v-if="revokedCount" type="text" @click="showRevoked = !showRevoked">{{ showRevoked ? '隐藏已停用的密钥' : '查看已停用的 ' + revokedCount + ' 把密钥' }}</el-button>

    <el-dialog :title="form.id ? '修改密钥' : '新建密钥'" :visible.sync="formOpen" width="520px" append-to-body :close-on-click-modal="false">
      <el-form ref="form" :model="form" :rules="rules" label-position="top" @submit.native.prevent="save">
        <el-form-item label="名称" prop="name">
          <el-input v-model.trim="form.name" maxlength="64" placeholder="写清用在哪，例如：家里的动态解析脚本" />
        </el-form-item>
        <el-form-item label="允许的操作" prop="scopes">
          <el-checkbox-group v-model="form.scopes" class="scope-list">
            <el-checkbox v-for="s in scopes" :key="s.value" :label="s.value">{{ s.label }}<small>{{ s.hint }}</small></el-checkbox>
          </el-checkbox-group>
        </el-form-item>
        <el-form-item label="可以管理的域名" prop="domainIds">
          <el-radio-group v-model="form.limited">
            <el-radio :label="false">全部域名</el-radio>
            <el-radio :label="true">只限指定域名</el-radio>
          </el-radio-group>
          <el-select v-if="form.limited" v-model="form.domainIds" multiple filterable placeholder="选择域名" class="key-domains">
            <el-option v-for="d in domainOptions" :key="d.id" :label="d.domainName" :value="d.id" />
          </el-select>
          <p v-if="form.recordIds" class="form-tip">这把密钥还限定了 {{ form.recordIds.length }} 条解析，修改时会保留。</p>
        </el-form-item>
        <el-form-item label="有效期" prop="expires">
          <el-radio-group v-model="form.period" class="period-list">
            <el-radio v-for="p in periods" :key="p.value" :label="p.value">{{ p.label }}</el-radio>
          </el-radio-group>
          <el-date-picker v-if="form.period === 'date'" v-model="form.expires" type="date" placeholder="选择日期，当天结束时失效" :picker-options="futureDays" class="key-date" />
        </el-form-item>
      </el-form>
      <div slot="footer">
        <el-button @click="formOpen = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="save">{{ form.id ? '保存' : '生成密钥' }}</el-button>
      </div>
    </el-dialog>

    <el-dialog title="密钥已生成" :visible.sync="tokenOpen" width="520px" append-to-body :close-on-click-modal="false" :close-on-press-escape="false" @closed="token = ''">
      <p class="token-note">请现在复制保存。关闭后无法再次查看，丢了只能重新建一把。</p>
      <code class="token-value">{{ token }}</code>
      <p class="token-note">调用接口时放进请求头 <code>X-API-Key</code>。不要写进网页代码，也不要发到聊天里。</p>
      <div slot="footer">
        <el-button @click="tokenOpen = false">我已保存</el-button>
        <el-button v-clipboard:copy="token" v-clipboard:success="copied" v-clipboard:error="copyFailed" type="primary">复制密钥</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { createApiKey, listApiKeys, revokeApiKey, updateApiKey } from '@/api/dnsr1/apiKey'
import { listAvailableDomain } from '@/api/dnsr1/domain'

const DAY = 86400000
const SCOPES = [
  { value: 'dnsRead', label: '查询', hint: '积分、域名、套餐和解析' },
  { value: 'create', label: '新建解析', hint: '会扣积分' },
  { value: 'resolve', label: '修改解析', hint: '记录值、名称等' },
  { value: 'renew', label: '续费', hint: '会扣积分' },
  { value: 'delete', label: '删除解析', hint: '删除后不能恢复' }
]
// The server keeps key times in UTC, without an offset in the text.
const fromServer = text => new Date(text.replace(' ', 'T') + 'Z')
const blank = () => ({ id: null, name: '', scopes: ['dnsRead'], limited: false, domainIds: [], recordIds: null, period: 'forever', expires: null })

export default {
  name: 'AccountKeys',
  data() {
    return {
      scopes: SCOPES,
      periods: [
        { value: 'forever', label: '永久' }, { value: '30', label: '30 天' }, { value: '90', label: '90 天' },
        { value: '365', label: '1 年' }, { value: 'date', label: '指定日期' }
      ],
      futureDays: { disabledDate: day => day.getTime() < Date.now() - DAY },
      keys: [], domains: [], loading: true, failed: false, showRevoked: false,
      form: blank(), formOpen: false, saving: false, token: '', tokenOpen: false,
      rules: {
        name: [{ required: true, message: '请填写名称', trigger: 'blur' }],
        scopes: [{ type: 'array', required: true, message: '至少选择一项', trigger: 'change' }],
        domainIds: [{ validator: (rule, value, done) => done(this.form.limited && !value.length ? new Error('请选择域名') : undefined), trigger: 'change' }],
        expires: [{ validator: (rule, value, done) => done(this.form.period === 'date' && !value ? new Error('请选择日期') : undefined), trigger: 'change' }]
      }
    }
  },
  computed: {
    docsUrl() { return this.$router.resolve('/api-docs').href },
    activeCount() { return this.keys.filter(k => k.active).length },
    revokedCount() { return this.keys.filter(k => k.revokedAt).length },
    shownKeys() { return this.keys.filter(k => this.showRevoked || !k.revokedAt) },
    domainNames() { return Object.fromEntries(this.domains.map(d => [d.id, d.domainName])) },
    // A key may keep access to a domain that is no longer on offer.
    domainOptions() {
      const gone = this.form.domainIds.filter(id => !this.domainNames[id])
      return this.domains.concat(gone.map(id => ({ id, domainName: '域名 #' + id })))
    }
  },
  created() {
    this.load()
    listAvailableDomain({ pageNum: 1, pageSize: 200 }).then(res => { this.domains = res.rows || [] }).catch(() => {})
  },
  methods: {
    load() {
      this.loading = true
      return listApiKeys().then(res => {
        this.keys = res.data || []
        this.failed = false
      }).catch(() => { this.failed = true }).finally(() => { this.loading = false })
    },
    localTime(text) { return this.parseTime(fromServer(text), '{y}-{m}-{d} {h}:{i}') },
    scopeText(item) { return SCOPES.filter(s => item.scopes.includes(s.value)).map(s => s.label).join('、') || '无' },
    domainText(item) {
      const names = (item.domainIds || []).map(id => this.domainNames[id] || '域名 #' + id)
      const text = item.allDomains ? '全部' : names.slice(0, 3).join('、') + (names.length > 3 ? ' 等 ' + names.length + ' 个' : '') || '无'
      return item.allRecords ? text : text + '，仅限 ' + (item.recordIds || []).length + ' 条解析'
    },
    openForm(item) {
      this.form = item ? {
        id: item.id, name: item.name, scopes: item.scopes.slice(), limited: !item.allDomains,
        domainIds: (item.domainIds || []).slice(), recordIds: item.allRecords ? null : item.recordIds,
        period: item.expiresAt ? 'date' : 'forever', expires: item.expiresAt ? fromServer(item.expiresAt) : null,
        savedExpiry: item.expiresAt
      } : blank()
      this.formOpen = true
      this.$nextTick(() => this.$refs.form && this.$refs.form.clearValidate())
    },
    expiry() {
      const { period, expires, savedExpiry } = this.form
      if (period === 'forever') return null
      if (period !== 'date') return new Date(Date.now() + Number(period) * DAY).toISOString()
      // Keep the exact time unless another day was picked.
      if (savedExpiry && expires.getTime() === fromServer(savedExpiry).getTime()) return expires.toISOString()
      const end = new Date(expires)
      end.setHours(23, 59, 59, 0)
      return end.toISOString()
    },
    save() {
      this.$refs.form.validate(valid => {
        if (!valid || this.saving) return
        const { id, name, scopes, limited, domainIds, recordIds } = this.form
        const body = { name, scopes, domainIds: limited ? domainIds : null, recordIds, expiresAt: this.expiry() }
        this.saving = true
        const request = id ? updateApiKey(id, body) : createApiKey(body)
        request.then(res => {
          this.formOpen = false
          if (id) this.$modal.msgSuccess('已保存')
          else {
            this.token = res.data.token
            this.tokenOpen = true
          }
          this.load()
        }).catch(() => {}).finally(() => { this.saving = false })
      })
    },
    revoke(item) {
      this.$modal.confirm('停用“' + item.name + '”后，正在使用它的程序会立刻无法调用接口，而且不能恢复。确定停用吗？').then(() => revokeApiKey(item.id)).then(() => {
        this.$modal.msgSuccess('已停用')
        this.load()
      }).catch(() => {})
    },
    copied() { this.$modal.msgSuccess('已复制') },
    copyFailed() { this.$modal.msgError('没能自动复制，请手动选中后复制') }
  }
}
</script>

<style scoped>
.keys-head { margin-bottom: 18px; }
.keys-head p { margin: 0 0 14px; color: var(--c-muted); line-height: 1.7; }
.keys-actions { display: flex; align-items: center; flex-wrap: wrap; }
.keys-doc { margin-left: 16px; color: var(--c-ink); font-weight: 500; text-decoration: underline; text-underline-offset: 4px; }
.keys-head .keys-limit { margin: 12px 0 0; color: var(--c-warn); }
.keys-list { margin: 0; padding: 0; list-style: none; }
.keys-list li { position: relative; margin-bottom: 12px; padding: 18px 20px; border-radius: var(--r-md); background: var(--c-raised); }
.key-title { display: flex; align-items: center; flex-wrap: wrap; padding-right: 150px; font-size: 16px; }
.key-title > * { margin-right: 10px; }
.key-title strong { font-weight: 600; color: var(--c-ink); overflow-wrap: anywhere; }
.key-title code { color: var(--c-muted); font-size: 13px; }
.is-off .key-title strong { color: var(--c-muted); }
.keys-list dl { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); grid-gap: 8px 24px; margin: 12px 0 0; line-height: 1.6; }
.keys-list dl > div { display: flex; }
.keys-list dt { flex: 0 0 68px; color: var(--c-muted); }
.keys-list dd { min-width: 0; margin: 0; color: var(--c-ink); overflow-wrap: anywhere; }
.key-buttons { position: absolute; top: 14px; right: 16px; }
.keys-empty { padding: 32px 20px; border-radius: var(--r-md); background: var(--c-raised); color: var(--c-muted); text-align: center; }
.keys-empty p { margin: 0; line-height: 1.8; }
.scope-list, .period-list { display: flex; flex-wrap: wrap; margin-right: -20px; }
.scope-list .el-checkbox { flex: 1 0 44%; margin-right: 12px; }
.scope-list small { margin-left: 8px; color: var(--c-muted); font-size: 13px; }
.period-list .el-radio { margin-right: 22px; line-height: 32px; }
.key-domains, .key-date { width: 100%; margin-top: 6px; }
.token-note { margin: 0 0 12px; line-height: 1.7; }
.token-value { display: block; margin-bottom: 14px; padding: 14px 16px; border-radius: var(--r-sm); background: var(--c-raised); font-size: 15px; line-height: 1.7; overflow-wrap: anywhere; -webkit-user-select: all; user-select: all; }
@media (max-width: 640px) {
  .keys-list li { padding: 16px; }
  .keys-list dl { grid-template-columns: minmax(0, 1fr); }
  .key-title { padding-right: 0; }
  .key-buttons { position: static; display: flex; margin-top: 14px; }
  .key-buttons .el-button { flex: 1; }
  .scope-list .el-checkbox { flex-basis: 100%; }
}
</style>
