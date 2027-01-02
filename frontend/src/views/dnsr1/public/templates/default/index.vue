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

    <section class="sky">
      <div class="wrap hero">
        <div class="pitch">
          <h1>{{ site.portalSlogan || '二级域名分发与解析' }}</h1>
          <p>{{ site.portalIntro || site.description || '不用自己买域名。注册账号，挑一个主域名，在前面加上你喜欢的名字，再填好网站所在的地址，别人就能用它打开你的网站。' }}</p>
          <label class="ask" for="try-name">想叫什么名字？</label>
          <div class="try">
            <div class="typed" @click="$refs.name.focus()">
              <b class="grow"><i aria-hidden="true">{{ name || '&nbsp;' }}</i><input id="try-name" ref="name" :value="name" maxlength="16" autocomplete="off" autocapitalize="off" spellcheck="false" @input="rename"></b>
              <span>.{{ suffix }}</span>
            </div>
            <a class="btn" :href="entry">{{ loggedIn ? '进入控制台' : '注册账号' }}</a>
          </div>
          <p class="after">输入名字，路牌会跟着变。<template v-if="!loggedIn">已经有账号？<a :href="loginUrl">直接登录</a></template></p>
        </div>
        <img v-if="site.portalHeroImage" class="custom-image" :src="site.portalHeroImage" alt="">
        <portal-scene v-else class="picture" :board="shownName + '.' + suffix" :suffix="suffix" :night="night" />
      </div>
    </section>

    <section class="facts">
      <dl class="wrap">
        <div><dd>8<small>种</small></dd><dt>常用记录类型</dt></div>
        <div><dd>4<small>档</small></dd><dt>月、季、半年、一年</dt></div>
        <div><dd>10<small>分钟</small></dd><dt>默认缓存时间</dt></div>
        <div><dd>API</dd><dt>可以<a href="/api-docs">用程序管理解析</a></dt></div>
      </dl>
    </section>

    <main>
      <section v-if="notices.length" class="wrap news">
        <h2>站点公告</h2>
        <p v-for="(item, i) in notices" :key="i">{{ item.noticeTitle || item.title }}</p>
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
        <div class="table">
          <div v-for="d in domains" :key="d.id || d.domainName" class="line">
            <b>{{ d.domainName }}</b>
            <span>{{ d.filingNumber ? '已备案' : '未备案' }}</span>
            <span>{{ d.requireRealName ? '需要实名' : '无需实名' }}</span>
            <span>{{ Number(d.basePoints) ? d.basePoints + ' 积分 / 月' : '价格登录后查看' }}</span>
          </div>
        </div>
        <a class="more" :href="entry">{{ loggedIn ? '去控制台挑选' : '注册后查看全部' }}<i class="el-icon-right" /></a>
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

    <footer>
      <div class="wrap foot">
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
      <div class="wrap legal">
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
      name: 'blog',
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
    loginUrl() { return this.actions.loginUrl || '/login' },
    entry() { return this.loggedIn ? this.actions.dashboardUrl || '/account/console' : this.actions.registerUrl || '/register' },
    shownName() { return this.name.replace(/-+$/, '') || 'blog' }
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
    rename(e) {
      this.name = e.target.value.toLowerCase().replace(/[^a-z0-9-]/g, '').replace(/^-+/, '')
      e.target.value = this.name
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
/* Spacing uses margins and grid gaps only, so old browsers without flex gap lay out the same. */
.dns-home {
  --page:#fff; --ink:#1e2126; --muted:#5a616b; --line:#e4e6ea; --soft:#f6f7f9; --card:#fff; --solid:#1e2126; --on-solid:#fff; --sky:#fff3bf; --tour-a:#ffd83a; --tour-b:#ffeb9c; --on-tour:#1e2126; --pick:#fff; --edge:#1e2126; --field:#fff; --tint:#fff3bf; --type:#1e2126;
  color:var(--ink); background:var(--page); min-height:100vh; overflow-x:hidden;
  font:16px/1.75 -apple-system,BlinkMacSystemFont,"Segoe UI","PingFang SC","Hiragino Sans GB","Microsoft YaHei UI","Microsoft YaHei","Noto Sans CJK SC","WenQuanYi Micro Hei",sans-serif;
}
.night { --page:#1b1f24; --ink:#f1f2f3; --muted:#b0b6bf; --line:#353b43; --soft:#16191d; --card:#22272e; --solid:#ffda32; --on-solid:#1e2126; --sky:#14171b; --tour-a:#2a3038; --tour-b:#22272e; --on-tour:#f1f2f3; --pick:#353c46; --edge:#6b7480; --field:#262c34; --tint:#2d333c; --type:#ffda32; }
.wrap { max-width:1224px; margin:0 auto; padding-left:24px; padding-right:24px; }
a, button { color:inherit; text-decoration:none; cursor:pointer; }
button { border:0; background:none; font:inherit; }
a:focus-visible, button:focus-visible { outline:3px solid var(--ink); outline-offset:3px; }
h1, h2, h3, p, dl, dd, dt { margin:0; padding:0; }
h2 { font-size:34px; line-height:1.35; font-weight:700; }
h3 { font-size:19px; line-height:1.45; font-weight:700; }

.btn { display:inline-block; padding:13px 34px; border:1px solid var(--solid); border-radius:8px; background:var(--solid); color:var(--on-solid); font-size:17px; line-height:1.4; font-weight:600; text-align:center; }
.btn:hover { opacity:.88; }
.btn-small { padding:8px 22px; font-size:15px; }

header { background:var(--sky); }
.top { display:flex; align-items:center; height:84px; }
.wordmark { display:flex; align-items:center; font-weight:700; font-size:21px; }
.wordmark img { width:34px; height:34px; object-fit:contain; margin-right:10px; }
.preview { margin-left:12px; }
nav { display:flex; align-items:center; margin-left:auto; font-size:16px; font-weight:600; }
nav > * { margin-left:32px; white-space:nowrap; }
nav a:not(.btn):hover { text-decoration:underline; text-underline-offset:6px; }
.mode { display:block; padding:6px; font-size:20px; line-height:1; }

/* Hero */
.sky { background:linear-gradient(var(--sky), var(--page)); }
.hero { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,1.2fr); grid-column-gap:40px; align-items:center; padding-top:18px; padding-bottom:52px; }
h1 { font-size:54px; line-height:1.25; font-weight:800; letter-spacing:-.02em; overflow-wrap:anywhere; }
.pitch > p { margin-top:20px; font-size:18px; line-height:1.85; }
.ask { display:block; margin-top:34px; font-size:17px; font-weight:600; }
.try { display:flex; height:66px; margin-top:12px; padding:6px; border:2px solid var(--edge); border-radius:12px; background:var(--field); }
.try:focus-within { box-shadow:0 0 0 4px rgba(255,218,50,.45); }
.typed { display:flex; flex:1; align-items:center; min-width:0; padding:0 16px; overflow:hidden; font-size:23px; cursor:text; }
.try .btn { display:flex; flex:none; align-items:center; padding:0 30px; }
.pitch .after { margin-top:12px; color:var(--muted); font-size:15px; }
.after a { color:var(--ink); font-weight:600; text-decoration:underline; text-underline-offset:4px; }
/* The hidden text sizes the field, so the suffix always sits right behind the name. */
.grow { position:relative; flex:none; min-width:14px; border-bottom:3px solid #ffda32; }
.grow i { visibility:hidden; font-style:normal; white-space:pre; }
.grow input { position:absolute; top:0; left:0; width:100%; height:100%; padding:0; border:0; outline:0; background:none; color:inherit; font:inherit; }
.typed span { color:var(--muted); white-space:nowrap; }
.custom-image { width:100%; border-radius:12px; }

/* Facts */
.facts { background:#1e2126; color:#fff; }
.night .facts { background:#101215; }
.facts dl { display:grid; grid-template-columns:repeat(4,minmax(0,1fr)); padding-top:38px; padding-bottom:38px; }
.facts dl > div { padding-left:32px; border-left:1px solid #434952; }
.facts dl > div:first-child { padding-left:0; border-left:0; }
.facts dd { color:#ffda32; font-size:46px; line-height:1.2; font-weight:800; }
.facts small { margin-left:6px; font-size:20px; font-weight:600; }
.facts dt { margin-top:4px; color:#d5d8dd; }
.facts a { text-decoration:underline; text-underline-offset:4px; }
.facts a:hover { color:#fff; }

.news { padding-top:48px; }
.news h2 { font-size:22px; }
.news p { padding:12px 0; border-bottom:1px solid var(--line); }

/* Three steps with real screens */
#how { padding-top:72px; }
.tour { position:relative; display:grid; grid-template-columns:minmax(0,4fr) minmax(0,8fr); grid-column-gap:44px; padding:48px 48px 40px; overflow:hidden; border-radius:18px; background:linear-gradient(115deg, var(--tour-a), var(--tour-b)); color:var(--on-tour); }
.tour-text { position:relative; z-index:1; padding-bottom:84px; }
.tour-text button { position:relative; display:block; width:100%; margin-top:10px; padding:16px 18px 16px 62px; border-radius:10px; text-align:left; }
.tour-text h2 { margin-bottom:22px; }
.tour-text button:hover { background:rgba(255,255,255,.35); }
.night .tour-text button:hover { background:rgba(255,255,255,.06); }
.tour-text [aria-pressed=true], .tour-text [aria-pressed=true]:hover, .night .tour-text [aria-pressed=true] { background:var(--pick); }
.tour-text b { position:absolute; top:17px; left:18px; width:30px; height:30px; border:2px solid currentColor; border-radius:50%; font-size:15px; line-height:26px; text-align:center; }
.tour-text [aria-pressed=true] b { border-color:#1e2126; background:#1e2126; color:#ffda32; }
.night .tour-text [aria-pressed=true] b { border-color:#ffda32; background:#ffda32; color:#1e2126; }
.tour-text strong { display:block; font-size:19px; }
.tour-text button span { display:block; font-size:15px; line-height:1.65; }
.shots { position:relative; z-index:1; }
.shots img { display:block; width:100%; height:auto; border-radius:10px; box-shadow:0 18px 44px rgba(84,62,0,.24); }
.night .shots img { box-shadow:0 0 0 1px #454d58, 0 18px 44px rgba(0,0,0,.45); }
.shots p { margin-top:14px; font-size:14px; text-align:right; }
.tour-clouds { position:absolute; left:0; bottom:0; width:500px; height:auto; }
.t1 { stop-color:#fff; }
.t2 { stop-color:#fff6d6; }
.night .t1 { stop-color:#565f6c; }
.night .t2 { stop-color:#333a44; }

/* Cards */
.block { padding-top:84px; }
.lead { margin-top:6px; color:var(--muted); font-size:17px; }
.cards { display:grid; grid-gap:20px; margin-top:28px; }
.four { grid-template-columns:repeat(4,minmax(0,1fr)); }
.three { grid-template-columns:repeat(3,minmax(0,1fr)); }
article { padding:26px 24px; border:1px solid var(--line); border-radius:12px; background:var(--card); }
.three article { padding:28px 26px 30px; }
.three p { margin-top:10px; color:var(--muted); }
.four article > p { color:var(--muted); font-size:14px; }
.four strong { display:block; margin:14px -24px 0; padding:10px 24px; background:var(--tint); color:var(--type); font-size:30px; line-height:1.4; font-weight:800; }
.four dl > div { padding-top:14px; }
dt { color:var(--muted); }
.four dt { font-size:14px; }
.four dd { line-height:1.6; overflow-wrap:anywhere; }

/* Available domains */
.table { margin-top:26px; border:1px solid var(--line); border-radius:12px; background:var(--card); }
.line { display:grid; grid-template-columns:minmax(0,2fr) 1fr 1fr 1.1fr; align-items:center; padding:16px 26px; }
.line + .line { border-top:1px solid var(--line); }
.line b { font-size:18px; overflow-wrap:anywhere; }
.line span { color:var(--muted); }
.line span:last-child { color:var(--ink); font-weight:600; text-align:right; }
.more { display:inline-block; margin-top:20px; font-weight:600; }
.more:hover { text-decoration:underline; text-underline-offset:5px; }
.more i { margin-left:8px; }

footer { margin-top:96px; background:var(--soft); }
.foot { display:grid; grid-template-columns:minmax(0,2.2fr) repeat(3,minmax(0,1fr)); grid-gap:40px; padding-top:56px; padding-bottom:48px; }
.foot h3 { margin-bottom:12px; }
.foot h3::after { content:""; display:block; width:24px; height:3px; margin-top:8px; background:#ffda32; }
.foot p, .foot a { color:var(--muted); }
.foot p { max-width:26em; }
.foot div > a { display:table; padding:4px 0; }
.foot a:hover, .legal a:hover { color:var(--ink); text-decoration:underline; text-underline-offset:4px; }
.contact img { width:120px; height:120px; object-fit:contain; border-radius:8px; background:#fff; }
.legal { display:flex; flex-wrap:wrap; justify-content:space-between; padding-bottom:28px; color:var(--muted); font-size:14px; }

@media (max-width:1080px) {
  h1 { font-size:42px; }
  .hero { grid-column-gap:24px; }
  nav > * { margin-left:20px; }
  .four { grid-template-columns:repeat(2,minmax(0,1fr)); }
  .tour { grid-template-columns:minmax(0,5fr) minmax(0,7fr); grid-column-gap:28px; padding:36px 32px; }
}
@media (max-width:860px) {
  .wrap { padding-left:20px; padding-right:20px; }
  .top { height:62px; }
  .jump { display:none; }
  nav { font-size:15px; }
  nav > * { margin-left:14px; }
  .btn-small { padding:6px 15px; font-size:14px; }
  .hero { grid-template-columns:minmax(0,1fr); padding-top:14px; padding-bottom:36px; }
  .picture { max-width:520px; margin:22px auto 0; }
  h1 { font-size:36px; }
  .pitch > p { margin-top:12px; font-size:16px; line-height:1.8; }
  .ask { margin-top:22px; font-size:16px; }
  .try { display:block; height:auto; margin-top:10px; }
  .typed { height:50px; padding:0 12px; font-size:20px; }
  .try .btn { display:block; padding:12px; }
  .pitch .after { font-size:14px; }
  .facts dl { grid-template-columns:1fr 1fr; grid-gap:24px 0; padding-top:28px; padding-bottom:28px; }
  .facts dl > div { padding-left:20px; }
  .facts dl > div:nth-child(odd) { padding-left:0; border-left:0; }
  .facts dd { font-size:36px; }
  .facts small { font-size:17px; }
  .facts dt { font-size:15px; }
  h2 { font-size:27px; }
  #how { padding-top:40px; }
  .tour { grid-template-columns:minmax(0,1fr); padding:26px 16px 20px; border-radius:14px; }
  .tour-text { padding-bottom:0; }
  .tour-text h2 { margin:0 4px 12px; }
  .tour-text button { margin-top:4px; padding:12px 12px 12px 54px; }
  .tour-text b { top:12px; left:12px; }
  .shots { max-width:400px; margin:18px auto 0; }
  .shots p { text-align:center; }
  .tour-clouds { display:none; }
  .block { padding-top:56px; }
  .cards { grid-gap:14px; margin-top:20px; }
  .three { grid-template-columns:minmax(0,1fr); }
  .three article { padding:20px; }
  .line { grid-template-columns:minmax(0,1fr) auto; grid-gap:2px 12px; padding:14px 18px; }
  .line span { font-size:14px; }
  .line b { grid-column:1; }
  .line span:last-child { grid-column:2; grid-row:1; }
  .line span:nth-child(3) { text-align:right; }
  footer { margin-top:60px; }
  .foot { grid-template-columns:1fr 1fr; grid-gap:30px 20px; padding-top:38px; padding-bottom:30px; }
  .foot > div:first-child { grid-column:1 / -1; }
}
@media (max-width:620px) {
  .four { grid-template-columns:minmax(0,1fr); }
}
@media (max-width:360px) {
  h1 { font-size:31px; }
  nav > * { margin-left:8px; }
}
</style>
