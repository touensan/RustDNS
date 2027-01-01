<template>
  <div class="portal-gateway">
    <div v-if="loading" class="portal-loading">
      <i class="el-icon-loading" />
      <span>正在载入</span>
    </div>
    <component
      v-else
      :is="templateComponent"
      :site="site"
      :stats="stats"
      :actions="actions"
      :features="features"
      :notices="notices"
      :template-meta="templateMeta"
      :preview="isPreview"
      :logged-in="loggedIn"
    />
  </div>
</template>

<script>
import { getToken } from '@/utils/auth'
import { getPublicPortal, recordPublicVisit } from '@/api/dnsr1/portal'
import { applyBrandTheme } from '@/utils/brandTheme'
import { resolvePortalTemplate } from './templates/registry'

export default {
  name: 'Dnsr1Public',
  data() {
    return {
      loading: true,
      site: {},
      stats: {},
      actions: {},
      features: [],
      notices: [],
      templateMeta: {}
    }
  },
  computed: {
    isPreview() {
      return !!(this.$route.meta && this.$route.meta.preview)
    },
    loggedIn() {
      return !!getToken()
    },
    templateComponent() {
      return resolvePortalTemplate(this.templateMeta.code).component
    }
  },
  created() {
    this.loadPortal()
  },
  methods: {
    loadPortal() {
      this.loading = true
      getPublicPortal().then(response => {
        const data = response.data || {}
        this.site = data.site || {}
        applyBrandTheme(this.site)
        this.stats = data.stats || {}
        this.actions = data.actions || {}
        this.features = data.features || []
        this.notices = data.notices || []
        this.templateMeta = data.template || {}
        if (!this.isPreview && String(this.site.portalEnabled) !== '1') {
          this.$router.replace('/login')
          return
        }
        this.recordVisit()
      }).catch(() => {
        if (!this.isPreview) {
          this.$router.replace('/login')
        }
      }).finally(() => {
        this.loading = false
      })
    },
    recordVisit() {
      recordPublicVisit({
        path: this.$route.fullPath,
        templateCode: this.templateMeta.code || this.site.portalTemplate || 'default'
      }).catch(() => {})
    }
  }
}
</script>

<style scoped>
.portal-gateway {
  min-height: 100vh;
  background:
    radial-gradient(circle at 8% 4%, rgba(var(--brand-primary-rgb), .08), rgba(var(--brand-surface-rgb), 0) 34%),
    var(--brand-background);
}
.portal-loading {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  color: var(--brand-text);
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", "Helvetica Neue", "PingFang SC", "Microsoft YaHei", Arial, sans-serif;
  font-weight: 800;
}
</style>
