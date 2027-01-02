<template>
  <div class="api-docs">
    <header>
      <div class="bar">
        <a class="brand" :href="homeUrl"><site-wordmark :label="brand" :logo="logo"><img :src="logo" alt="">{{ brand }}</site-wordmark></a>
        <span>API 文档</span>
        <nav>
          <button type="button" :aria-label="night ? '切换到日间模式' : '切换到夜间模式'" @click="toggle"><i :class="night ? 'el-icon-sunny' : 'el-icon-moon'" /></button>
          <router-link :to="loggedIn ? keysPath : '/login?redirect=' + encodeURIComponent(keysPath)">{{ loggedIn ? '管理密钥' : '登录' }}</router-link>
        </nav>
      </div>
    </header>

    <div class="body">
      <aside>
        <a v-for="s in sections" :key="s[0]" :href="'#' + s[0]" :class="{ on: active === s[0] }" @click.prevent="go(s[0])">{{ s[1] }}</a>
        <div v-for="g in groups" :key="g.title">
          <b>{{ g.title }}</b>
          <a v-for="x in g.items" :key="x.id" :href="'#' + x.id" :class="{ on: active === x.id }" @click.prevent="go(x.id)">{{ x.title }}</a>
        </div>
      </aside>

      <main>
        <section id="start">
          <h1>用程序管理解析</h1>
          <p>查询积分、查看域名、新建和修改解析、续费、删除，都可以通过接口完成。适合动态解析、批量操作，或接进你自己的系统。</p>
          <ol>
            <li>登录后打开“个人中心 → API 密钥”，新建一把密钥并保存好，它只显示一次。</li>
            <li>每次请求都带上请求头 <code>X-API-Key</code>，值是这把密钥。</li>
            <li>提交数据时用 JSON，并带上 <code>Content-Type: application/json</code>。</li>
          </ol>
          <h3>接口地址</h3>
          <code-block :text="base" />
          <h3>完整示例</h3>
          <div class="langs" role="tablist">
            <button v-for="(sample, name) in samples" :key="name" type="button" role="tab" :aria-selected="String(lang === name)" @click="lang = name">{{ name }}</button>
          </div>
          <code-block :text="samples[lang](base)" />
        </section>

        <section id="reply">
          <h2>返回结果</h2>
          <p>所有接口都返回同一种 JSON。先看 <code>code</code>，等于 200 才是成功，数据在 <code>data</code> 里。失败时 <code>msg</code> 会写明原因。</p>
          <code-block :text="json({ code: 200, msg: '操作成功', data: { recordId: 1024 } })" />
          <p>HTTP 状态码一律是 200，请不要用它判断成败。积分用字符串返回，计算前先转成数字。时间是 UTC，北京时间要加 8 小时。</p>
          <div class="table">
            <div v-for="c in codes" :key="c[0]"><b>{{ c[0] }}</b><span>{{ c[1] }}</span></div>
          </div>
        </section>

        <section id="limits">
          <h2>权限和次数</h2>
          <ul>
            <li>每把密钥可以单独设置允许的操作、能管理的域名和有效期。下面每个接口都标了需要的权限。</li>
            <li>同一把密钥每分钟不要超过 100 次，同一个 IP 也是。超出后会返回 429，要等 1 分钟。</li>
            <li>新建和续费会扣积分，规则与后台一致。站长设置了修改费用时，修改解析也会扣。</li>
            <li>密钥等同于你的账号授权。只放在服务器上，不要写进网页或 App。怀疑泄露时，到个人中心停用它。</li>
          </ul>
        </section>

        <div v-for="g in groups" :key="g.title">
          <section v-for="x in g.items" :id="x.id" :key="x.id">
            <h2>{{ x.title }}</h2>
            <p class="endpoint"><b>{{ x.method }}</b><code>{{ x.path }}</code><small>需要“{{ x.scope }}”权限</small></p>
            <p v-if="x.note">{{ x.note }}</p>
            <template v-if="x.params">
              <h3>{{ x.method === 'GET' ? '查询参数' : '提交内容' }}</h3>
              <div class="table">
                <div v-for="p in x.params" :key="p[0]"><b>{{ p[0] }}<small v-if="p[2]">必填</small></b><span>{{ p[1] }}</span></div>
              </div>
            </template>
            <h3>示例</h3>
            <code-block :text="curl(x)" />
            <code-block :text="json({ code: 200, msg: '操作成功', data: x.reply })" />
          </section>
        </div>
      </main>
    </div>
  </div>
</template>

<script>
import { getToken } from '@/utils/auth'
import { getPublicPortal } from '@/api/dnsr1/portal'
import { brandLogo, brandName } from '@/utils/siteBrand'
import CodeBlock from './CodeBlock'
import { codes, groups, samples } from './content'

export default {
  name: 'ApiDocs',
  components: { CodeBlock },
  data() {
    return {
      codes, groups, samples, lang: 'curl', active: 'start', keysPath: '/account/profile?tab=api',
      sections: [['start', '开始使用'], ['reply', '返回结果'], ['limits', '权限和次数']],
      base: window.location.origin + '/open-api/v1',
      site: {}, loggedIn: !!getToken(),
      night: document.documentElement.dataset.consoleMode === 'night'
    }
  },
  computed: {
    brand() { return brandName(this.site.name || this.site.title || this.$store.state.settings.siteName) },
    logo() { return brandLogo(this.site.logo || this.$store.state.settings.siteLogo) },
    homeUrl() { return this.$router.resolve('/').href }
  },
  created() {
    getPublicPortal({ hideErrorMessage: true }).then(res => {
      this.site = (res.data || {}).site || {}
      this.$store.dispatch('settings/applySiteInfo', this.site)
    }).catch(() => { /* The documentation does not depend on the brand. */ })
  },
  mounted() {
    window.addEventListener('scroll', this.follow, { passive: true })
    const id = this.$route.hash.slice(1)
    // The router scrolls to the top once after the first navigation.
    if (id) setTimeout(() => this.go(id, true), 60)
  },
  beforeDestroy() { window.removeEventListener('scroll', this.follow) },
  methods: {
    json(value) { return JSON.stringify(value, null, 2) },
    curl(x) {
      const lines = ['curl ' + (x.method === 'GET' ? '' : '-X ' + x.method + ' ') + '"' + this.base + (x.sample || x.path) + '"', '-H "X-API-Key: 你的密钥"']
      if (x.body) lines.push('-H "Content-Type: application/json"', "-d '" + JSON.stringify(x.body) + "'")
      return lines.join(' \\\n  ')
    },
    go(id, silent) {
      const target = document.getElementById(id)
      if (!target) return
      window.scrollTo(0, target.getBoundingClientRect().top + window.pageYOffset - 76)
      this.active = id
      // Not through the router, whose scrollBehavior would jump back to the top.
      if (!silent) window.history.replaceState(window.history.state, '', '#' + id)
    },
    follow() {
      const passed = Array.from(this.$el.querySelectorAll('main section')).filter(el => el.getBoundingClientRect().top < 120)
      this.active = passed.length ? passed[passed.length - 1].id : 'start'
    },
    toggle() {
      this.night = !this.night
      const mode = this.night ? 'night' : 'day'
      document.documentElement.dataset.consoleMode = mode
      try { localStorage.setItem('rustdns.mode', mode) } catch (_) { /* Private browsing */ }
    }
  }
}
</script>

<style scoped>
/* Spacing uses margins, so browsers without flex gap lay out the same. */
.api-docs { min-height: 100vh; background: var(--c-canvas); color: var(--c-ink); font: 16px/1.75 -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei UI", "Microsoft YaHei", "Noto Sans CJK SC", "WenQuanYi Micro Hei", sans-serif; }
.api-docs a, .api-docs button { color: inherit; text-decoration: none; }
.api-docs button { padding: 0; border: 0; background: none; font: inherit; cursor: pointer; }
.api-docs a:focus-visible, .api-docs button:focus-visible { outline: 2px solid var(--c-ink); outline-offset: 2px; }
header { position: -webkit-sticky; position: sticky; top: 0; z-index: 5; background: var(--c-panel); border-bottom: 1px solid var(--c-line); }
.bar { display: flex; align-items: center; max-width: 1180px; height: 60px; margin: 0 auto; padding: 0 24px; }
.brand { display: flex; align-items: center; font-size: 18px; font-weight: 700; }
.brand img { width: 28px; height: 28px; margin-right: 8px; object-fit: contain; }
.brand .site-wordmark { width: auto; height: 30px; margin: 0; }
.bar > span { margin-left: 14px; padding-left: 14px; border-left: 1px solid var(--c-line-strong); white-space: nowrap; }
.bar nav { display: flex; align-items: center; margin-left: auto; font-weight: 600; white-space: nowrap; }
.api-docs .bar nav button { margin-right: 20px; padding: 6px; font-size: 19px; line-height: 1; }
.bar nav a:hover { text-decoration: underline; text-underline-offset: 5px; }
.body { display: flex; max-width: 1180px; margin: 0 auto; padding: 0 24px; }
aside { position: -webkit-sticky; position: sticky; top: 60px; flex: 0 0 196px; align-self: flex-start; max-height: calc(100vh - 60px); margin: 0 28px 0 0; padding: 28px 0; overflow-y: auto; background: none; color: inherit; font: inherit; font-size: 15px; }
.api-docs aside a { display: block; padding: 5px 12px; border-left: 3px solid transparent; color: var(--c-muted); }
.api-docs aside a:hover { color: var(--c-ink); }
.api-docs aside a.on { border-color: var(--c-mark); color: var(--c-ink); font-weight: 600; }
aside b { display: block; margin: 18px 0 4px; padding: 0 15px; font-weight: 600; }
main { flex: 1; min-width: 0; padding: 28px 0 120px; }
section { scroll-margin-top: 76px; margin-bottom: 20px; padding: 28px 32px 32px; border-radius: var(--r-lg); background: var(--c-panel); }
h1, h2, h3 { margin: 0; line-height: 1.4; }
h1 { font-size: 30px; font-weight: 700; }
h2 { font-size: 21px; font-weight: 600; }
h3 { margin: 22px 0 8px; font-size: 16px; font-weight: 600; }
p { margin: 10px 0 0; }
ol, ul { margin: 12px 0 0; padding-left: 22px; }
li { margin: 6px 0; }
p code, li code { padding: 2px 6px; border-radius: 4px; background: var(--c-raised); font-size: 14px; }
.endpoint { display: flex; align-items: center; flex-wrap: wrap; }
.endpoint > * { margin-right: 10px; }
.endpoint b { padding: 2px 9px; border-radius: 6px; background: var(--c-tint); font-size: 14px; line-height: 1.5; }
.endpoint code { overflow-wrap: anywhere; }
.endpoint small { color: var(--c-muted); font-size: 14px; }
.table { margin-top: 14px; border-top: 1px solid var(--c-line); }
h3 + .table { margin-top: 0; }
.table > div { display: flex; padding: 10px 0; border-bottom: 1px solid var(--c-line); }
.table b { flex: 0 0 190px; margin-right: 16px; font-weight: 600; overflow-wrap: anywhere; }
.table b small { margin-left: 8px; padding: 1px 6px; border-radius: 4px; background: var(--c-tint); font-size: 12px; font-weight: 500; }
.table span { min-width: 0; color: var(--c-muted); }
.langs { display: flex; margin-bottom: 10px; }
.api-docs .langs button { margin-right: 6px; padding: 4px 14px; border-radius: var(--r-xs); color: var(--c-muted); font-size: 15px; }
.api-docs .langs button:hover { background: var(--c-hover); }
.api-docs .langs [aria-selected=true], .api-docs .langs [aria-selected=true]:hover { background: var(--c-solid); color: var(--c-on-solid); }
@media (max-width: 860px) {
  .bar { height: 54px; padding: 0 16px; }
  .brand { font-size: 16px; }
  .brand .site-wordmark { height: 24px; }
  .bar > span { margin-left: 10px; padding-left: 10px; font-size: 15px; }
  .bar nav { font-size: 15px; }
  .api-docs .bar nav button { margin-right: 12px; }
  .body { display: block; padding: 0 12px; }
  aside { position: static; max-height: none; margin: 12px 0 0; padding: 12px 8px; border-radius: var(--r-lg); background: var(--c-panel); }
  aside b { display: none; }
  .api-docs aside a, .api-docs aside a.on { display: inline-block; padding: 6px 10px; border: 0; color: var(--c-muted); font-weight: 400; }
  aside > div { display: inline; }
  main { padding-top: 12px; }
  section { margin-bottom: 12px; padding: 20px 16px 22px; }
  h1 { font-size: 25px; }
  .table > div { display: block; }
  .table b { display: block; margin: 0; }
}
</style>
