<template>
  <div class="dns-home" :class="{ night }">
    <header>
      <div class="wrap top">
        <a class="wordmark" href="/"><site-wordmark :label="brand" :logo="logo"><img :src="logo" alt="">{{ brand }}</site-wordmark></a>
        <small v-if="preview" class="preview">预览</small>
        <nav>
          <a class="jump" href="#how">使用步骤</a>
          <a class="jump" href="#types">记录类型</a>
          <a v-if="domains.length" class="jump" href="#domains">可选域名</a>
          <a class="jump" href="#faq">常见问题</a>
          <button type="button" class="mode" :aria-label="night ? '切换到日间模式' : '切换到夜间模式'" @click="toggle"><i :class="night ? 'el-icon-sunny' : 'el-icon-moon'" /></button>
          <a v-if="!loggedIn" class="sign-in" :href="loginUrl">登录</a>
          <a class="btn btn-small" :href="entry">{{ loggedIn ? '控制台' : '注册' }}</a>
        </nav>
      </div>
    </header>

    <div class="wrap">
      <section class="hero">
        <div class="pitch">
          <h1>{{ slogan }}</h1>
          <p>{{ site.portalIntro || site.description || '不用自己买域名。注册账号，挑一个主域名，在前面加上你喜欢的名字，再填好网站所在的地址，别人就能用它打开你的网站。' }}</p>
          <div class="start">
            <a class="btn" :href="entry">{{ loggedIn ? '进入控制台' : '注册账号' }}</a>
            <a v-if="!loggedIn" class="btn btn-plain" :href="loginUrl">登录</a>
          </div>
        </div>
        <img v-if="site.portalHeroImage" class="custom-image" :src="site.portalHeroImage" alt="">
        <portal-scene v-else class="picture" :suffix="suffix" :night="night" />
      </section>

      <dl class="facts">
        <div><dt>常用记录类型</dt><dd>8<small>种</small></dd></div>
        <div><dt>月、季、半年、一年</dt><dd>4<small>档</small></dd></div>
        <div><dt>默认缓存时间</dt><dd>10<small>分钟</small></dd></div>
        <div><dt>可以<a href="/api-docs">用程序管理解析</a></dt><dd>API</dd></div>
      </dl>
    </div>

    <main>
      <section v-if="notices.length" class="wrap">
        <div class="panel news">
          <h2>站点公告</h2>
          <ul><li v-for="(item, i) in notices" :key="i">{{ item.noticeTitle || item.title }}</li></ul>
        </div>
      </section>

      <section id="how" class="wrap">
        <div class="tour">
          <div class="tour-text">
            <h2>三步就能用上</h2>
            <button v-for="(s, i) in steps" :key="s.pic" type="button" :aria-pressed="String(step === i)" @click="step = i">
              <b>{{ i + 1 }}</b><strong>{{ s.title }}</strong><span>{{ s.text }}</span>
            </button>
          </div>
          <div class="shots">
            <picture v-for="(s, i) in steps" v-show="step === i" :key="s.pic">
              <source media="(max-width:860px)" :srcset="shot(s.pic, '-m')">
              <img :src="shot(s.pic, '')" :alt="'后台界面：' + s.title" width="1620" height="1050">
            </picture>
            <p>界面中的域名和价格为示例</p>
          </div>
          <svg class="tour-clouds" viewBox="0 0 620 190" aria-hidden="true">
            <defs><linearGradient id="tour-c" gradientUnits="userSpaceOnUse" x1="0" y1="20" x2="0" y2="190"><stop class="t1" offset="0" /><stop class="t2" offset="1" /></linearGradient></defs>
            <g fill="url(#tour-c)" opacity=".55"><circle v-for="c in backPuffs" :key="c[0]" :cx="c[0]" :cy="c[1]" :r="c[2]" /></g>
            <g fill="url(#tour-c)"><circle v-for="c in frontPuffs" :key="c[0]" :cx="c[0]" :cy="c[1]" :r="c[2]" /></g>
          </svg>
        </div>
      </section>

      <section id="types" class="wrap block">
        <h2>记录类型该选哪个？</h2>
        <p class="lead">看服务商给你的是什么，对着选就行。</p>
        <div class="cards four">
          <article v-for="r in records" :key="r.type">
            <p>拿到的是</p>
            <h3>{{ r.have }}</h3>
            <strong>{{ r.type }}</strong>
            <dl>
              <div><dt>填写</dt><dd>{{ r.value }}</dd></div>
              <div><dt>常见于</dt><dd>{{ r.use }}</dd></div>
              <div><dt>注意</dt><dd>{{ r.note }}</dd></div>
            </dl>
          </article>
        </div>
      </section>

      <section v-if="domains.length" id="domains" class="wrap block">
        <h2>现在可以选的主域名</h2>
        <div class="panel names">
          <div v-for="d in domains" :key="d.id || d.domainName" class="name">
            <b>{{ d.domainName }}</b>
            <p><span>{{ d.filingNumber ? '已备案' : '未备案' }}</span><span>{{ d.requireRealName ? '需要实名' : '无需实名' }}</span></p>
            <strong>{{ Number(d.basePoints) ? d.basePoints + ' 积分 / 月' : '价格登录后查看' }}</strong>
          </div>
        </div>
        <a class="btn btn-plain more" :href="entry">{{ loggedIn ? '去控制台挑选' : '注册后查看全部' }}<i class="el-icon-right" /></a>
      </section>

      <section id="faq" class="wrap block">
        <h2>常见问题</h2>
        <div class="cards three">
          <article v-for="q in faq" :key="q[0]">
            <h3>{{ q[0] }}</h3>
            <p>{{ q[1] }}</p>
          </article>
        </div>
      </section>
    </main>

    <footer class="wrap">
      <div class="panel foot">
        <div>
          <h3>关于{{ brand }}</h3>
          <p>{{ site.description || '提供二级域名分发、解析和续费服务。请勿用于违法违规内容。' }}</p>
          <p v-if="stats.domainCount || stats.recordCount">主域名 {{ stats.domainCount || 0 }} 个，解析记录 {{ stats.recordCount || 0 }} 条</p>
        </div>
        <div>
          <h3>常用入口</h3>
          <a :href="loginUrl">登录</a>
          <a :href="actions.registerUrl || '/register'">注册</a>
          <a :href="actions.dashboardUrl || '/account/console'">控制台</a>
        </div>
        <div>
          <h3>使用帮助</h3>
          <a href="#how">使用步骤</a>
          <a href="#types">记录类型怎么选</a>
          <a href="#faq">常见问题</a>
          <a href="/api-docs">API 文档</a>
        </div>
        <div v-if="site.contactImageUrl" class="contact">
          <h3>联系站长</h3>
          <a :href="site.contactImageUrl"><img :src="site.contactImageUrl" alt="站长联系方式"></a>
        </div>
      </div>
      <div class="legal">
        <span>© {{ year }} {{ brand }}</span>
        <a v-if="site.icp" href="https://beian.miit.gov.cn/" target="_blank" rel="noopener">{{ site.icp }}</a>
      </div>
    </footer>
  </div>
</template>

<script>
import { brandLogo, brandName } from '@/utils/siteBrand'
import { listPublicDomain } from '@/api/dnsr1/portal'
import PortalScene from './Scene'

export default {
  name: 'DefaultPortalTemplate',
  components: { PortalScene },
  props: {
    site: Object, stats: Object, actions: Object, notices: Array, features: [Object, Array],
    templateMeta: Object, preview: Boolean, loggedIn: Boolean
  },
  data() {
    return {
      night: document.documentElement.dataset.consoleMode === 'night',
      suffix: 'example.com',
      domains: [],
      step: 0,
      year: new Date().getFullYear(),
      steps: [
        { pic: 'domains', title: '挑一个主域名', text: '价格、是否备案、要不要实名，卡片上都有标注。' },
        { pic: 'form', title: '填名字和网站地址', text: '地址填服务器 IP，或者服务商给你的那串域名。' },
        { pic: 'records', title: '打开看看', text: '状态显示“正常”就能访问。以后换服务器、续费也在这里。' }
      ],
      records: [
        { type: 'A', have: '服务器 IP', value: '公网 IP，例如 192.0.2.18', use: '云服务器、宝塔面板建的网站', note: '192.168 开头的是内网地址，别人访问不到' },
        { type: 'CNAME', have: '一串域名', value: '服务商给的域名，例如 site.example.net', use: '虚拟主机、CDN、网站托管平台', note: '不要带 https:// 和后面的斜杠' },
        { type: 'TXT', have: '一段验证文字', value: '整段文字，原样粘贴', use: '验证域名归属、申请证书', note: '只用来验证，不会让网站打开' },
        { type: 'AAAA', have: 'IPv6 地址', value: '带冒号的地址，例如 2001:db8::18', use: '有公网 IPv6 的家用宽带、NAS', note: '访客的网络也要支持 IPv6' }
      ],
      faq: [
        ['需要自己买域名吗？', '不需要。主域名由本站提供，你注册账号后挑一个，再加上自己的名字就能用。'],
        ['我要准备什么？', '一个已经能访问的网站或服务器。这里负责让好记的名字指向它，不提供存放网站文件的空间。'],
        ['多少钱？', '每个主域名单独定价。登录后打开“可用域名”，能看到月付、季付、半年付和年付的价格。'],
        ['多久能生效？', '保存后会自动同步。修改已有的解析时，有些地方要等缓存过期才更新，默认是 10 分钟。'],
        ['到期忘了续费会怎样？', '解析会被删除，这个地址就打不开你的网站了。你服务器上的网站和数据不受影响。'],
        ['需要备案或实名吗？', '看你选的主域名，列表里会标明。部分主域名要求先完成实名认证，才能创建解析。']
      ],
      backPuffs: [[40, 150, 62], [130, 110, 74], [226, 140, 60], [330, 160, 56], [420, 172, 44]],
      frontPuffs: [[0, 180, 58], [78, 168, 56], [160, 152, 62], [250, 176, 52], [330, 188, 42], [410, 196, 40], [480, 204, 32]]
    }
  },
  computed: {
    logo() { return brandLogo(this.site.logo) || '/favicon.svg' },
    brand() { return brandName(this.site.name || this.site.title || 'RustDNS') },
    // Break the headline between words, never inside one. Older browsers just wrap as usual.
    slogan() {
      const text = this.site.portalSlogan || '二级域名分发与解析'
      if (!window.Intl || !Intl.Segmenter) return text
      return Array.from(new Intl.Segmenter('zh', { granularity: 'word' }).segment(text), s => (s.index && s.isWordLike ? '\u200b' : '') + s.segment).join('').replace(/域\u200b名/g, '域名')
    },
    loginUrl() { return this.actions.loginUrl || '/login' },
    entry() { return this.loggedIn ? this.actions.dashboardUrl || '/account/console' : this.actions.registerUrl || '/register' }
  },
  created() {
    listPublicDomain({ pageNum: 1, pageSize: 8 }).then(res => {
      this.domains = ((res.data || {}).rows || []).slice(0, 8)
      const open = this.domains.find(d => /^[a-z0-9.-]{3,20}$/i.test(d.domainName || ''))
      if (open) this.suffix = open.domainName
    }).catch(() => { /* The page is complete without the list. */ })
  },
  methods: {
    // Screens of the real console with sample data, one set per mode. Retake them when those pages change.
    shot(name, size) { return require(`@/assets/images/portal/${name}${this.night ? '-night' : ''}${size}.png`) },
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
/* Same language as the console: warm grey page, white cards without borders, soft blocks inside them,
   yellow rounded marks. Colours are the console tokens, so day and night follow along.
   Spacing uses margins and grid gaps only, so old browsers without flex gap lay out the same. */
.dns-home {
  --hero:#ffefb0; --tour-a:#ffd83a; --tour-b:#ffeb9c; --pick:#fff; --on-pick:#22242a; --badge:rgba(255,255,255,.55);
  --round:28px;
  color:var(--c-ink); background:var(--c-canvas); min-height:100vh; overflow-x:hidden;
  font:16px/1.75 -apple-system,BlinkMacSystemFont,"Segoe UI","PingFang SC","Hiragino Sans GB","Microsoft YaHei UI","Microsoft YaHei","Noto Sans CJK SC","WenQuanYi Micro Hei",sans-serif;
}
.night { --hero:#1d1f23; --tour-a:#2b2f36; --tour-b:#22252a; --pick:#3a3f48; --on-pick:#eceef1; --badge:rgba(255,255,255,.1); }
.wrap { max-width:1280px; margin:0 auto; padding-left:24px; padding-right:24px; }
a, button { color:inherit; text-decoration:none; cursor:pointer; }
button { border:0; background:none; font:inherit; }
a:focus-visible, button:focus-visible { outline:3px solid var(--c-ink); outline-offset:3px; }
h1, h2, h3, p, dl, dd, dt, ul, li { margin:0; padding:0; list-style:none; }
h2 { font-size:32px; line-height:1.35; font-weight:700; }
h3 { font-size:19px; line-height:1.45; font-weight:700; }
.panel, article, .facts > div { border-radius:var(--round); background:var(--c-panel); box-shadow:var(--c-lift); }

.btn { display:inline-block; padding:14px 36px; border-radius:16px; background:var(--c-solid); color:var(--c-on-solid); font-size:17px; line-height:1.4; font-weight:600; text-align:center; }
.btn:hover { background:var(--c-solid-hover); }
.btn-plain { background:var(--c-panel); color:var(--c-ink); }
.btn-plain:hover { background:var(--c-hover); }
.btn-small { padding:9px 22px; border-radius:14px; font-size:15px; }

.top { display:flex; align-items:center; height:84px; }
.wordmark { display:flex; align-items:center; font-weight:700; font-size:21px; }
.wordmark img { width:34px; height:34px; object-fit:contain; margin-right:10px; }
.preview { margin-left:12px; padding:3px 12px; border-radius:99px; background:var(--c-tint); white-space:nowrap; }
nav { display:flex; align-items:center; margin-left:auto; font-size:16px; white-space:nowrap; }
nav > * { margin-left:4px; }
nav a:not(.btn), .mode { padding:8px 16px; border-radius:14px; }
nav a:not(.btn):hover, .mode:hover { background:var(--c-tint); }
nav .btn { margin-left:10px; }
.mode { display:block; padding:10px; font-size:20px; line-height:1; }

/* Hero */
.hero { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,1.1fr); grid-column-gap:32px; align-items:center; padding:28px 40px 28px 64px; border-radius:36px; background:var(--hero); }
h1 { font-size:54px; line-height:1.25; font-weight:800; letter-spacing:-.02em; word-break:keep-all; overflow-wrap:anywhere; text-wrap:balance; }
.pitch > p { margin-top:20px; font-size:18px; line-height:1.85; text-wrap:pretty; }
.start { margin:28px 0 0 -12px; }
.start .btn { margin:8px 0 0 12px; }
.night .start .btn-plain { background:var(--c-hover); }
.night .start .btn-plain:hover { background:var(--c-line-strong); }
.custom-image { width:100%; border-radius:24px; }

/* Facts, built like the number cards on the dashboard */
.facts { display:grid; grid-template-columns:repeat(4,minmax(0,1fr)); grid-gap:20px; margin-top:20px; }
.facts > div { display:flex; flex-direction:column; justify-content:space-between; padding:24px 28px 22px; }
.facts dt { color:var(--c-muted); }
.facts dd { margin-top:2px; font-size:42px; line-height:1.3; font-weight:800; }
.facts small { margin-left:6px; font-size:18px; font-weight:600; }
.facts a { color:var(--c-ink); text-decoration:underline; text-underline-offset:4px; }
.facts a:hover { text-decoration-thickness:2px; }

.news { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,3.2fr); grid-gap:12px 28px; margin-top:20px; padding:28px; }
.news h2 { padding-top:6px; font-size:22px; }
.news ul { display:grid; grid-template-columns:repeat(auto-fit,minmax(340px,1fr)); grid-gap:10px; }
.news li { padding:12px 20px; border-radius:16px; background:var(--c-raised); overflow-wrap:anywhere; }

/* Three steps with real screens */
#how { padding-top:20px; }
.tour { position:relative; display:grid; grid-template-columns:minmax(0,4fr) minmax(0,8fr); grid-column-gap:44px; padding:48px 48px 36px; overflow:hidden; border-radius:36px; background:linear-gradient(115deg, var(--tour-a), var(--tour-b)); }
.tour-text { position:relative; z-index:1; padding-bottom:84px; }
.tour-text h2 { margin:0 0 20px 20px; }
.tour-text button { position:relative; display:block; width:100%; margin-top:8px; padding:18px 20px 18px 74px; border-radius:22px; text-align:left; }
.tour-text button:hover { background:var(--badge); }
.tour-text b { position:absolute; top:20px; left:20px; width:38px; height:38px; border-radius:13px; background:var(--badge); font-size:17px; line-height:38px; text-align:center; }
.tour-text [aria-pressed=true], .tour-text [aria-pressed=true]:hover { background:var(--pick); color:var(--on-pick); }
.tour-text [aria-pressed=true] b { background:#ffda32; color:#22242a; }
.tour-text strong { display:block; font-size:19px; }
.tour-text button span { display:block; font-size:15px; line-height:1.65; }
.shots { position:relative; z-index:1; align-self:center; }
.shots img { display:block; width:100%; height:auto; border-radius:22px; box-shadow:0 16px 40px rgba(84,62,0,.2); }
.night .shots img { box-shadow:0 0 0 1px var(--c-line-strong), 0 16px 40px rgba(0,0,0,.4); }
.shots p { margin-top:14px; font-size:14px; text-align:right; }
.tour-clouds { position:absolute; left:0; bottom:0; width:500px; height:auto; }
.t1 { stop-color:#fff; }
.t2 { stop-color:#fff6d6; }
.night .t1 { stop-color:#525963; }
.night .t2 { stop-color:#33383f; }

/* Cards */
.block { padding-top:76px; }
.block > h2, .lead { padding-left:4px; }
.lead { margin-top:6px; color:var(--c-muted); font-size:17px; }
.cards { display:grid; grid-gap:20px; margin-top:24px; }
.four { grid-template-columns:repeat(4,minmax(0,1fr)); }
.three { grid-template-columns:repeat(3,minmax(0,1fr)); }
article { padding:28px; }
.three p { margin-top:10px; color:var(--c-muted); text-wrap:pretty; }
.four article { padding:24px 20px 26px; }
.four article > p, .four h3, .four dl { padding-left:8px; padding-right:8px; }
.four article > p, .four dt { color:var(--c-muted); font-size:14px; }
.four strong { display:block; margin-top:14px; padding:8px 20px; border-radius:18px; background:var(--c-tint); font-size:28px; line-height:1.5; font-weight:800; }
.four dl > div { padding-top:14px; }
.four dd { line-height:1.6; overflow-wrap:anywhere; }

/* Available domains */
.names { display:grid; grid-template-columns:repeat(auto-fit,minmax(540px,1fr)); grid-gap:10px; margin-top:24px; padding:20px; }
.name { display:grid; grid-template-columns:minmax(0,1fr) auto 8.5em; grid-column-gap:16px; align-items:center; padding:16px 22px; border-radius:20px; background:var(--c-raised); }
.name b { font-size:18px; line-height:1.5; overflow-wrap:anywhere; }
.name span { display:inline-block; margin-left:6px; padding:2px 12px; border-radius:99px; background:var(--c-panel); color:var(--c-muted); font-size:14px; }
.name strong { font-weight:600; text-align:right; }
.more { margin-top:20px; padding:12px 26px; font-size:16px; box-shadow:var(--c-lift); }
.more i { margin-left:8px; }

footer { padding-top:76px; }
.foot { display:grid; grid-template-columns:minmax(0,2.2fr) repeat(3,minmax(0,1fr)); grid-gap:40px; padding:44px 48px; border-radius:36px; }
.foot h3 { margin-bottom:12px; }
.foot p, .foot a { color:var(--c-muted); }
.foot p { max-width:26em; }
.foot div > a { display:table; padding:4px 0; }
.foot a:hover, .legal a:hover { color:var(--c-ink); text-decoration:underline; text-underline-offset:4px; }
.contact img { width:120px; height:120px; object-fit:contain; border-radius:18px; background:#fff; }
.legal { display:flex; flex-wrap:wrap; justify-content:space-between; padding:22px 4px 28px; color:var(--c-muted); font-size:14px; }

@media (max-width:1080px) {
  h1 { font-size:42px; }
  .hero { grid-column-gap:16px; padding:24px 24px 24px 40px; }
  nav a:not(.btn) { padding:8px 11px; }
  .four { grid-template-columns:repeat(2,minmax(0,1fr)); }
  .facts { grid-gap:14px; }
  .facts > div { padding:20px 20px 18px; }
  .tour { grid-template-columns:minmax(0,5fr) minmax(0,7fr); grid-column-gap:28px; padding:36px 32px; }
  .foot { grid-gap:28px; padding:36px 32px; }
}
@media (max-width:860px) {
  .dns-home { --round:22px; }
  .wrap { padding-left:16px; padding-right:16px; }
  .top { height:64px; }
  .jump { display:none; }
  .preview { position:fixed; left:16px; bottom:16px; z-index:9; box-shadow:var(--c-lift); }
  nav { font-size:15px; }
  nav > * { margin-left:2px; }
  .btn-small { padding:7px 16px; border-radius:12px; font-size:14px; }
  nav .btn { margin-left:6px; }
  .hero { grid-template-columns:minmax(0,1fr); padding:28px 22px 14px; border-radius:28px; }
  .picture { max-width:520px; margin:20px auto 0; }
  .custom-image { margin:24px 0 8px; border-radius:18px; }
  h1 { font-size:36px; }
  .pitch > p { margin-top:12px; font-size:16px; line-height:1.8; }
  .start { display:flex; max-width:420px; margin:20px 0 0; }
  .start .btn { flex:1; margin:0; padding:13px 10px; }
  .start .btn + .btn { margin-left:10px; }
  .facts { grid-template-columns:1fr 1fr; grid-gap:12px; margin-top:12px; }
  .facts > div { padding:16px 18px 14px; }
  .facts dd { font-size:34px; }
  .facts small { font-size:16px; }
  .facts dt { font-size:15px; }
  h2 { font-size:26px; }
  .news { grid-template-columns:minmax(0,1fr); margin-top:12px; padding:18px 14px 14px; }
  .news h2 { padding:0 6px; font-size:20px; }
  .news ul { grid-template-columns:minmax(0,1fr); grid-gap:8px; }
  .news li { padding:11px 16px; border-radius:14px; }
  #how { padding-top:12px; }
  .tour { grid-template-columns:minmax(0,1fr); padding:26px 14px 18px; border-radius:28px; }
  .tour-text { padding-bottom:0; }
  .tour-text h2 { margin:0 8px 12px; }
  .tour-text button { margin-top:4px; padding:13px 14px 13px 62px; border-radius:18px; }
  .tour-text b { top:15px; left:14px; width:34px; height:34px; border-radius:12px; line-height:34px; }
  .shots { max-width:400px; margin:16px auto 0; }
  .shots img { border-radius:18px; }
  .shots p { text-align:center; }
  .tour-clouds { display:none; }
  .block { padding-top:52px; }
  .cards { grid-gap:12px; margin-top:18px; }
  .three { grid-template-columns:minmax(0,1fr); }
  .three article { padding:20px 22px; }
  .names { grid-template-columns:minmax(0,1fr); grid-gap:8px; margin-top:18px; padding:12px; }
  .name { grid-template-columns:minmax(0,1fr) auto; grid-gap:6px 12px; padding:13px 16px; border-radius:16px; }
  .name b { font-size:17px; }
  .name p { grid-column:1 / -1; grid-row:2; }
  .name span { margin:0 6px 0 0; font-size:13px; }
  .more { display:block; }
  footer { padding-top:52px; }
  .foot { grid-template-columns:1fr 1fr; grid-gap:28px 20px; padding:28px 24px; border-radius:28px; }
  .foot > div:first-child { grid-column:1 / -1; }
}
@media (max-width:620px) {
  .four { grid-template-columns:minmax(0,1fr); }
}
@media (max-width:360px) {
  h1 { font-size:31px; }
  nav a:not(.btn), .mode { padding-left:7px; padding-right:7px; }
}
</style>
