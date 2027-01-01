<template>
  <el-dialog :visible="true" :title="'DNS 管理 · ' + order.domain_name" :width="mobile ? '94%' : 'min(900px, 94vw)'"
             top="6vh" append-to-body custom-class="no-card-table" :close-on-click-modal="false"
             :show-close="!saving" :close-on-press-escape="!saving" @close="$emit('close')">
    <div v-loading="busy">
      <el-row type="flex" align="middle" justify="space-between" class="mb8">
        <el-col :span="18">
          <el-tag v-if="view" :type="view.managed ? 'success' : 'warning'" size="small">{{ view.managed ? '白云托管' : '外部 DNS' }}</el-tag>
          <span v-if="view && !mobile">　{{ view.servers.join('、') || '未设置 DNS 服务器' }}</span>
          <span v-if="!view">{{ busy ? '正在核对域名' : '未能读取 DNS 设置' }}</span>
        </el-col>
        <el-button size="mini" icon="el-icon-refresh" :disabled="busy" @click="load">刷新</el-button>
      </el-row>
      <el-alert v-if="error" :title="error" type="warning" :closable="false" show-icon class="mb8" />
      <el-alert v-if="notice" :title="notice" type="success" :closable="false" show-icon class="mb8" />
      <el-tabs v-if="view" v-model="tab" @tab-click="activate">
        <el-tab-pane name="records" :label="mobile ? '解析' : '解析记录'">
          <el-alert v-if="!view.managed" type="warning" :closable="false" class="mb8" show-icon
                    title="当前由外部 DNS 解析。这里可预先配置记录，切换到白云托管后才会生效。" />
          <el-alert v-if="view.zoneError" type="warning" :title="view.zoneError" :closable="false" class="mb8" show-icon />
          <template v-else>
            <el-row :gutter="8" class="mb8">
              <el-col :xs="14" :span="10" :class="{ mb8: mobile }">
                <el-input v-model.trim="filter" clearable prefix-icon="el-icon-search" size="small" placeholder="查前缀、类型或记录值" @input="page = 1" />
              </el-col>
              <el-col :xs="10" :span="14" class="text-right">
                <el-button size="small" type="primary" icon="el-icon-plus" @click="record()">添加记录</el-button>
                <el-button v-if="!mobile && rows.length" size="small" plain icon="el-icon-download" @click="backup">导出记录</el-button>
              </el-col>
            </el-row>
            <el-table :key="String(mobile)" :data="filtered.slice((page - 1) * 10, page * 10)"
                      :empty-text="filter ? '没有匹配的记录' : '还没有解析记录，点击添加记录开始配置'">
              <el-table-column label="解析前缀" :width="mobile ? 78 : 130">
                <template slot-scope="{row}">
                  <strong class="detail-value" style="white-space:normal">{{ row.name }}</strong>
                  <div v-if="mobile"><el-tag type="info" size="mini">{{ row.type }}</el-tag></div>
                </template>
              </el-table-column>
              <el-table-column v-if="!mobile" prop="type" label="记录类型" width="100" />
              <el-table-column label="记录值" min-width="90">
                <template slot-scope="{row}">
                  <div class="detail-value" style="white-space:pre-wrap">{{ row.value }}</div>
                  <div v-if="mobile" class="field-tip">TTL {{ row.ttl }} 秒</div>
                </template>
              </el-table-column>
              <el-table-column v-if="!mobile" prop="ttl" label="TTL（秒）" width="108" align="center" />
              <el-table-column label="操作" :width="mobile ? 88 : 164" align="center">
                <template slot-scope="{row}">
                  <span v-if="row.locked">只读</span>
                  <template v-else>
                    <el-button type="text" size="mini" @click="record(row)">修改</el-button>
                    <el-button v-if="!mobile" type="text" size="mini" @click="record(row, true)">复制</el-button>
                    <el-button type="text" size="mini" @click="removeRecord(row)">删除</el-button>
                  </template>
                </template>
              </el-table-column>
            </el-table>
            <el-pagination v-if="filtered.length > 10" :current-page.sync="page" :page-size="10" :pager-count="5"
                           :layout="mobile ? 'prev, next' : 'total, prev, pager, next'" :total="filtered.length" />
            <el-button v-if="mobile && rows.length" type="text" icon="el-icon-download" @click="backup">导出记录</el-button>
            <el-button v-if="!view.managed" type="text" @click="tab = 'ns'">配置完成，前往切换 DNS 服务器</el-button>
          </template>
        </el-tab-pane>
        <el-tab-pane name="ns" :label="mobile ? '服务器' : 'DNS 服务器'">
          <el-form :label-position="mobile ? 'top' : 'right'" label-width="125px" size="small" @submit.native.prevent>
            <el-form-item label="当前服务器">
              <div v-for="name in view.servers" :key="name">{{ name }}</div>
              <span v-if="!view.servers.length">尚未设置</span>
            </el-form-item>
            <el-form-item label="解析方式">
              <el-radio-group v-model="managed">
                <el-radio :label="true">白云托管</el-radio>
                <el-radio :label="false">自定义 DNS</el-radio>
              </el-radio-group>
            </el-form-item>
            <el-form-item v-if="managed" label="托管服务器">
              <div>{{ view.system.join('、') }}</div>
              <div class="field-tip">使用注册商提供的 DNS，可直接在白云管理解析。</div>
              <el-button type="text" @click="tab = 'records'">{{ hasRecords ? '核对解析记录' : '先添加解析记录' }}</el-button>
            </el-form-item>
            <el-form-item v-else label="服务器域名">
              <el-input v-model="custom" type="textarea" :rows="3" :placeholder="'ns1.example.com\nns2.example.com'" />
              <div class="field-tip">每行一个，填写 DNS 服务商分配的完整域名。通常需要 2 至 13 个。</div>
              <el-button type="text" @click="tab = 'hosts'">使用本域名下的服务器？先登记自建 NS</el-button>
            </el-form-item>
            <el-form-item v-if="canRestore" label="上次的服务器">
              <div>{{ view.previous.join('、') }}</div>
              <el-button type="text" @click="restore">填入上次配置</el-button>
            </el-form-item>
          </el-form>
          <el-alert title="切换不会自动搬迁解析记录。请先核对新服务商的网站、邮箱和验证记录，切换后保留原解析至少 48 小时。"
                    type="warning" :closable="false" show-icon class="mb8" />
          <el-button type="primary" size="small" :disabled="sameServers || (managed && !hasRecords)" @click="delegate">
            {{ sameServers ? '正在使用此配置' : managed ? '切换到白云托管' : '保存自定义 DNS' }}
          </el-button>
        </el-tab-pane>
        <el-tab-pane name="hosts" label="自建 NS">
          <el-alert type="info" :closable="false" show-icon class="mb8"
                    :title="'仅自建 DNS 服务时需要。例如使用 ns1.' + view.domain + ' 时，在这里登记服务器 IP，并在解析中配置对应的 A 或 AAAA 记录。'" />
          <el-button type="primary" size="small" icon="el-icon-plus" class="mb8" @click="host()">登记主机</el-button>
          <el-table :data="view.hosts" empty-text="暂无自建 NS 主机">
            <el-table-column label="主机名" min-width="98">
              <template slot-scope="{row}"><div class="detail-value" style="white-space:normal">{{ row.name }}</div></template>
            </el-table-column>
            <el-table-column label="IP 地址" min-width="90">
              <template slot-scope="{row}"><div v-for="ip in row.addresses" :key="ip" class="detail-value" style="white-space:normal">{{ ip }}</div></template>
            </el-table-column>
            <el-table-column label="操作" :width="mobile ? 88 : 146" align="center">
              <template slot-scope="{row}">
                <el-button type="text" size="mini" @click="host(row)">修改</el-button>
                <el-button type="text" size="mini" :disabled="view.servers.includes(row.name)" @click="removeHost(row)">删除</el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>
        <el-tab-pane name="security" label="DNSSEC">
          <template v-if="security">
            <el-alert :type="security.broken ? 'error' : security.signed ? 'success' : 'info'" :closable="false" class="mb8"
                      :title="security.broken ? '签名验证链异常，请立即核对注册局 DS 和 DNS 服务商的密钥' : securityLabel" show-icon />
            <div v-if="security.available">
              <p v-if="security.hosting === 0">请先在外部 DNS 服务商开启签名。可以自动读取密钥，也可以添加服务商提供的 DS 记录。</p>
              <p v-if="security.hosting === 2">当前混用了多个 DNS 服务商，请统一后再开启 DNSSEC。</p>
              <p v-if="security.hosting === 1">开启后，托管服务会签名并向注册局提交 DS 记录，可能需要约 90 秒。</p>
              <el-form size="small" :inline="true" @submit.native.prevent>
                <el-form-item v-if="!security.signed && security.status === 0 && security.hosting !== 2">
                  <el-button type="primary" size="small" :disabled="pending || (security.hosting === 1 && !hasRecords)" @click="changeSecurity(true)">开启 DNSSEC</el-button>
                </el-form-item>
                <el-form-item v-if="security.hosting === 0">
                  <el-button size="small" :disabled="pending || security.records.length >= security.maxCount" @click="addDs">添加 DS</el-button>
                </el-form-item>
                <el-form-item v-if="security.signed || security.records.length">
                  <el-button size="small" type="danger" plain :disabled="pending" @click="changeSecurity(false)">关闭 DNSSEC</el-button>
                </el-form-item>
              </el-form>
              <el-table v-if="security.records.length" :data="security.records">
                <el-table-column label="DS 记录">
                  <template slot-scope="{row}"><div class="detail-value" style="white-space:normal">{{ row.keyTag }} {{ row.algorithm }} {{ row.digestType }} {{ row.digest }}</div></template>
                </el-table-column>
                <el-table-column label="状态" align="center" width="86">
                  <template slot-scope="{row}">{{ ['待确认', '已生效', '移除中', '已移除', '失败'][row.status] || '待核实' }}</template>
                </el-table-column>
                <el-table-column label="操作" width="70" align="center">
                  <template slot-scope="{row,$index}"><el-button type="text" size="mini" :disabled="pending" @click="removeDs(row,$index)">删除</el-button></template>
                </el-table-column>
              </el-table>
            </div>
          </template>
        </el-tab-pane>
      </el-tabs>
    </div>
    <div slot="footer" class="dialog-footer">
      <el-button :disabled="saving" @click="$emit('close')">关 闭</el-button>
    </div>
    <el-dialog v-if="editor" :visible="true" :title="editor.title" width="560px" append-to-body
               :close-on-click-modal="false" :show-close="!saving" :close-on-press-escape="!saving" @close="editor = null">
      <el-form :model="editor" :label-width="mobile ? '82px' : '100px'" @submit.native.prevent="submit">
        <template v-if="isRecord">
          <el-form-item v-if="editor.action === 'ADD'" label="快捷填写">
            <el-select v-model="editor.preset" placeholder="选择常见用途" @change="preset">
              <el-option label="网站主域名（@）" value="root" />
              <el-option label="www 跟随主域名" value="www" />
              <el-option label="接收邮件（MX）" value="mail" />
              <el-option label="验证域名（TXT）" value="verify" />
            </el-select>
          </el-form-item>
          <el-form-item label="解析前缀" required>
            <el-input v-model.trim="editor.newName" :disabled="editor.multiple" maxlength="253" placeholder="@、www 或 *" @input="editor.preset = ''" />
            <div class="field-tip">{{ owner }}</div>
            <div class="field-tip">{{ editor.multiple ? '同组有多个值，不能单独改前缀。' : '@ 表示根域名，* 表示泛解析。' }}</div>
          </el-form-item>
          <el-form-item label="记录类型" required>
            <el-select v-model="editor.type" :disabled="editor.action === 'EDIT'" @change="editor.text = editor.preset = ''">
              <el-option v-for="(help,key) in types" :key="key" :label="key" :value="key" />
            </el-select>
          </el-form-item>
          <el-form-item label="记录值" required>
            <el-input v-model="editor.text" type="textarea" :rows="3" :placeholder="types[editor.type][1]" />
            <div class="field-tip">{{ types[editor.type][0] }}{{ editor.action === 'ADD' ? ' 多条值每行一条。' : '' }}</div>
          </el-form-item>
          <el-form-item label="TTL（秒）">
            <el-input-number :value="existing ? existing.ttl : editor.ttl" :disabled="!!existing" controls-position="right" :min="1" :max="86400" :precision="0" @change="editor.ttl = $event" />
            <div class="field-tip">{{ existing || editor.multiple ? '同前缀、同类型的所有值共用 TTL。' : '设置解析缓存时长，默认 300 秒。' }}</div>
          </el-form-item>
        </template>
        <template v-else-if="editor.action === 'DS_ADD'">
          <el-form-item label="DS 记录" required>
            <el-input v-model="editor.text" type="textarea" :rows="4" placeholder="密钥标签 算法 摘要类型 摘要" />
            <div class="field-tip">按顺序粘贴四项，例如 12345 13 2 后接完整摘要。支持算法 {{ security.algorithms.join('、') }}，摘要类型 {{ security.digests.join('、') }}。</div>
          </el-form-item>
        </template>
        <template v-else>
          <el-form-item label="主机名" required>
            <el-input v-model.trim="editor.newName" maxlength="100" :placeholder="'ns1.' + view.domain" />
            <div class="field-tip">填写本域名下的完整服务器域名。</div>
          </el-form-item>
          <el-form-item label="IP 地址" required>
            <el-input v-model="editor.text" type="textarea" :rows="3" placeholder="每行一个 IPv4 或 IPv6 地址" />
            <div class="field-tip">保存后以本次填写的完整列表为准。</div>
          </el-form-item>
        </template>
        <el-alert v-if="editor.error" :title="editor.error" type="warning" :closable="false" show-icon />
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" :loading="saving" @click="submit">保 存</el-button>
        <el-button :disabled="saving" @click="editor = null">取 消</el-button>
      </div>
    </el-dialog>
  </el-dialog>
</template>

<script>
import request from '@/utils/request'

const types = {
  A: ['网站指向 IPv4 地址。', '203.0.113.10'],
  AAAA: ['网站指向 IPv6 地址。', '2001:db8::1'],
  CNAME: ['指向另一个域名，不含协议。根域名请使用 ALIAS。', 'site.example.com'],
  MX: ['先填写优先级，再填写邮件服务器。数字越小越优先。', '10 mail.example.com'],
  TXT: ['域名验证或邮件策略，粘贴原文即可。', 'v=spf1 -all'],
  ALIAS: ['根域名指向另一个域名。', 'site.example.com'],
  SRV: ['前缀如 _sip._tcp，依次填写优先级、权重、端口、目标。', '10 5 443 sip.example.com'],
  CAA: ['指定可签发证书的机构。', '0 issue "letsencrypt.org"'],
  PTR: ['指针指向的完整主机名。', 'host.example.com'],
  DNAME: ['将整个子域映射到另一个域名。', 'example.com'],
  TLSA: ['依次填写用途、选择器、匹配类型、关联数据。', '3 1 1 …'],
  SSHFP: ['依次填写算法、指纹类型、指纹。', '4 2 …'],
  NAPTR: ['填写完整的 NAPTR 记录值。', '顺序 偏好 标记 服务 正则 替换'],
  CERT: ['填写证书类型、密钥标签、算法和证书。', '类型 密钥标签 算法 证书'],
  LOC: ['填写经纬度、高度和精度。', '纬度 经度 海拔 精度']
}
const lines = text => text.split(/\r?\n/).map(s => s.trim()).filter(Boolean)
const normalize = name => name.trim().toLowerCase().replace(/\.$/, '')
const same = (left, right) => left.length === right.length && left.every(n => right.includes(n)) && new Set(left).size === left.length

export default {
  name: 'DomainDns',
  props: { order: { type: Object, required: true }, mobile: Boolean },
  data() {
    return { types, tab: 'records', view: null, security: null, busy: false, saving: false, error: '', notice: '',
      editor: null, managed: true, custom: '', page: 1, filter: '' }
  },
  computed: {
    path() { return '/dnsr1/registration/orders/' + this.order.order_no + '/dns' },
    rows() {
      const rows = []
      if (this.view) this.view.groups.forEach(group => group.values.forEach((value, index) => {
        rows.push({ name: group.name, type: group.type, ttl: group.ttl, locked: group.locked, value, index, multiple: group.values.length > 1 })
      }))
      return rows
    },
    filtered() {
      const q = this.filter.toLowerCase()
      return this.rows.filter(row => [row.name, row.type, row.value].some(s => s.toLowerCase().includes(q)))
    },
    hasRecords() { return this.rows.some(row => !row.locked) },
    servers() { return this.managed ? this.view.system : this.custom.split(/[\s,，;；]+/).filter(Boolean).map(normalize) },
    sameServers() { return same(this.servers, this.view.servers) },
    canRestore() { return this.view.previous.length && !same(this.view.previous, this.view.servers) },
    isRecord() { return this.editor && ['ADD', 'EDIT'].includes(this.editor.action) },
    owner() {
      const prefix = normalize(this.editor.newName)
      const domain = this.view.domain
      if (prefix === '@' || prefix === domain || !prefix) return domain
      return prefix.endsWith('.' + domain) ? prefix : prefix + '.' + domain
    },
    existing() {
      if (this.editor.action !== 'ADD') return null
      return this.view.groups.find(g => g.type === this.editor.type && (g.name === '@' ? this.view.domain : g.name + '.' + this.view.domain) === this.owner)
    },
    pending() { return [1, 3].includes(this.security.status) || this.security.records.some(r => [0, 2].includes(r.status)) },
    securityLabel() {
      if (!this.security.available) return '此后缀暂不支持 DNSSEC'
      return ['DNSSEC 未开启', '签名正在开启，请稍后刷新', 'DNSSEC 已开启', '签名正在关闭，请稍后刷新', 'DNSSEC 变更失败，请核对 DS 记录'][this.security.status] || '状态待核实'
    }
  },
  created() { this.load() },
  methods: {
    async call(suffix, data) {
      const result = await request({ url: this.path + suffix, method: data ? 'post' : 'get', data,
        timeout: data && data.action === 'ENABLE' ? 170000 : 75000, headers: { repeatSubmit: false }, hideErrorMessage: true })
      return result.data
    },
    message(e, saving) {
      if (e && e.message && !e.config) return e.message
      return saving ? '提交结果待核实，请先刷新，勿重复提交' : '读取失败，请稍后刷新'
    },
    async load(preserveNotice = false) {
      if (this.busy) return
      this.error = ''
      if (preserveNotice !== true) this.notice = ''
      this.busy = true
      try {
        this.view = await this.call('')
        this.managed = this.view.managed
        this.custom = this.view.managed ? '' : this.view.servers.join('\n')
        this.page = Math.min(this.page, Math.max(1, Math.ceil(this.filtered.length / 10)))
        this.security = null
        if (this.tab === 'security') await this.readSecurity()
      } catch (e) {
        this.view = null
        this.error = this.message(e)
      } finally { this.busy = false }
    },
    async readSecurity() {
      try { this.security = await this.call('/security') } catch (e) { this.error = this.message(e) }
    },
    async activate() {
      if (this.tab !== 'security' || this.security || this.busy) return
      this.error = ''
      this.busy = true
      try { await this.readSecurity() } finally { this.busy = false }
    },
    async save(command, values, prompt, title) {
      if (this.busy) return
      if (prompt) {
        try {
          const message = this.$createElement('div', { class: 'detail-value', style: { maxHeight: '50vh', overflow: 'auto' } }, prompt)
          await this.$confirm(message, title, { customClass: 'dnsr1-auth-message-box', type: 'warning', confirmButtonText: '确认' + title, cancelButtonText: '取消',
            closeOnClickModal: false, distinguishCancelAndClose: true })
        } catch (_) { return }
      }
      this.saving = true
      this.busy = true
      this.error = this.notice = ''
      try {
        this.notice = await this.call('', { ...command, revision: this.view.revision, confirmed: !!prompt,
          securityRevision: this.security ? this.security.revision : null, encodedValues: values.map(encodeURIComponent) })
        this.editor = null
      } catch (e) {
        const message = this.message(e, true)
        if (this.editor) this.editor.error = message
        else this.error = message
        return
      } finally {
        this.busy = false
        this.saving = false
      }
      await this.load(true)
    },
    record(row, copy) {
      const edit = row && !copy
      this.editor = { action: edit ? 'EDIT' : 'ADD', name: row ? row.name : '@', type: row ? row.type : 'A',
        newName: row ? row.name : '@', text: row ? row.value : '', ttl: row ? row.ttl : 300,
        title: edit ? '修改解析记录' : '添加解析记录', index: edit ? row.index : null, multiple: !!(edit && row.multiple), error: '', preset: '' }
    },
    preset(use) {
      this.editor.newName = use === 'www' ? 'www' : '@'
      this.editor.type = { root: 'A', www: 'CNAME', mail: 'MX', verify: 'TXT' }[use]
      this.editor.text = use === 'www' ? this.view.domain : ''
      this.editor.error = ''
    },
    removeRecord(row) {
      this.save({ action: 'DELETE', name: row.name, type: row.type, index: row.index }, [],
        '从 ' + this.view.domain + ' 删除 ' + row.name + ' 的 ' + row.type + ' 记录 ' + row.value + '？其他值会保留。', '删除记录')
    },
    submit() {
      const { action, name, newName, text, type, index, ttl } = this.editor
      const values = lines(text)
      let prompt = ''
      this.editor.error = ''
      if (!values.length) { this.editor.error = '请填写完整的记录值'; return }
      if (action === 'DS_ADD') {
        const parts = text.trim().split(/\s+/)
        if (parts.length < 4) { this.editor.error = '请填写完整的四项 DS 记录'; return }
        return this.save({ action }, [...parts.slice(0, 3), parts.slice(3).join('')], '请先核对 DNS 服务商已发布对应密钥，错误的 DS 会导致解析失败。', '添加 DS')
      }
      if (!newName) { this.editor.error = '请填写解析前缀或主机名'; return }
      if (this.isRecord) {
        if (action === 'EDIT') prompt = '保存 ' + this.owner + ' 的 ' + type + ' 记录？同组其他值会保留，TTL 将一起更新。'
        if (action === 'EDIT' && values.length !== 1) { this.editor.error = '修改时只能填写一个值'; return }
        this.save({ action, name: action === 'EDIT' ? name : newName, newName, type, index, ttl: this.existing ? this.existing.ttl : ttl },
          values, prompt, '修改记录')
      } else {
        this.save({ action, name: name || newName, newName }, values, '将 ' + newName + ' 登记为 ' + values.join('、') + '，请同步核对 DNS 服务和地址记录。', '保存主机')
      }
    },
    restore() {
      this.managed = same(this.view.previous, this.view.system)
      if (!this.managed) this.custom = this.view.previous.join('\n')
    },
    delegate() {
      if (this.sameServers) return
      if (this.servers.length < 2 || this.servers.length > 13 || new Set(this.servers).size !== this.servers.length) {
        this.$message.warning('请填写 2 至 13 个不同的 DNS 服务器域名')
        return
      }
      const target = this.servers.join('、')
      const prompt = this.view.domain + ' 将改用 ' + target + '。请确认已在新服务器配好网站和邮件记录，未迁移的记录将停止生效。'
      this.save({ action: this.managed ? 'APPLY' : 'CUSTOM' }, this.managed ? [] : this.servers, prompt, '切换 DNS')
    },
    host(row) {
      this.editor = { action: row ? 'HOST_EDIT' : 'HOST_ADD', name: row ? row.name : '', newName: row ? row.name : '',
        title: row ? '修改主机' : '登记主机', text: row ? row.addresses.join('\n') : '', error: '' }
    },
    removeHost(row) {
      this.save({ action: 'HOST_DELETE', name: row.name }, [], '删除 ' + row.name + ' 的主机登记？请先确认其他域名也不再使用该主机。', '删除主机')
    },
    changeSecurity(enable) {
      this.save({ action: enable ? 'ENABLE' : 'DISABLE' }, [], enable ? '确认已配置好解析和签名？注册局将发布 DS 记录。'
        : '将移除全部 DS 记录。请等注册局确认并等缓存过期，再关闭原 DNS 服务商签名或更换服务器。', enable ? '开启签名' : '关闭签名')
    },
    addDs() { this.editor = { action: 'DS_ADD', title: '添加 DS 记录', text: '', error: '' } },
    removeDs(row, index) {
      this.save({ action: 'DS_DELETE', index }, [], '确认移除密钥标签 ' + row.keyTag + ' 的 DS 记录？删除最后一条会关闭签名验证。', '删除 DS')
    },
    backup() {
      const data = { domain: this.view.domain, nameServers: this.view.servers, hostedRecords: this.view.groups }
      const link = document.createElement('a')
      link.href = URL.createObjectURL(new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' }))
      link.download = this.view.domain + '-dns.json'
      link.click()
      setTimeout(() => URL.revokeObjectURL(link.href), 5000)
    }
  }
}
</script>
