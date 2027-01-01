<template>
  <div class="table-view-home">
    <!-- Moved in front of the page's table, so it never covers rows or paging. -->
    <div v-show="visible" ref="bar" class="table-view-switch" role="group" aria-label="显示方式">
      <button type="button" :aria-pressed="String(mode === 'card')" @click="changeMode('card')"><i class="el-icon-s-grid" />卡片</button>
      <button type="button" :aria-pressed="String(mode === 'list')" @click="changeMode('list')"><i class="el-icon-tickets" />列表</button>
    </div>
  </div>
</template>

<script>
import { getTableViewMode, setTableViewMode, tableOnPage } from '@/utils/tableViewMode'

export default {
  name: 'TableViewSwitch',
  data() {
    return { mode: getTableViewMode(), visible: false }
  },
  watch: {
    $route() {
      this.$nextTick(this.syncState)
    }
  },
  mounted() {
    this.syncState()
    this.observer = new MutationObserver(this.syncState)
    this.observer.observe(document.body, { childList: true, subtree: true })
    window.addEventListener('resize', this.syncState)
    window.addEventListener('dnsr1-table-view-change', this.handleModeChange)
  },
  beforeDestroy() {
    this.observer.disconnect()
    this.$refs.bar.remove()
    window.removeEventListener('resize', this.syncState)
    window.removeEventListener('dnsr1-table-view-change', this.handleModeChange)
  },
  methods: {
    changeMode(mode) {
      setTableViewMode(mode)
    },
    handleModeChange(event) {
      this.mode = event.detail.mode
    },
    syncState() {
      const table = window.innerWidth <= 768 && !this.hideOnRoute() ? tableOnPage() : null
      this.visible = !!table
      if (table && this.$refs.bar.nextElementSibling !== table) table.parentNode.insertBefore(this.$refs.bar, table)
    },
    hideOnRoute() {
      const { path = '', query = {}} = this.$route || {}
      const tab = query.tab
      if (path === '/account/exchange' || path === '/user-exchange' || (path.startsWith('/account/') && tab === 'rewards')) return true
      return path.indexOf('/account') === 0 && ['dashboard', 'realname', 'recharge', 'domains'].includes(tab || 'dashboard')
    }
  }
}
</script>
