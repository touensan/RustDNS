<template>
  <div class="dark-portal">
    <header>
      <button type="button" class="brand" @click="go('/')"><span><i class="el-icon-connection" /></span><strong>{{ brandName }}</strong></button>
      <button type="button" class="enter" @click="go(primaryUrl)">{{ loggedIn ? '控制台' : '注册使用' }}<i class="el-icon-right" /></button>
    </header>
    <main>
      <section class="hero">
        <div class="glow" />
        <div class="hero-copy">
          <span v-if="preview" class="preview">当前为模板预览</span>
          <p>DNSR1 DOMAIN SERVICE</p>
          <h1>{{ site.portalSlogan || '为站长准备的域名分发系统' }}</h1>
          <div class="lead">{{ site.portalIntro || '从解析、续费到上游配置，把日常运营放进一个统一后台。' }}</div>
          <div class="actions"><button type="button" class="primary" @click="go(primaryUrl)">{{ loggedIn ? '进入控制台' : '立即开始' }}</button><button type="button" class="ghost" @click="go(actions.loginUrl || '/login')">管理员登录</button></div>
        </div>
        <div class="dashboard-card">
          <div class="card-top"><span>服务概览</span><em>运行中</em></div>
          <div class="metric"><span>域名服务</span><strong>{{ statValue('domainCount') }}</strong></div>
          <div class="lines"><span /><span /><span /></div>
          <div class="mini-grid"><article><i class="el-icon-connection" /><b>解析</b><small>统一管理</small></article><article><i class="el-icon-time" /><b>续费</b><small>状态清晰</small></article></div>
        </div>
      </section>
      <section class="capabilities">
        <article v-for="item in items" :key="item.title"><span>{{ item.no }}</span><h2>{{ item.title }}</h2><p>{{ item.text }}</p></article>
      </section>
      <section class="bottom-cta"><div><span>START NOW</span><h2>登录后台，开始配置您的系统</h2></div><button type="button" class="primary" @click="go(primaryUrl)">进入系统</button></section>
    </main>
    <footer><strong>{{ brandName }}</strong><span>{{ site.icp || site.title }}</span></footer>
  </div>
</template>

<script>
import { applySeoForRoute } from '@/utils/seo'

export default {
  name: 'DarkPortalTemplate',
  props: {
    site: { type: Object, default: () => ({}) },
    stats: { type: Object, default: () => ({}) },
    actions: { type: Object, default: () => ({}) },
    preview: { type: Boolean, default: false },
    loggedIn: { type: Boolean, default: false }
  },
  computed: {
    brandName() { return this.site.name || 'DNSR1域名分发系统' },
    primaryUrl() { return this.loggedIn ? (this.actions.dashboardUrl || '/account/console') : (this.actions.registerUrl || '/register') },
    items() { return [
      { no: '01', title: '统一解析管理', text: '域名、记录和上游状态集中管理，常用操作更清楚。' },
      { no: '02', title: '适合商业运营', text: '会员、积分、订单和续费流程都围绕站长日常使用设计。' },
      { no: '03', title: '问题说人话', text: '配置缺失或上游异常时，直接告诉您应该去哪里处理。' }
    ] }
  },
  mounted() { applySeoForRoute(this.$route, this.site || {}) },
  methods: {
    go(path) { if (path) this.$router.push(path).catch(() => {}) },
    statValue(key) { return this.stats[key] === undefined || this.stats[key] === null ? '—' : this.stats[key] }
  }
}
</script>

<style scoped>
.dark-portal { min-height: 100vh; color: var(--brand-on-navigation); background: var(--brand-navigation); font-family: -apple-system, BlinkMacSystemFont, "PingFang SC", "Microsoft YaHei", sans-serif; overflow: hidden; }
header, main, footer { width: min(1160px, calc(100% - 40px)); margin: 0 auto; }
header { height: 78px; display: flex; align-items: center; justify-content: space-between; }
button { font: inherit; }
.brand { display: flex; align-items: center; gap: 12px; border: 0; color: inherit; background: transparent; cursor: pointer; }
.brand span { width: 38px; height: 38px; display: grid; place-items: center; border: 1px solid rgba(var(--brand-secondary-rgb), .32); border-radius: 12px; color: var(--brand-secondary); background: rgba(var(--brand-primary-rgb), .14); }
.brand strong { font-size: 17px; }
.enter, .primary, .ghost { border-radius: 10px; padding: 12px 18px; cursor: pointer; }
.enter { display: flex; gap: 8px; align-items: center; border: 1px solid rgba(var(--brand-secondary-rgb), .28); color: var(--brand-on-navigation); background: rgba(var(--brand-surface-rgb), .06); }
.hero { min-height: 610px; position: relative; display: grid; grid-template-columns: 1.05fr .95fr; align-items: center; gap: 70px; }
.glow { position: absolute; width: 620px; height: 620px; left: -300px; top: -200px; border-radius: 50%; background: rgba(var(--brand-primary-rgb), .22); filter: blur(80px); }
.hero-copy { position: relative; z-index: 1; }
.hero-copy > p, .bottom-cta span { color: var(--brand-secondary); font-size: 12px; font-weight: 800; letter-spacing: .18em; }
h1 { max-width: 650px; margin: 18px 0 24px; font-size: clamp(42px, 5vw, 68px); line-height: 1.08; letter-spacing: -.045em; }
.lead { max-width: 620px; color: rgba(var(--brand-surface-rgb), .68); font-size: 18px; line-height: 1.8; }
.actions { display: flex; gap: 12px; margin-top: 34px; }
.primary { border: 1px solid transparent; color: var(--brand-on-primary); background: var(--brand-gradient); font-weight: 800; box-shadow: 0 12px 30px rgba(var(--brand-primary-rgb), .22); }
.ghost { border: 1px solid rgba(var(--brand-secondary-rgb), .28); color: var(--brand-on-navigation); background: rgba(var(--brand-surface-rgb), .06); }
.preview { display: inline-block; margin-bottom: 18px; padding: 7px 10px; border-radius: 999px; color: var(--brand-secondary); background: rgba(var(--brand-primary-rgb), .18); font-size: 12px; }
.dashboard-card { position: relative; padding: 28px; border: 1px solid rgba(var(--brand-secondary-rgb), .24); border-radius: 26px; background: linear-gradient(150deg, rgba(var(--brand-primary-rgb), .18), rgba(var(--brand-surface-rgb), .04)); box-shadow: 0 40px 100px rgba(var(--brand-navigation-rgb), .42); }
.card-top { display: flex; align-items: center; justify-content: space-between; color: #9bb0c8; }
.card-top em { padding: 5px 9px; border-radius: 999px; color: var(--brand-accent); background: rgba(var(--brand-accent-rgb), .15); font-size: 12px; font-style: normal; }
.metric { margin: 44px 0 24px; display: flex; align-items: flex-end; justify-content: space-between; }
.metric span { color: #90a6bf; }.metric strong { font-size: 56px; }
.lines { height: 92px; display: flex; align-items: flex-end; gap: 12px; }
.lines span { flex: 1; border-radius: 10px 10px 3px 3px; background: var(--brand-gradient); }.lines span:nth-child(1){height:52%}.lines span:nth-child(2){height:82%}.lines span:nth-child(3){height:68%}
.mini-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: 26px; }
.mini-grid article { padding: 16px; display: grid; grid-template-columns: auto 1fr; column-gap: 10px; border: 1px solid rgba(var(--brand-secondary-rgb), .22); border-radius: 14px; background: rgba(var(--brand-surface-rgb), .05); }.mini-grid i { grid-row: 1/3; color: var(--brand-secondary); font-size: 22px; }.mini-grid small { color: rgba(var(--brand-surface-rgb), .58); }
.capabilities { padding: 70px 0 86px; display: grid; grid-template-columns: repeat(3, 1fr); gap: 18px; border-top: 1px solid #292d33; }
.capabilities article { padding: 26px; border: 1px solid rgba(var(--brand-secondary-rgb), .2); border-radius: 18px; background: rgba(var(--brand-surface-rgb), .045); }.capabilities span { color: var(--brand-secondary); font-size: 12px; }.capabilities h2 { margin: 28px 0 12px; font-size: 22px; }.capabilities p { margin: 0; color: rgba(var(--brand-surface-rgb), .62); line-height: 1.7; }
.bottom-cta { margin-bottom: 70px; padding: 38px; display: flex; align-items: center; justify-content: space-between; gap: 22px; border: 1px solid rgba(var(--brand-secondary-rgb), .24); border-radius: 24px; background: linear-gradient(120deg, rgba(var(--brand-primary-rgb), .18), rgba(var(--brand-secondary-rgb), .08)); }.bottom-cta h2 { margin: 10px 0 0; font-size: clamp(26px,4vw,40px); }
footer { min-height: 90px; display: flex; align-items: center; justify-content: space-between; gap: 20px; border-top: 1px solid #292d33; color: #7890aa; font-size: 13px; }
@media (max-width: 820px) { .hero { grid-template-columns: 1fr; gap: 42px; padding: 60px 0 80px; } .capabilities { grid-template-columns: 1fr; } .bottom-cta { align-items: flex-start; flex-direction: column; } }
@media (max-width: 560px) { header, main, footer { width: min(100% - 28px, 1160px); } .brand strong { max-width: 170px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } h1 { font-size: 43px; } .actions { flex-direction: column; } .dashboard-card { padding: 20px; } footer { align-items: flex-start; flex-direction: column; justify-content: center; } }
</style>
