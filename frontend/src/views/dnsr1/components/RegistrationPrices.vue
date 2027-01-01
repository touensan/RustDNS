<template>
  <section class="svc-prices no-card-table">
    <div class="svc-heading">
      <div>
        <h2>后缀价格</h2>
        <p>按最低注册年限列出总价，续费价仅供参考。</p>
      </div>
      <el-button type="text" icon="el-icon-refresh" :loading="busy" @click="$emit('refresh')">刷新</el-button>
    </div>
    <div class="svc-filters">
      <el-input v-model.trim="keyword" clearable prefix-icon="el-icon-search" size="small" placeholder="查找后缀，如 com 或 co.uk" aria-label="查找后缀" />
      <el-select v-model="sale" size="small" aria-label="销售状态">
        <el-option v-for="[key,title] in sales" :key="key" :label="title" :value="key" />
      </el-select>
      <el-select v-model="sort" size="small" aria-label="价格排序">
        <el-option v-for="[key,title] in sorts" :key="key" :label="title" :value="key" />
      </el-select>
      <el-button type="text" size="small" icon="el-icon-refresh-left" @click="reset">重置</el-button>
    </div>
    <div class="svc-chips" role="group" aria-label="后缀条件">
      <button v-for="[key,title] in groups" :key="key" type="button" :aria-pressed="group === key" @click="group = key">{{ title }}</button>
    </div>
    <div class="svc-results-head">
      <strong>共 {{ matches.length }} 项</strong>
      <span>{{ start }}–{{ start ? start + visible.length - 1 : 0 }} 项</span>
    </div>
    <el-table :data="visible" :key="'prices' + mobile" row-key="suffix" empty-text="没有符合条件的后缀" class="svc-table">
      <el-table-column label="后缀" :min-width="mobile ? 78 : 134">
        <template slot-scope="{row}">
          <strong class="svc-suffix">.{{ row.label || row.suffix }}</strong>
          <small v-if="row.label && row.label !== row.suffix">{{ row.suffix }}</small>
          <small v-if="row.documents">可能需补件</small>
          <small v-if="row.trustee">含当地代理</small>
        </template>
      </el-table-column>
      <el-table-column :label="mobile ? '注册 / 续费参考' : '注册总价'" :min-width="mobile ? 126 : 145">
        <template slot-scope="{row}">
          <template v-if="row.saleState === 'OPEN'">
            <b class="svc-price">{{ termPrice(row.retail, row.years) }}</b>
            <small v-if="mobile">续 {{ termPrice(row.renewal, row.renewalYears) }}</small>
          </template>
          <span v-else>—</span>
        </template>
      </el-table-column>
      <el-table-column v-if="!mobile" label="续费参考" min-width="145">
        <template slot-scope="{row}">{{ row.saleState === 'OPEN' ? termPrice(row.renewal, row.renewalYears) : '—' }}</template>
      </el-table-column>
      <el-table-column label="操作" align="right" :width="mobile ? 76 : 110">
        <template slot-scope="{row}">
          <small v-if="row.saleState !== 'OPEN'">{{ row.saleState === 'CLOSED' ? '上游停售' : '暂无报价' }}</small>
          <el-button v-else type="text" size="small" :disabled="busy" @click="$emit('choose',row)">查域名 <i class="el-icon-right" /></el-button>
        </template>
      </el-table-column>
    </el-table>
    <pagination v-if="matches.length" :total="matches.length" :page.sync="page" :limit.sync="limit"
      :page-sizes="[10, 20, 30, 50, 100]" :pager-count="mobile ? 5 : 7" class="svc-pagination" />
    <el-button v-else-if="offers.length" type="text" @click="reset">清空筛选条件</el-button>
  </section>
</template>

<script>
export default {
  name: 'RegistrationPrices',
  props: { offers: Array, mobile: Boolean, busy: Boolean, termPrice: Function },
  data() {
    return {
      keyword: '', sale: 'all', group: 'all', sort: 'default', page: 1, limit: 10,
      sales: [['all', '全部状态'], ['OPEN', '可查询'], ['NO_PRICE', '暂无报价'], ['CLOSED', '上游停售']],
      sorts: [['default', '推荐排序'], ['retail', '注册价从低到高'], ['high', '注册价从高到低'], ['renewal', '续费价从低到高'], ['az', '后缀 A–Z']],
      groups: [['all', '全部后缀'], ['budget', '注册 ¥50 内'], ['multi', '多年起注'], ['compound', '复合后缀'], ['idn', '国际化后缀'], ['extra', '补件或代理']]
    }
  },
  computed: {
    matches() {
      const term = this.keyword.toLowerCase().replace(/^\./, '')
      const exact = o => !!term && (o.suffix === term || o.label === term)
      const rows = this.offers.filter(o => {
        if (this.sale !== 'all' && this.sale !== o.saleState) return false
        if (!o.suffix.includes(term) && !(o.label || '').toLowerCase().includes(term)) return false
        if (this.group === 'budget') return o.saleState === 'OPEN' && o.retail > 0 && o.retail <= 50
        if (this.group === 'multi') return o.years > 1
        if (this.group === 'compound') return o.suffix.includes('.')
        if (this.group === 'idn') return /(^|\.)xn--/.test(o.suffix)
        if (this.group === 'extra') return o.documents || o.trustee
        return true
      })
      return rows.sort((a,b) => {
        if (this.sort === 'default') return Number(exact(b)) - Number(exact(a))
        if (this.sort === 'az') return a.suffix.localeCompare(b.suffix)
        const key = this.sort === 'high' ? 'retail' : this.sort
        const priced = o => o.saleState === 'OPEN' && o[key] > 0
        if (!priced(a) || !priced(b)) return Number(priced(b)) - Number(priced(a))
        return this.sort === 'high' ? b[key] - a[key] : a[key] - b[key]
      })
    },
    start() { return this.matches.length ? (this.page - 1) * this.limit + 1 : 0 },
    visible() { return this.matches.slice(this.start - 1, this.start - 1 + this.limit) }
  },
  watch: {
    keyword: 'first', group: 'first', sale: 'first', sort: 'first', limit: 'first',
    offers() { this.page = Math.min(this.page, Math.ceil(this.matches.length / this.limit) || 1) }
  },
  methods: {
    first() { this.page = 1 },
    reset() { this.keyword = ''; this.sale = this.group = 'all'; this.sort = 'default'; this.first() }
  }
}
</script>
