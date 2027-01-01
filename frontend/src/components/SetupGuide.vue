<template>
  <section v-if="visible" class="setup-guide" aria-labelledby="setup-guide-title">
    <header>
      <div>
        <h2 id="setup-guide-title">开站步骤</h2>
        <p>站点还没有解析记录。按顺序完成下面几步，用户就可以使用了。</p>
      </div>
      <el-button type="text" @click="dismiss">不再显示</el-button>
    </header>
    <ol>
      <li v-for="step in steps" :key="step.path">
        <div>
          <strong>{{ step.title }}</strong>
          <p>{{ step.desc }}</p>
        </div>
        <el-button size="small" @click="$router.push(step.path)">{{ step.action }}</el-button>
      </li>
    </ol>
  </section>
</template>

<script>
const KEY = 'rustdns.setupGuide'

export default {
  name: 'SetupGuide',
  data() {
    let hidden = false
    try { hidden = localStorage.getItem(KEY) === 'off' } catch (_) { /* Private browsing */ }
    return {
      visible: !hidden,
      steps: [
        { title: '填写站点信息', desc: '设置站点名称、Logo 和联系方式。', action: '去设置', path: '/site/settings' },
        { title: '连接 DNS 供应商', desc: '填写阿里云、腾讯云、Cloudflare 等平台的接口密钥。', action: '去连接', path: '/dns-config/accounts' },
        { title: '导入域名', desc: '从供应商导入主域名，并设置价格。', action: '去导入', path: '/dns-config/domain-list' },
        { title: '创建一条解析', desc: '自己先试一次，确认解析可以正常生效。', action: '去创建', path: '/record-admin/record-list?tab=active' }
      ]
    }
  },
  methods: {
    dismiss() {
      this.visible = false
      try { localStorage.setItem(KEY, 'off') } catch (_) { /* Private browsing */ }
    }
  }
}
</script>

<style scoped>
.setup-guide { margin-bottom: 16px; padding: 18px 20px 8px; border: 1px solid var(--c-line); border-radius: 6px; background: var(--c-panel); }
header { display: flex; align-items: flex-start; justify-content: space-between; }
h2 { margin: 0; font-size: 16px; font-weight: 600; }
p { margin: 3px 0 0; color: var(--c-muted); font-size: 14px; line-height: 1.6; }
ol { margin: 10px 0 0; padding: 0; list-style: none; counter-reset: step; }
li { display: flex; align-items: center; justify-content: space-between; padding: 12px 0; border-top: 1px solid var(--c-line); counter-increment: step; }
li > div { flex: 1; min-width: 0; padding: 0 14px 0 30px; position: relative; }
li > div::before { content: counter(step) "."; position: absolute; left: 2px; top: 0; font-weight: 600; }
strong { font-weight: 600; }
</style>
