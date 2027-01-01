<template>
  <div class="app-container realname-doc">
    <p class="lead">先选一种方式，再到腾讯云或阿里云拿密钥，最后填进站点配置。两家选一家就够，也可以同时开启几种，让用户自己选。</p>

    <h2>选哪种方式</h2>
    <div class="doc-table">
      <table>
        <thead><tr><th>方式</th><th>参考价格</th><th>能确认什么</th><th>用户怎么操作</th></tr></thead>
        <tbody>
          <tr><td>阿里云 · 姓名和身份证核对</td><td>0.2 元/次</td><td rowspan="2">姓名和身份证号是一对。不能确认是本人提交</td><td rowspan="2">填写后马上出结果</td></tr>
          <tr><td>腾讯云 · 姓名和身份证核对</td><td>0.3 元/次</td></tr>
          <tr><td>阿里云 · 人脸核身</td><td>1 元/次</td><td rowspan="2">身份信息正确，并且是本人在操作</td><td>在当前设备上刷脸</td></tr>
          <tr><td>腾讯云 · 人脸核身</td><td>1.2 元/次</td><td>微信扫码刷脸</td></tr>
          <tr><td>手动审核</td><td>免费</td><td>由你自己判断</td><td>提交后等待审核</td></tr>
        </tbody>
      </table>
    </div>
    <ul>
      <li>想省钱，选姓名和身份证核对。要求确认是本人，选人脸核身。</li>
      <li>阿里云的两种方式都要求云账号完成企业实名，腾讯云人脸核身也一样。没有企业账号时，可以先用手动审核。</li>
      <li>价格于 2027 年 1 月查询，会有变动，以官网为准：<a v-bind="link(urls.tcPrice)">腾讯云价格</a>、<a v-bind="link(urls.aliId2Price)">阿里云信息核验价格</a>、<a v-bind="link(urls.aliFacePrice)">阿里云人脸价格</a>。</li>
      <li>核验未通过也可能收费。程序限制每个用户每天最多提交 10 次，建议再到云平台设置费用提醒。</li>
    </ul>

    <h2>腾讯云</h2>
    <ol>
      <li>登录腾讯云，打开 <a v-bind="link(urls.tcConsole)">人脸核身控制台</a>，按提示开通服务。</li>
      <li>打开 <a v-bind="link(urls.tcKey)">API 密钥管理</a>，新建密钥，记下 SecretId 和 SecretKey。建议用只有人脸核身权限的子账号。</li>
      <li>只做姓名和身份证核对，到这里就够了。</li>
      <li>
        要用人脸核身，在控制台「自助接入」新建业务流程，这样选：
        <ul>
          <li>应用场景：微信 H5（浮层/普通模式）</li>
          <li>核身方式：增强版人脸核身，跟权威库比对</li>
          <li>是否需要在微信外打开：是</li>
        </ul>
      </li>
      <li>审核通过后，复制这条业务流程的 RuleId。</li>
    </ol>
    <p>官方文档：<a v-bind="link(urls.tcStart)">快速入门</a>、<a v-bind="link(urls.tcH5)">微信 H5 接入</a>、<a v-bind="link(urls.tcId2)">身份信息核验接口</a></p>

    <h2>阿里云</h2>
    <ol>
      <li>
        按需要开通服务：
        <ul>
          <li>姓名和身份证核对：<a v-bind="link(urls.aliInfo)">开通「信息核验」</a></li>
          <li>人脸核身：<a v-bind="link(urls.aliOpen)">开通「金融级实人认证」</a></li>
        </ul>
      </li>
      <li>打开 <a v-bind="link(urls.aliKey)">AccessKey 管理</a>，创建密钥，记下 AccessKey ID 和 AccessKey Secret。建议用单独的 RAM 用户，只给对应权限：信息核验是 <code>AliyunYundunCloudAuthFullAccess</code>，人脸核身是 <code>AliyunAntCloudAuthFullAccess</code>。</li>
      <li>只做姓名和身份证核对，到这里就够了。</li>
      <li>要用人脸核身，<a v-bind="link(urls.aliScene)">新增一个认证场景</a>，认证方案选「金融级实人认证」，接入方式选 H5，然后复制场景 ID。</li>
    </ol>
    <p>官方文档：<a v-bind="link(urls.aliServer)">人脸服务端接入</a></p>

    <h2>填进 RustDNS</h2>
    <ol>
      <li>打开「站点配置 → 实名认证」，点「新增」。</li>
      <li>选择认证方式，填入刚才拿到的密钥，打开「开启实名」，点「确定」。</li>
      <li>用普通账号登录，进入「实名认证」，提交一次自己的信息。显示「已实名」就接好了。</li>
    </ol>
    <el-button v-hasPermi="['dnsr1:realname:config:edit']" type="primary" @click="$router.push('/site/settings?tab=identity')">去填写密钥</el-button>

    <h2>没有成功怎么办</h2>
    <ul>
      <li>提示「实名服务暂不可用」：打开站点日志，搜索 <code>identity provider returned an error</code>，同一行有云平台的错误代码。常见原因是密钥填错、服务没有开通或余额不足。</li>
      <li>日志里没有这一行：检查服务器能否访问外网，以及服务器时间是否准确。</li>
      <li>腾讯云二维码只能在微信里打开：检查业务流程的「是否需要在微信外打开」是否选了「是」。</li>
      <li>阿里云刷脸页打不开摄像头：站点要用 HTTPS 访问，并换成手机自带浏览器再试。</li>
    </ul>

    <h2>备份</h2>
    <p>姓名和证件号加密保存，密钥在数据目录的 <code>secrets/realname.key</code>。迁移或备份站点时，数据目录要和数据库一起备份。丢失后，需要重新填写接口密钥，已经通过的认证不受影响。</p>
  </div>
</template>

<script>
export default {
  name: 'Dnsr1RealnameGuide',
  data() {
    const tc = 'https://cloud.tencent.com/document/'
    const ali = 'https://help.aliyun.com/zh/id-verification/'
    return {
      urls: {
        tcPrice: tc + 'product/1007/56804',
        tcConsole: 'https://console.cloud.tencent.com/faceid/access',
        tcKey: 'https://console.cloud.tencent.com/cam/capi',
        tcStart: tc + 'product/1007/30999',
        tcH5: tc + 'product/1007/78124',
        tcId2: tc + 'api/1007/33188',
        aliId2Price: ali + 'information-verification/product-overview/eo5ytn0ml54ddd8f',
        aliFacePrice: ali + 'financial-grade-id-verification/product-overview/billing-overview',
        aliInfo: ali + 'information-verification/bzagds5rl241tuv2',
        aliOpen: ali + 'financial-grade-id-verification/user-guide/activate-id-verification-for-financial-services',
        aliKey: 'https://ram.console.aliyun.com/manage/ak',
        aliScene: ali + 'financial-grade-id-verification/user-guide/add-an-authentication-scenario',
        aliServer: ali + 'financial-grade-id-verification/server-side-integration-2'
      }
    }
  },
  methods: {
    link(href) {
      return { href, target: '_blank', rel: 'noopener noreferrer' }
    }
  }
}
</script>

<style scoped>
.realname-doc { max-width: 860px; font-size: 15px; line-height: 1.8; color: var(--brand-text); }
.realname-doc h2 { margin: 32px 0 10px; font-size: 18px; font-weight: 600; }
.realname-doc p { margin: 10px 0; }
.realname-doc ul, .realname-doc ol { margin: 10px 0; padding-left: 22px; }
.realname-doc li { margin: 6px 0; }
.realname-doc a { text-decoration: underline; text-underline-offset: 3px; }
.realname-doc code { padding: 1px 5px; border-radius: 3px; background: var(--control-surface); overflow-wrap: anywhere; }
.doc-table { overflow-x: auto; }
.doc-table table { width: 100%; min-width: 620px; border-collapse: collapse; font-size: 14px; }
.doc-table th, .doc-table td { padding: 10px 12px; border: 1px solid var(--console-line); text-align: left; vertical-align: middle; }
.doc-table td:nth-child(2) { white-space: nowrap; }
.doc-table th { background: var(--control-surface); font-weight: 600; }
</style>
