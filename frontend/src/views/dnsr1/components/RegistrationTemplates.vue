<template>
  <section class="reg-book">
    <div class="svc-heading">
      <h2>注册模板 <small>{{ items.length }} 份</small></h2>
      <el-button type="primary" icon="el-icon-plus" :disabled="busy || !!working" @click="$emit('edit')">新增模板</el-button>
    </div>
    <p>无需购买域名即可提交联系人资料。注册局要求的材料按域名单独审核。</p>
    <div v-if="!items.length" class="svc-guide-grid">
      <div><i class="el-icon-location-outline" /><h3>选择地区</h3><p>搜索国家或地区，按当地示例填写地址，电话区号自动带入。</p></div>
      <div><i class="el-icon-postcard" /><h3>保存并选用</h3><p>为不同持有人分别命名，购买时选择对应模板。</p></div>
      <div><i class="el-icon-message" /><h3>跟进审核</h3><p>提交注册后，在这里查看补件和邮箱验证进度。</p></div>
    </div>
    <el-input v-if="items.length > 4" v-model="query" placeholder="查找名称、持有人或域名" prefix-icon="el-icon-search" clearable @input="page = 1" />
    <p v-if="!ready && !busy" class="reg-warn">注册商暂不可用，已保存的模板仍可查看。</p>
    <p v-if="error" class="reg-warn" role="status">{{ error }}</p>
    <div class="reg-list">
      <article v-for="item in visible" :key="item.id">
        <div class="svc-row reg-contact-title">
          <h3>{{ item.title }}</h3>
          <el-tag size="small" :type="item.phase[1]">{{ item.phase[0] }}</el-tag>
        </div>
        <p>{{ item.contact.lastName }} {{ item.contact.firstName }} · {{ country(item.contact.country) }} · {{ item.contact.city }}</p>
        <p>{{ item.contact.email }}</p>
        <div class="reg-contact">
          <template v-if="item.sync && item.sync.status === 'SYNCED'">
            <div class="reg-contact-line">
              <el-tag size="small" :type="item.mail[1]">{{ item.mail[0] }}</el-tag>
              <span>联系人 {{ item.sync.reference }}</span>
            </div>
            <p v-if="item.sync.detail" role="status">{{ item.sync.detail }}</p>
            <p v-else-if="item.sync.email === 'PENDING'">请查收注册商邮件，点击链接完成验证。</p>
            <p v-else-if="item.sync.email === 'EXPIRED'">原链接已过期，请重新发送验证邮件。</p>
            <p v-else-if="item.sync.email === 'NO_PENDING'">注册商当前没有待验证记录。注册域名后可能还需验证。</p>
            <div class="reg-contact-line reg-contact-buttons">
              <el-button type="text" icon="el-icon-refresh" :disabled="disabled" :loading="working === item.id && operation === 'refresh'"
                @click="contact(item,'refresh')">刷新状态</el-button>
              <el-button v-if="item.sync.canResend" type="text" icon="el-icon-message"
                :loading="working === item.id && operation === 'resend'" :disabled="disabled || wait(item) > 0" @click="contact(item,'resend')">
                {{ wait(item) ? wait(item) + ' 秒后可重发' : '重发验证邮件' }}
              </el-button>
            </div>
            <small v-if="item.sync.checkedAt">上次核对 {{ date(item.sync.checkedAt) }}</small>
          </template>
          <template v-else>
            <p role="status">{{ (item.sync && item.sync.detail) || '已保存在本站。提交后可在注册时复用联系人。' }}</p>
            <el-button v-if="item.sync && item.sync.status === 'BUSY'" type="text" icon="el-icon-refresh"
              :disabled="disabled" @click="reload(item)">刷新状态</el-button>
            <el-button v-else type="primary" plain size="small" icon="el-icon-upload2" :loading="working === item.id"
              :disabled="disabled" @click="contact(item, item.uncertain ? 'retry' : 'submit')">
              {{ item.uncertain ? '核对后重新提交' : item.sync ? '重新提交资料' : '提交资料' }}
            </el-button>
          </template>
        </div>
        <div v-if="item.current.length" class="reg-domains">域名审核 · {{ item.current.length }}</div>
        <div v-for="row in item.current" :key="row.orderNo" class="reg-review">
          <div class="svc-row"><router-link :to="{path:'/account/registration/orders', query:{ registrationOrder: row.orderNo }}">{{ row.domain }}</router-link>
            <el-button v-if="row.refreshable" type="text" icon="el-icon-refresh" :loading="refreshing === row.orderNo" :disabled="!!refreshing" @click="sync(row)">刷新</el-button>
          </div>
          <template v-if="row.refreshable">
            <div class="reg-badges">
              <el-tag v-for="label in status(row)" :key="label[0]" :type="label[1]" size="small">{{ label[0] }}</el-tag>
            </div>
            <p v-if="['REJECTED','REQUIRED','EXPIRED'].includes(row.documentState)">请联系平台客服，按注册商要求补交材料。</p>
            <p v-if="row.emailState === 'PENDING'">请查收注册商邮件，打开验证链接。</p>
            <small v-if="row.checkedAt">上次核对 {{ date(row.checkedAt) }}</small>
            <small v-else>等待查询注册商</small>
            <small v-if="row.attemptAt > row.checkedAt && refreshing !== row.orderNo"> · 暂无新结果</small>
          </template>
          <p v-else>{{ pending[row.state] || '待核对注册结果' }}</p>
        </div>
        <p v-if="item.previous">另有 {{ item.previous }} 份订单使用旧版资料，<router-link to="/account/registration/orders">查看订单</router-link></p>
        <footer>
          <el-button type="text" icon="el-icon-edit" :disabled="busy || !!working" @click="$emit('edit', item)">编辑</el-button>
          <el-button type="text" :disabled="busy || !!working" @click="$emit('remove', item)">删除模板</el-button>
          <router-link :to="{path:'/account/registration/search',query:{template:item.id}}">选用去注册 <i class="el-icon-right" /></router-link>
        </footer>
      </article>
    </div>
    <p v-if="items.length && !filtered.length">没有匹配的注册模板</p>
    <pagination v-if="filtered.length > 10" class="svc-pagination" :total="filtered.length" :page.sync="page" :limit.sync="limit" :auto-scroll="false" />
  </section>
</template>
<script>
import { countries } from '@/utils/registrationRegions'
const phases = {
  SYNCED: ['已同步注册商','success'], FAILED: ['资料提交失败','danger'], UNKNOWN: ['结果待核对','warning'],
  STALE: ['需重新提交','warning'], BUSY: ['处理中','info']
}
const docs = {
  REQUIRED: ['待补件','warning'], PENDING: ['资料审核中','warning'], APPROVED: ['注册资料已通过','success'], REJECTED: ['资料已退回','danger'],
  EXPIRED: ['材料已过期','danger'], CANCELLED: ['审核已取消','info'], FILES_APPROVED: ['已交材料通过','success'],
  NOT_REQUIRED: ['无需补件','info'], UNAVAILABLE: ['资料查询失败','warning']
}
const mail = {
  VERIFIED: ['邮箱已验证','success'], PENDING: ['邮箱待验证','warning'], PROCESSING: ['验证处理中','warning'],
  NO_PENDING: ['暂无待验证邮件','info'], CANCELLED: ['验证已取消','info'], EXPIRED: ['验证链接已过期','danger'],
  LIMITED: ['验证需联系客服','danger'], UNAVAILABLE: ['邮箱查询失败','warning']
}
export default {
  name: 'RegistrationTemplates',
  props: { ready: Boolean, items: Array, reviews: Array, busy: Boolean, load: Function, date: Function },
  data() {
    return { working: '', operation: '', clock: Date.now(), ticker: null, query: '', page: 1, limit: 10, refreshing: '', error: '', timer: null, pending: {
      UNPAID: '待支付，尚未提交', QUEUED: '已付款，待发起注册', SUBMITTING: '正在提交注册', LATE: '付款待核对'
    } }
  },
  computed: {
    disabled() { return this.busy || !this.ready || !!this.working },
    filtered() {
      return this.items.map(t => {
        const orders = this.reviews.filter(r => r.id === t.id)
        const current = orders.filter(r => r.version === t.version)
        return { ...t, current, previous: orders.length - current.length,
          phase: phases[t.sync && t.sync.status] || ['已保存 · 未同步','info'],
          mail: mail[t.sync && t.sync.email] || ['邮箱状态待确认','info'],
          uncertain: t.sync && t.sync.status === 'UNKNOWN' }
      }).filter(t => [t.title,t.contact.firstName,t.contact.lastName,...t.current.map(r => r.domain)]
        .join(' ').toLowerCase().includes(this.query.trim().toLowerCase()))
    },
    visible() { return this.filtered.slice((this.page-1)*this.limit,this.page*this.limit) }
  },
  watch: { filtered(list) { if (this.page > Math.ceil(list.length/this.limit)) this.page = 1 } },
  mounted() {
    this.poll()
    this.timer = setInterval(this.poll, 15000)
    this.ticker = setInterval(() => { this.clock = Date.now() }, 1000)
  },
  beforeDestroy() { clearInterval(this.timer); clearInterval(this.ticker) },
  methods: {
    wait(item) { return Math.max(0, Math.ceil((item.sync.resendAfter - this.clock) / 1000)) },
    async reload(item) {
      if (this.working) return
      this.working = item.id
      try {
        const data = await this.load('/profile')
        const found = data.templates.find(t => t.id === item.id && t.version === item.version)
        if (!found) throw new Error()
        this.$emit('contact', found)
        this.error = ''
      } catch (_) { this.error = '模板已变化或暂时无法读取，请刷新页面。' }
      finally { this.working = '' }
    },
    async contact(item, op, auto = false) {
      if (this.disabled) return
      const send = op === 'resend'
      const query = op === 'refresh'
      if (!query) {
        const notice = send ? '将向 ' + item.contact.email + ' 重发注册商验证邮件。'
          : (op === 'retry' ? '上次提交结果未知，重复提交可能创建多个联系人。请先向客服确认未创建。' : '') +
            '将把「' + item.title + '」的姓名、邮箱、电话和地址提交给注册商，可能收到验证邮件。不会购买域名或扣费。'
        try {
          await this.$confirm(notice, send ? '重发验证邮件' : '提交联系人资料', {
            type: 'warning', confirmButtonText: send ? '确认重发' : op === 'retry' ? '已核对，重新提交' : '确认提交',
            cancelButtonText: '取消', customClass: 'reg-contact-confirm'
          })
        } catch (_) { return }
      }
      if (this.disabled) return
      this.working = item.id
      this.operation = op
      try {
        const sync = await this.load('/profile/templates/' + item.id + '/contact/' + op,
          { version: item.version, consent: !query })
        this.clock = Date.now()
        this.$emit('contact', { id: item.id, version: item.version, sync })
        this.error = ''
      } catch (e) {
        this.error = typeof e === 'string' ? e : '暂时无法确认结果，请先刷新页面核对。'
        if (!auto) this.$message.error(this.error)
      } finally { this.working = ''; this.operation = '' }
    },
    country(code) { return (countries.find(c => c.code === code) || {}).name || code },
    status(r) { return [docs[r.documentState] || ['审核结果待确认','info'], mail[r.emailState] || ['邮箱状态待确认','info']] },
    poll() {
      if (document.hidden || !this.$el.isConnected || this.busy || this.refreshing) return
      const next = this.visible.filter(t => t.sync && t.sync.status === 'SYNCED' &&
        ['PENDING','PROCESSING','UNAVAILABLE','UNKNOWN'].includes(t.sync.email) && Date.now() - t.sync.checkedAt >= 30000)
        .sort((a,b) => a.sync.checkedAt - b.sync.checkedAt)[0]
      if (!this.disabled) {
        const ongoing = this.visible.find(t => t.sync && t.sync.status === 'BUSY')
        if (ongoing) this.reload(ongoing)
        else if (next) this.contact(next,'refresh',true)
      }
      const rows = this.visible.flatMap(t => t.current)
      const due = rows.filter(r => r.refreshable && Date.now() - r.attemptAt >= 30000 &&
        (!['APPROVED','NOT_REQUIRED'].includes(r.documentState) || !['VERIFIED','NO_PENDING'].includes(r.emailState)))
        .sort((a,b) => a.attemptAt-b.attemptAt)
      if (due.length) this.sync(due[0], true)
      else if (rows.some(r => !r.refreshable)) this.sync(null, true)
    },
    async sync(row, auto) {
      if (this.refreshing) return
      if (!auto && Date.now() - row.attemptAt < 30000) return this.$message.info('刚刚已核对，请稍后再刷新')
      this.refreshing = row ? row.orderNo : 'local'
      try {
        this.$emit('reviews', await this.load('/profile/reviews' + (row ? '/' + row.orderNo : ''), row ? {} : null))
        this.error = ''
      } catch (_) { this.error = '未能更新审核进度，保留上次结果，请稍后刷新。' }
      finally { this.refreshing = '' }
    }
  }
}
</script>
