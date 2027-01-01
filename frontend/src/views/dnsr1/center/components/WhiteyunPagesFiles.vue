<template>
  <div v-loading="loading || saving" class="wyp-files">
    <div class="wyp-file-bar">
      <div class="wyp-trail">
        <el-button v-if="folder" type="text" icon="el-icon-back" @click="back">上一级</el-button>
        <span v-else>{{ storage ? '按空间占用排序' : '全部文件夹' }}</span>
        <template v-if="folder">
          <button type="button" class="wyp-crumb" @click="open(null)">文件管理</button>
          <span>/</span><button type="button" class="wyp-crumb" @click="prefix = ''">{{ folder.name }}</button>
          <template v-for="(name, i) of crumbs">
            <span :key="'s'+i">/</span><button :key="'b'+i" type="button" class="wyp-crumb" @click="prefix = crumbs.slice(0, i+1).join('/') + '/'">{{ name }}</button>
          </template>
        </template>
      </div>
      <el-input v-if="!folder && (roots.length > 4 || query)" v-model="query" placeholder="查找域名" prefix-icon="el-icon-search" size="small" clearable />
    </div>
    <div v-if="!folder" class="svc-chips">
      <button v-for="[key,title] in filters" :key="key" type="button" :aria-pressed="filter === key" @click="filter = key">{{ title }}</button>
    </div>
    <div v-if="!folder" class="wyp-file-note">每条解析都有同名文件夹。切回自有解析后，文件仍在这里，清理文件不会修改解析。</div>
    <div v-if="!folder" class="wyp-file-list">
      <div v-for="item in pageRows" :key="item.recordId" class="wyp-file-row">
        <button class="wyp-file-name" type="button" @click="open(item.recordId)">
          <i class="el-icon-folder" /><span><strong>{{ item.name }}</strong>
            <small>{{ badge(item) }} · {{ bytes(item.bytes + item.previousBytes) }}{{ item.hasPrevious ? '（含上一版）' : '' }}</small>
          </span>
        </button>
        <div class="wyp-file-tools">
          <el-button type="text" @click="open(item.recordId)">{{ storage ? '查看用量' : '打开' }}</el-button>
          <el-button v-if="canClear(item)" type="text" class="wyp-danger" @click="clean(item, 'clear')">清空</el-button>
        </div>
      </div>
      <div v-if="!loading && !visibleRoots.length" class="wyp-no-files">没有匹配的文件夹</div>
    </div>
    <template v-else>
      <div class="wyp-file-summary">
        <div><el-tag size="mini" :type="folder.online ? 'success' : 'info'">{{ badge(folder) }}</el-tag>
          <span>当前 {{ bytes(folder.bytes) }}</span>
          <span v-if="folder.hasPrevious">上一版 {{ bytes(folder.previousBytes) }}</span>
        </div>
        <div v-if="!folder.busy">
          <el-button v-if="folder.hasPrevious" type="text" @click="clean(folder, 'trim')">删除上一版</el-button>
          <el-button v-if="canClear(folder)" class="wyp-danger" type="text" @click="clean(folder, 'clear')">清空文件夹</el-button>
        </div>
      </div>
      <p class="wyp-file-note">{{ hint }}</p>
      <div v-if="!folder.busy" class="wyp-file-actions">
        <el-button type="primary" icon="el-icon-upload2" size="small" @click="$refs.add.click()">上传文件</el-button>
        <el-button icon="el-icon-folder-add" size="small" @click="makeDir">新建文件夹</el-button>
        <el-button icon="el-icon-document-add" size="small" @click="writeText()">新建文件</el-button>
        <el-button icon="el-icon-folder-opened" size="small" @click="$refs.dir.click()">上传目录</el-button>
        <el-button v-if="folder.attached && !folder.online && folder.hasIndex" type="primary" plain size="small" icon="el-icon-position" @click="publish">发布此目录</el-button>
        <input ref="add" type="file" multiple hidden @change="pick" />
        <input ref="dir" type="file" multiple webkitdirectory hidden @change="pick" />
      </div>
      <div v-if="!folder.busy" class="wyp-file-list">
        <div v-for="item in pageRows" :key="item.path" class="wyp-file-row">
          <button class="wyp-file-name" type="button" :title="item.name" @click="item.dir ? prefix = item.path : editable(item) ? writeText(item) : download(item)">
            <i :class="item.dir ? 'el-icon-folder' : 'el-icon-document'" />
            <span><strong>{{ item.name }}</strong><small>{{ item.dir ? '文件夹' : bytes(item.size) }}</small></span>
          </button>
          <div class="wyp-file-tools">
            <el-button v-if="editable(item)" type="text" @click="writeText(item)">编辑</el-button>
            <el-button v-if="!item.dir" type="text" @click="download(item)">下载</el-button>
            <el-button type="text" @click="rename(item)">移动 / 改名</el-button>
            <el-button type="text" class="wyp-danger" @click="remove(item)">删除</el-button>
          </div>
        </div>
        <div v-if="!visible.length" class="wyp-no-files"><i class="el-icon-folder-opened" /> 文件夹为空</div>
      </div>
    </template>
    <pagination v-if="items.length > 10" class="svc-pagination" :total="items.length" :page.sync="page" :limit.sync="limit" :pager-count="mobile ? 5 : 7" />
    <el-alert v-if="error" :title="error" type="error" show-icon :closable="false" />
    <el-dialog :visible.sync="editor" :title="editing ? '编辑文件' : '新建文件'" :width="mobile ? '94%' : '690px'" append-to-body top="6vh"
      :close-on-click-modal="false" :close-on-press-escape="!saving" :show-close="!saving" custom-class="wyp-file-editor">
      <el-input v-model="filename" placeholder="文件名，例如 index.html" :disabled="editing" maxlength="160" />
      <el-input v-model="content" type="textarea" :rows="mobile ? 11 : 16" placeholder="输入 UTF-8 文本内容" spellcheck="false" />
      <el-alert v-if="error" :title="error" type="error" :closable="false" />
      <div slot="footer"><el-button @click="editor = false" :disabled="saving">取消</el-button><el-button type="primary" :loading="saving" @click="saveText">{{ folder && folder.online ? '审核并发布' : '保存文件' }}</el-button></div>
    </el-dialog>
  </div>
</template>

<script>
import { pagesRequest } from '@/api/dnsr1/pages'

export default {
  name: 'WhiteyunPagesFiles',
  props: { mobile: Boolean, storage: Boolean, projects: Array },
  data() {
    return { page: 1, limit: 20, filter: 'all',
      filters: [['all', '全部'], ['live', '已发布'], ['retained', '未公开文件'], ['old', '含上一版']],
      roots: [], folder: null, entries: [], prefix: '', query: '', loading: false, saving: false, error: '',
      editor: false, editing: false, content: '', filename: '', serial: 0, timer: null, stopped: false }
  },
  computed: {
    visibleRoots() {
      const list = this.roots.filter(item => {
        if (!item.name.toLowerCase().includes(this.query.trim().toLowerCase())) return false
        if (this.filter === 'live') return item.online
        if (this.filter === 'retained') return !item.online && item.bytes + item.previousBytes > 0
        if (this.filter === 'old') return item.hasPrevious
        return true
      })
      return this.storage ? list.sort((a,b) => b.bytes + b.previousBytes - a.bytes - a.previousBytes) : list
    },
    items() { return this.folder ? this.visible : this.visibleRoots },
    pageRows() { return this.items.slice((this.page - 1) * this.limit, this.page * this.limit) },
    crumbs() { return this.prefix.split('/').filter(Boolean) },
    visible() {
      const map = new Map()
      for (const e of this.entries) {
        if (!e.path.startsWith(this.prefix) || this.prefix === e.path) continue
        const part = e.path.slice(this.prefix.length)
        const dir = part.includes('/')
        const name = part.split('/')[0]
        const path = this.prefix + name + (dir ? '/' : '')
        map.set(path, { name, dir, path, size: e.size })
      }
      return Array.from(map.values()).sort((a, b) => Number(b.dir) - Number(a.dir) || a.name.localeCompare(b.name, 'zh-CN'))
    },
    hint() {
      const f = this.folder
      if (f.busy) return '正在处理，请稍候。完成后本页会自动更新。'
      if (f.online) return '修改后需重新审核。审核通过后网站才会更新，旧版在空间允许时保留。'
      if (!f.recordId) return '个人文件仅自己可见。要发布网站，请将成品上传到对应的域名文件夹。'
      if (!f.attached) return '这里的文件不会公开。如需发布，请先在解析管理中将原解析切回白云 Pages。'
      return f.hasIndex ? '文件尚未公开。点击「发布此目录」提交审核。' : '将 index.html 放在此域名的根目录，保存后即可提交发布。'
    }
  },
  watch: {
    query() { this.page = 1 },
    filter() { this.page = 1 },
    prefix() { this.page = 1 },
    limit() { this.page = 1 },
    items(rows) { this.page = Math.min(this.page, Math.ceil(rows.length / this.limit) || 1) }
  },
  created() {
    const folder = this.$route.query.folder
    this.open(!this.storage && /^\d{1,18}$/.test(folder) ? String(folder) : null)
  },
  beforeDestroy() { this.stop() },
  deactivated() { this.stop() },
  activated() { if (this.stopped) { this.stopped = false; this.refresh() } },
  methods: {
    stop() { this.serial++; clearTimeout(this.timer); this.editor = false; this.stopped = true },
    badge(f) {
      if (f.busy) return f.state === 'STORING' ? '保存中' : f.state.startsWith('REMOV') ? '清理中' : '处理中'
      if (f.online) return '已发布'
      if (f.attached) return '待发布'
      if (!f.recordId) return '仅自己可见'
      return f.state === 'STORED' ? '已保留 · 未托管' : '自有解析'
    },
    bytes(n) { return n < 1000 ? n + ' B' : n < 1000000 ? +(n / 1000).toFixed(2) + ' KB' : +(n / 1000000).toFixed(2) + ' MB' },
    canClear(f) { return !f.busy && (f.online || f.hasPrevious || f.state === 'STORED' || f.state === 'SAVED') },
    editable(item) { return !item.dir && item.size <= 524288 && /\.(html?|js|mjs|css|json|txt|xml|md|svg|csv|webmanifest|vtt)$/i.test(item.name) },
    refresh() { return this.open(this.folder ? this.folder.recordId : null, this.prefix) },
    async open(id, path = '', poll = false) {
      if (this.stopped) return
      clearTimeout(this.timer)
      const serial = ++this.serial
      if (!poll) this.loading = true
      this.error = ''
      try {
        const data = await pagesRequest('/folders' + (id === null ? '' : '/' + id))
        if (this.serial !== serial) return
        if (!poll && (this.folder ? this.folder.recordId : null) !== id) this.page = 1
        this.folder = id === null ? null : data.folder
        this.entries = id === null ? [] : data.files
        if (id === null) this.roots = data
        this.prefix = path
        const busy = id === null ? data.some(f => f.busy) : data.folder.busy
        if (!busy && this.prefix && !this.entries.some(e => e.path.startsWith(this.prefix))) this.prefix = ''
        if (poll) this.$emit('changed')
        if (busy) this.timer = setTimeout(() => this.open(id, this.prefix, true), 2000)
      } catch (e) { this.error = e.message }
      finally { if (this.serial === serial) this.loading = false }
    },
    back() {
      if (!this.prefix) return this.open(null)
      this.prefix = this.crumbs.length === 1 ? '' : this.crumbs.slice(0, -1).join('/') + '/'
    },
    async ask(text, title, initial = '') {
      try {
        const result = await this.$prompt(text, title, { inputValue: initial, inputPattern: /\S/, inputErrorMessage: '请输入名称', confirmButtonText: '确定', cancelButtonText: '取消' })
        return result.value.trim()
      } catch (_) { return '' }
    },
    async makeDir() {
      const name = await this.ask('请输入文件夹名称', '新建文件夹')
      if (name) await this.edit('mkdir', this.prefix + name.replace(/\/+$/, '') + '/')
    },
    async rename(item) {
      const to = await this.ask('填写相对根目录的路径，可同时移动并改名', '移动 / 改名', item.path)
      if (to && to !== item.path) await this.edit('move', item.path, to.replace(/\/+$/, '') + (item.dir ? '/' : ''))
    },
    async remove(item) {
      const note = '确认删除「' + item.name + '」' + (item.dir ? '和里面的全部文件' : '') + '？'
      await this.edit('delete', item.path, null, note)
    },
    clean(folder, action) {
      const warning = action === 'trim'
        ? '只删除「' + folder.name + '」的上一版，释放 ' + this.bytes(folder.previousBytes) + '。当前文件不变，之后无法回退。'
        : '确认清空「' + folder.name + '」？当前文件与上一版都将删除，无法恢复。' + (folder.online ? '网站将下线。' : '') + '域名解析不变。'
      this.edit(action, null, null, warning, folder)
    },
    async run(f, warning, operation) {
      if (this.saving || this.stopped) return
      if (warning) {
        try { await this.$modal.confirm(warning) } catch (_) { return }
      }
      if (this.stopped) return
      this.error = ''
      this.saving = true
      try {
        await operation()
        if (this.stopped) return
        this.editor = false
        this.$modal.msgSuccess('已提交，处理完成后自动刷新')
        await this.refresh()
        this.$emit('changed')
      } catch (e) { this.error = e.message }
      finally { this.saving = false }
    },
    async edit(action, path, to, warning = '', f = this.folder) {
      const publish = f.online && !['trim', 'clear'].includes(action)
      if (publish) warning += '本次修改将在安全审核通过后更新线上网站，确认继续？'
      await this.run(f, warning, () => pagesRequest('/folders/' + f.recordId + '/edit', 'post', { stamp: f.stamp, action, path, to, confirm: true, publish }))
    },
    async publish() {
      const f = this.folder
      const record = this.projects.find(p => p.recordId === f.recordId)
      if (!record) { this.error = '请刷新后确认解析状态'; return }
      await this.run(f, '确认将 ' + f.name + ' 目录下的全部文件提交审核？通过后网站将公开访问。', () =>
        pagesRequest('/records/' + f.recordId + '/restore?revision=' + record.revision, 'post'))
    },
    async blob(item) {
      const f = this.folder
      const blob = await pagesRequest('/folders/' + f.recordId + '/download', 'post', { path: item.path, stamp: f.stamp }, { responseType: 'blob', timeout: 120000, headers: { repeatSubmit: false } })
      if (!(blob instanceof Blob) || !blob.type.includes('octet-stream') || blob.size !== item.size) throw new Error('文件读取失败，请刷新后重试')
      return blob
    },
    async download(item) {
      try {
        const url = URL.createObjectURL(await this.blob(item))
        const link = document.createElement('a')
        link.href = url
        link.download = item.name
        link.click()
        setTimeout(() => URL.revokeObjectURL(url), 30000)
      } catch (e) { this.error = e.message }
    },
    async writeText(item) {
      this.error = ''
      this.editing = Boolean(item)
      this.filename = item ? item.name : ''
      this.content = ''
      this.loading = true
      try {
        if (item) this.content = new TextDecoder('utf-8', { fatal: true }).decode(await (await this.blob(item)).arrayBuffer())
        if (!this.stopped) this.editor = true
      } catch (e) { this.error = '请下载文件后检查内容和编码，在线编辑需要 UTF-8 文本。' }
      finally { this.loading = false }
    },
    async saveText() {
      if (!this.filename.trim() || this.filename.includes('/')) { this.error = '请填写有效文件名'; return }
      await this.upload([{ file: new Blob([this.content]), path: this.prefix + this.filename.trim() }], this.editing)
    },
    pick(event) {
      const input = event.target
      const entries = Array.from(input.files || []).map(file => ({ file, path: this.prefix + (file.webkitRelativePath ? file.webkitRelativePath.split('/').slice(1).join('/') : file.name) }))
      input.value = ''
      if (entries.length) this.upload(entries)
    },
    async upload(entries, editing = false) {
      if (entries.length > 4096 || entries.reduce((sum, e) => sum + e.file.size, 0) > 100000000) { this.error = '最多 4096 个文件，共 100 MB'; return }
      const f = this.folder
      const names = new Set(this.entries.map(e => e.path))
      const replace = entries.filter(e => names.has(e.path)).length
      let note = replace && !editing ? '将替换 ' + replace + ' 个同名文件。' : ''
      if (f.online) note += '安全审核通过后将更新线上网站，确认继续？'
      const encoder = new TextEncoder()
      const parts = [new Uint8Array([66, 89, 80, 49, entries.length >> 8, entries.length & 255])]
      for (const e of entries) {
        const name = encoder.encode(e.path)
        if (!name.length || name.length > 240 || e.path.split('/').some(n => !n || n.startsWith('.') || n === 'node_modules')) { this.error = '请排除隐藏文件、过长路径和依赖目录'; return }
        const header = new DataView(new ArrayBuffer(6))
        header.setUint16(0, name.length)
        header.setUint32(2, e.file.size)
        parts.push(header.buffer, name, e.file)
      }
      await this.run(f, note, async () => {
        const data = new Blob(parts, { type: 'application/octet-stream' })
        const nonce = Array.from(crypto.getRandomValues(new Uint8Array(16)), b => b.toString(16).padStart(2, '0')).join('')
        for (let offset = 0; offset < data.size; offset += 4194304) {
          const end = Math.min(offset + 4194304, data.size)
          const headers = { 'Content-Type': data.type, repeatSubmit: false, 'X-Pages-Stamp': f.stamp, 'X-Pages-Upload': nonce,
            'X-Pages-Offset': String(offset), 'X-Pages-Total': String(data.size), 'X-Pages-Publish': f.online ? '1' : '0', 'X-Pages-Overwrite': replace ? '1' : '0' }
          const result = await pagesRequest('/folders/' + f.recordId + '/upload', 'post', data.slice(offset, end, data.type), { timeout: 120000, headers })
          if (end < data.size && result.received !== end) throw new Error('分片上传未完成，请重试')
        }
      })
    }
  }
}
</script>
