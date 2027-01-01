<template>
  <div class="clean-portal">
    <header>
      <button class="brand" type="button" @click="go('/')">
        <img v-if="site.logo" :src="site.logo" alt="">
        <i v-else class="el-icon-connection" />
        <strong>{{ brandName }}</strong>
      </button>
      <div class="header-actions">
        <button class="text-button" type="button" @click="go(actions.loginUrl || '/login')">登录</button>
        <button class="primary-button" type="button" @click="go(primaryUrl)">{{ loggedIn ? '进入控制台' : '免费注册' }}</button>
      </div>
    </header>

    <main>
      <section class="hero">
        <div class="hero-copy">
          <span v-if="preview" class="preview-badge">模板预览</span>
          <p class="eyebrow">DNSR1 DOMAIN SERVICE</p>
          <h1>{{ site.portalSlogan || '域名分发与解析管理，简单一点' }}</h1>
          <p class="lead">{{ site.portalIntro || '从域名选择、解析开通到续费管理，都在一个清楚易懂的控制台里完成。' }}</p>
          <div class="hero-actions">
            <button class="primary-button large" type="button" @click="go(primaryUrl)">{{ loggedIn ? '进入控制台' : '开始使用' }}</button>
            <a class="secondary-button" :href="site.contactImageUrl || '/wx.png'" target="_blank" rel="noopener">联系站长</a>
          </div>
          <div class="trust-row">
            <span><i class="el-icon-circle-check" /> 小白友好</span>
            <span><i class="el-icon-circle-check" /> 状态清晰</span>
            <span><i class="el-icon-circle-check" /> 长期维护</span>
          </div>
        </div>
        <div class="hero-image" :style="heroStyle" role="img" aria-label="站点封面图" />
      </section>

      <section class="feature-section">
        <div class="section-title"><span>核心能力</span><h2>站长需要的功能，放在顺手的位置</h2></div>
        <div class="feature-grid">
          <article v-for="item in cards" :key="item.title">
            <i :class="item.icon" />
            <h3>{{ item.title }}</h3>
            <p>{{ item.text }}</p>
          </article>
        </div>
      </section>

      <section class="cta">
        <div><span>准备好了</span><h2>现在就进入控制台开始配置</h2></div>
        <button class="primary-button large" type="button" @click="go(primaryUrl)">{{ loggedIn ? '进入控制台' : '注册账号' }}</button>
      </section>
    </main>

    <footer><strong>{{ brandName }}</strong><span>{{ site.icp || site.title }}</span></footer>
  </div>
</template>

<script>
import { applySeoForRoute } from '@/utils/seo'

const DEFAULT_HERO = 'https://images.unsplash.com/photo-1558494949-ef010cbdcc31?auto=format&fit=crop&w=1600&q=80'

export default {
  name: 'CleanPortalTemplate',
  props: {
    site: { type: Object, default: () => ({}) },
    actions: { type: Object, default: () => ({}) },
    preview: { type: Boolean, default: false },
    loggedIn: { type: Boolean, default: false }
  },
  computed: {
    brandName() { return this.site.name || 'DNSR1域名分发系统' },
    primaryUrl() { return this.loggedIn ? (this.actions.dashboardUrl || '/account/console') : (this.actions.registerUrl || '/register') },
    heroStyle() { return { backgroundImage: `url('${this.site.portalHeroImage || this.site.bingDailyImage || DEFAULT_HERO}')` } },
    cards() {
      return [
        { icon: 'el-icon-connection', title: '解析管理', text: '创建、修改和查看解析状态，重要结果一目了然。' },
        { icon: 'el-icon-bank-card', title: '套餐续费', text: '余额、套餐和续费入口集中展示，减少来回寻找。' },
        { icon: 'el-icon-warning-outline', title: '风险提醒', text: '遇到配置或业务风险时，用看得懂的中文说明原因。' }
      ]
    }
  },
  mounted() { applySeoForRoute(this.$route, this.site || {}) },
  methods: { go(path) { if (path) this.$router.push(path).catch(() => {}) } }
}
</script>

<style scoped>
.clean-portal { min-height: 100vh; color: var(--brand-text); background: radial-gradient(circle at 8% 5%, rgba(var(--brand-primary-rgb), .075), transparent 31%), linear-gradient(180deg, var(--brand-surface) 0%, var(--brand-background) 62%, var(--brand-surface) 100%); font-family: -apple-system, BlinkMacSystemFont, "PingFang SC", "Microsoft YaHei", sans-serif; }
header, main, footer { width: min(1160px, calc(100% - 40px)); margin: 0 auto; }
header { height: 76px; display: flex; align-items: center; justify-content: space-between; }
.brand, .header-actions { display: flex; align-items: center; gap: 12px; }
.brand { border: 0; background: none; color: inherit; font-size: 18px; cursor: pointer; }
.brand img { width: 36px; height: 36px; object-fit: contain; }
.brand i { font-size: 26px; color: var(--brand-primary); }
button, a { font: inherit; }
.header-actions, .hero-actions { display: flex; gap: 12px; }
.text-button, .primary-button, .secondary-button { border-radius: 10px; padding: 11px 18px; border: 1px solid transparent; cursor: pointer; text-decoration: none; }
.text-button { background: transparent; color: var(--brand-muted); }
.primary-button { color: var(--brand-on-action); background: var(--brand-gradient); box-shadow: 0 12px 30px rgba(var(--brand-action-rgb), .22); }
.primary-button.large, .secondary-button { padding: 14px 22px; }
.secondary-button { color: var(--brand-primary-deep); background: var(--brand-surface); border-color: var(--brand-border); }
.hero { min-height: 560px; display: grid; grid-template-columns: 1.02fr .98fr; gap: 56px; align-items: center; padding: 56px 0 80px; }
.eyebrow, .section-title span, .cta span { color: var(--brand-primary-deep); font-size: 12px; font-weight: 800; letter-spacing: .14em; }
h1 { max-width: 680px; margin: 16px 0 20px; font-size: clamp(40px, 5.2vw, 72px); line-height: 1.04; letter-spacing: -.045em; }
.lead { max-width: 600px; margin: 0 0 28px; color: var(--brand-muted); font-size: 18px; line-height: 1.8; }
.hero-image { position: relative; min-height: 440px; border: 1px solid rgba(var(--brand-surface-rgb), .8); border-radius: 28px; background-position: center; background-size: cover; box-shadow: 0 30px 80px rgba(var(--brand-navigation-rgb), .2); }
.preview-badge { display: inline-flex; margin-bottom: 16px; padding: 6px 10px; border-radius: 999px; color: var(--brand-primary-deep); background: var(--brand-primary-soft); font-size: 12px; font-weight: 700; }
.trust-row { display: flex; flex-wrap: wrap; gap: 18px; margin-top: 28px; color: var(--brand-muted); font-size: 13px; }
.trust-row i { color: var(--brand-accent); }
.feature-section { padding: 78px 0; border-top: 1px solid var(--brand-border); }
.section-title h2, .cta h2 { margin: 10px 0 0; font-size: clamp(28px, 4vw, 44px); }
.feature-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 18px; margin-top: 34px; }
.feature-grid article { padding: 30px; border: 1px solid var(--brand-border); border-radius: 20px; background: rgba(var(--brand-surface-rgb), .88); box-shadow: 0 16px 38px rgba(var(--brand-navigation-rgb), .06); }
.feature-grid article:nth-child(2) i { color: var(--brand-accent); background: var(--brand-accent-soft); }
.feature-grid article:nth-child(3) i { color: var(--brand-highlight); background: var(--brand-highlight-soft); }
.feature-grid i { width: 50px; height: 50px; display: grid; place-items: center; border-radius: 15px; color: var(--brand-primary-deep); background: var(--brand-primary-soft); font-size: 25px; }
.feature-grid h3 { margin: 20px 0 10px; }
.feature-grid p { margin: 0; color: var(--brand-muted); line-height: 1.75; }
.cta { margin: 30px 0 70px; padding: 42px; display: flex; align-items: center; justify-content: space-between; gap: 24px; border-radius: 24px; color: var(--brand-on-navigation); background: var(--brand-gradient-hero); box-shadow: 0 28px 60px rgba(var(--brand-navigation-rgb), .18); }
.cta span { color: rgba(var(--brand-surface-rgb), .72); }
footer { min-height: 90px; display: flex; align-items: center; justify-content: space-between; gap: 20px; border-top: 1px solid var(--brand-border); color: var(--brand-muted); font-size: 13px; }
@media (max-width: 820px) { .hero { grid-template-columns: 1fr; gap: 32px; padding-top: 36px; } .hero-image { min-height: 300px; order: -1; } .feature-grid { grid-template-columns: 1fr; } .cta { align-items: flex-start; flex-direction: column; } }
@media (max-width: 560px) { header, main, footer { width: min(100% - 28px, 1160px); } header { height: 66px; } .brand strong { max-width: 150px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .text-button { display: none; } h1 { font-size: 40px; } .hero-actions { flex-direction: column; } .hero-actions > * { text-align: center; } footer { align-items: flex-start; flex-direction: column; justify-content: center; } }
</style>
