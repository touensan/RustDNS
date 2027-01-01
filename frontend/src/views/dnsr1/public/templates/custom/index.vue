<template>
  <div class="custom-home-shell">
    <iframe
      v-if="html"
      :srcdoc="html"
      title="自定义首页"
      sandbox="allow-forms allow-scripts allow-popups allow-top-navigation-by-user-activation"
      referrerpolicy="no-referrer"
    />
    <div v-else class="empty-custom-home">
      <i class="el-icon-document" />
      <h1>尚未上传首页 HTML</h1>
      <p>请让管理员进入“系统配置 → 站点样式”，上传或粘贴 HTML 后保存。</p>
      <button type="button" @click="go(actions.loginUrl || '/login')">进入管理后台</button>
    </div>
  </div>
</template>

<script>
export default {
  name: 'CustomPortalTemplate',
  props: {
    site: { type: Object, default: () => ({}) },
    actions: { type: Object, default: () => ({}) }
  },
  computed: { html() { return String(this.site.portalCustomHtml || '').trim() } },
  methods: { go(path) { if (path) this.$router.push(path).catch(() => {}) } }
}
</script>

<style scoped>
.custom-home-shell, iframe { width: 100%; min-height: 100vh; border: 0; display: block; background: var(--brand-surface); }
.empty-custom-home { min-height: 100vh; display: flex; align-items: center; justify-content: center; flex-direction: column; padding: 32px; color: var(--brand-text); text-align: center; background: var(--brand-gradient-soft); }
.empty-custom-home i { font-size: 46px; color: var(--brand-primary); }.empty-custom-home h1 { margin: 22px 0 10px; }.empty-custom-home p { color: var(--brand-muted); }.empty-custom-home button { margin-top: 18px; padding: 12px 20px; border: 0; border-radius: 9px; color: var(--brand-on-primary); background: var(--brand-gradient); cursor: pointer; }
</style>
