<template>
  <div class="svc-search">
    <div class="svc-split">
      <section class="svc-sky">
        <svg class="svc-planet" viewBox="0 0 192 110" fill="none" aria-hidden="true">
          <defs>
            <linearGradient id="dnsOcean" x1="0" x2="1" y1="0" y2="1">
              <stop stop-color="#cdd1d6"/><stop offset="1" stop-color="#45494f"/>
            </linearGradient>
          </defs>
          <circle cx="112" cy="55" r="52" stroke="#cdd1d6" stroke-dasharray="3 5"/>
          <path d="M37 78C22 67 72 33 131 25C167 20 182 26 180 33" stroke="#cdd1d6" stroke-width="1.7" />
          <g transform="rotate(-18 112 55)">
            <circle cx="112" cy="55" r="39" fill="url(#dnsOcean)"/>
            <g stroke="white" stroke-width="1.5" opacity=".8">
              <ellipse cx="112" cy="55" rx="20" ry="39"/>
              <path d="M112 16v78M73 55h78M80 33q32 12 64 0M80 77q32-12 64 0"/>
            </g>
          </g>
          <path d="M35 74C35 94 160 60 179 36" stroke="#45494f" stroke-width="2.5" stroke-linecap="round"/>
          <circle cx="56" cy="38" r="4" fill="#ffb448"/><circle cx="161" cy="82" r="3" fill="#45494f"/>
          <path d="m138 64 25 9-10 4 6 10-5 3-6-10-6 7z" fill="#45494f" stroke="white" stroke-width="2" stroke-linejoin="round"/>
        </svg>
        <h2>白云一级域名注册</h2>
        <p>{{ openCount ? '可查 ' + openCount + ' 种后缀' : '查询域名可用性' }} · 付款后预计 24 小时内完成</p>
        <div class="svc-mode">
          <button v-for="kind in ['single','batch']" :key="kind" type="button" :aria-pressed="mode === kind" :disabled="busy" @click="change(kind)">{{ kind === 'single' ? '单个查询' : '批量查询' }}</button>
        </div>
        <form v-if="mode === 'single'" class="svc-query" @submit.prevent="submit">
          <input ref="nameQuery" v-model.trim="query" aria-label="查询域名" :disabled="busy" maxlength="253" inputmode="url"
            :placeholder="suffix ? '输入名称' : mobile ? '名称或完整域名' : '输入名称或完整域名，如 mysite 或 mysite.com'"
            autocapitalize="off" autocomplete="off" spellcheck="false" @input="reset" />
          <button v-if="suffix" type="button" class="svc-selected" title="取消指定后缀" :disabled="busy" @click="choose(null)">.{{ suffix }} <i class="el-icon-close" /></button>
          <button class="svc-submit" :disabled="busy || !query || retry > 0"><i :class="busy ? 'el-icon-loading' : 'el-icon-search'" /> {{ retry ? retry + ' 秒' : '查询' }}</button>
        </form>
        <form v-else class="svc-batch" @submit.prevent="submit">
          <el-input v-model="batch" type="textarea" :rows="4" resize="vertical" aria-label="批量查询" :disabled="busy" :maxlength="2048"
            :placeholder="'每行一个完整域名，最多 8 个\nmysite.com\nmysite.xyz'" @input="reset" />
          <div class="svc-row">
            <span>已输入 {{ names.length }} / 8 个</span>
            <el-button type="primary" size="small" :loading="busy" :disabled="!names.length || names.length > 8 || retry > 0" @click="submit">{{ retry ? retry + ' 秒' : '批量查询' }}</el-button>
          </div>
        </form>
        <p v-if="mode === 'single'" class="svc-hint"><i class="el-icon-info" /> {{ suffix ? '已指定后缀，点击 × 可取消。' : '只输入名称，可以同时比较多个后缀。' }}</p>
      </section>
      <aside class="svc-side">
        <router-link v-for="link in links" :key="link.key" :to="link.to">
          <i :class="'el-icon-' + link.icon" /><span>{{ link.label }}</span>
          <strong>{{ summary[link.key] == null ? '—' : summary[link.key] }}</strong><i class="el-icon-arrow-right" />
        </router-link>
      </aside>
    </div>
    <el-alert v-if="message" type="warning" :closable="false" :title="message" show-icon />
    <template v-if="results.length">
      <div class="svc-heading">
        <h3>查询结果 <small>{{ availableCount }} 个可注册</small></h3>
        <el-checkbox v-model="onlyAvailable" :disabled="!availableCount">仅看可注册</el-checkbox>
      </div>
      <el-table :data="onlyAvailable ? availableResults : results" :key="'results' + mobile" row-key="domain" class="svc-table">
        <el-table-column label="域名" :min-width="mobile ? 135 : 160">
          <template slot-scope="{row}">
            <strong>{{ row.domain }}</strong>
            <el-tag v-if="mobile" :type="row.amount ? 'success' : 'info'" size="mini">{{ hitText(row) }}</el-tag>
            <div v-if="mobile && row.amount" class="svc-price">注册 {{ termPrice(row.amount, row.years) }}</div>
            <small v-if="mobile && row.amount">续费参考 {{ termPrice(row.renewal, row.renewalYears) }}</small>
          </template>
        </el-table-column>
        <el-table-column v-if="!mobile" label="注册状态" width="115">
          <template slot-scope="{row}"><el-tag :type="row.amount ? 'success' : 'info'" size="small">{{ hitText(row) }}</el-tag></template>
        </el-table-column>
        <el-table-column v-if="!mobile" label="注册总价" min-width="130">
          <template slot-scope="{row}"><b class="svc-price">{{ row.amount ? termPrice(row.amount, row.years) : '—' }}</b></template>
        </el-table-column>
        <el-table-column v-if="!mobile" label="续费参考" min-width="130">
          <template slot-scope="{row}">{{ row.amount ? termPrice(row.renewal, row.renewalYears) : '—' }}</template>
        </el-table-column>
        <el-table-column label="操作" align="right" :width="mobile ? 100 : 178">
          <template slot-scope="{row}">
            <div class="svc-actions">
              <el-button type="text" size="mini" :disabled="busy" @click="$emit('whois',row.domain)">WHOIS</el-button>
              <el-button v-if="row.amount" type="primary" size="mini" :disabled="busy || !available || retry > 0" @click="$emit('buy',row)">立即注册</el-button>
            </div>
          </template>
        </el-table-column>
      </el-table>
    </template>
    <template v-if="featured.length && !results.length && mode === 'single'">
      <div class="svc-heading">
        <h3>常用后缀</h3>
        <router-link to="/account/registration/prices">全部价格 <i class="el-icon-arrow-right" /></router-link>
      </div>
      <div class="svc-offers">
        <button v-for="o in featured" :key="o.suffix" type="button" :disabled="busy || retry > 0" :aria-pressed="suffix === (o.label || o.suffix)" @click="choose(o)">
          <strong>.{{ o.label || o.suffix }} <i class="el-icon-right" /></strong>
          <b class="svc-price">{{ termPrice(o.retail,o.years) }}</b>
          <small>续费参考 {{ termPrice(o.renewal, o.renewalYears) }}</small>
        </button>
      </div>
    </template>
  </div>
</template>

<script>
const popular = ['com', 'xyz', 'net', 'top', 'org', 'ai']
export default {
  name: 'RegistrationSearch',
  props: {
    mobile: Boolean, busy: Boolean, offers: Array, summary: Object, retry: Number,
    results: Array, available: Boolean, message: String, termPrice: Function, hitText: Function
  },
  data() {
    return {
      mode: 'single', query: '', suffix: '', batch: '', onlyAvailable: false,
      links: [
        { key: 'active', label: '我的域名', icon: 'connection', to: '/account/registration/domains' },
        { key: 'unpaid', label: '待支付', icon: 'wallet', to: '/account/registration/orders?status=UNPAID' },
        { key: 'processing', label: '注册中', icon: 'time', to: '/account/registration/orders?status=processing' }
      ]
    }
  },
  computed: {
    openOffers() { return this.offers.filter(o => o.saleState === 'OPEN' && o.retail > 0) },
    openCount() { return this.openOffers.length },
    featured() {
      const byName = new Map(this.openOffers.map(o => [o.suffix, o]))
      const first = popular.map(s => byName.get(s)).filter(Boolean)
      return first.concat(this.openOffers.filter(o => !popular.includes(o.suffix))).slice(0, 6)
    },
    names() { return [...new Set(this.batch.toLowerCase().split(/[\s,，]+/).filter(Boolean))] },
    availableResults() { return this.results.filter(r => r.amount && r.state === 'AVAILABLE') },
    availableCount() { return this.availableResults.length }
  },
  watch: {
    openOffers: {
      immediate: true,
      handler(list) {
        const picked = list.find(o => o.suffix === this.$route.query.suffix)
        if (picked) this.choose(picked)
      }
    }
  },
  methods: {
    reset() {
      this.onlyAvailable = false
      this.$emit('reset')
      if (this.query.includes('.')) this.suffix = ''
    },
    change(kind) { this.mode = kind; this.reset() },
    choose(offer) {
      this.query = this.query.split('.')[0]
      this.reset()
      this.suffix = offer ? (offer.label || offer.suffix) : ''
      if (this.query && offer) this.submit()
      else this.$nextTick(() => { if (this.$refs.nameQuery) this.$refs.nameQuery.focus() })
    },
    submit() {
      const batch = this.mode === 'batch'
      if (batch && (!this.names.length || this.names.length > 8 || this.names.some(n => !n.includes('.')))) {
        return this.$message.warning('请填写 1 至 8 个完整域名')
      }
      const query = batch ? this.names.join(',') : this.query + (this.suffix ? '.' + this.suffix : '')
      this.onlyAvailable = false
      this.$emit('search', { query, batch })
    }
  }
}
</script>
