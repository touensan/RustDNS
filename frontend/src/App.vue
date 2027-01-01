<template>
  <div id="app">
    <router-view />
    <table-view-switch />
    <theme-picker />
  </div>
</template>

<script>
import ThemePicker from "@/components/ThemePicker"
import { getPublicPortal } from '@/api/dnsr1/portal'
import { applySeoForRoute } from '@/utils/seo'

export default {
  name: "App",
  components: { ThemePicker },
  created() {
    getPublicPortal().then(response => {
      const data = response.data || {}
      this.$store.dispatch('settings/applySiteInfo', data.site || {})
      this.$nextTick(() => applySeoForRoute(this.$route, this.$store.state.settings))
    }).catch(() => {})
  }
}
</script>
<style scoped>
#app .theme-picker {
  display: none;
}
</style>
