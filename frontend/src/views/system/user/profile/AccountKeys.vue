<template>
  <div class="wyp-keys">
    <el-alert title="当前版本暂未开放密钥管理，请联系管理员。" type="info" :closable="false" />
    <div v-if="false" class="wyp-accounts">
      <section class="wyp-key-pane is-current">
        <h3><i class="el-icon-key" />账号密钥</h3>
        <p>用同一把密钥调用域名解析 API、Pages 和 CLI。每把密钥的域名范围、操作权限和有效期可以单独设置。</p>
        <whiteyun-pages account :mobile="$store.getters.device === 'mobile'" />
      </section>
      <aside class="wyp-access">
        <h3>如何使用</h3>
        <a href="/api-docs.html#authentication" target="_blank" rel="noopener"><i class="el-icon-connection" /><span>接入域名解析 API<small>在服务端使用 X-API-Key</small></span><i class="el-icon-arrow-right" /></a>
        <a href="/whiteyun-pages/guide.html#install" target="_blank" rel="noopener"><i class="el-icon-monitor" /><span>在终端使用 CLI<small>手动发布，或交给编程助手</small></span><i class="el-icon-arrow-right" /></a>
        <a href="/api-docs.html#pages-api" target="_blank" rel="noopener"><i class="el-icon-folder-opened" /><span>调用 Pages API<small>发布、查询和管理文件</small></span><i class="el-icon-arrow-right" /></a>
        <p>新密钥默认永久有效。建议给每个工具单独创建，只勾选它需要的操作。不要将密钥放进网页或发到聊天中。</p>
      </aside>
    </div>
  </div>
</template>
<script>
import WhiteyunPages from '@/views/dnsr1/center/components/WhiteyunPages.vue'
export default {
  name: 'AccountKeys',
  components: { WhiteyunPages }
}
</script>
