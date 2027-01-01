<template>
  <div class="saas-takeover-notice">
    <i class="el-icon-lock" />
    <div>
      <strong>{{ title || '白云 SaaS 已接管' }}</strong>
      <p>{{ description || '当前接口由白云 SaaS 统一提供，本页相关上游设置已锁定，避免重复配置产生冲突。' }}</p>
      <el-tag size="mini" type="info">白云 SaaS 已接管</el-tag>
    </div>
  </div>
</template>

<script>
export default {
  name: 'SaasTakeoverNotice',
  props: {
    title: { type: String, default: '' },
    description: { type: String, default: '' }
  }
}
</script>

<style scoped>
.saas-takeover-notice {
  display: flex;
  gap: 14px;
  align-items: flex-start;
  padding: 18px;
  border: 1px solid #e6e8eb;
  border-radius: 10px;
  background: #f6f7f8;
  color: #425466;
}
.saas-takeover-notice > i {
  margin-top: 2px;
  color: #45494f;
  font-size: 22px;
}
.saas-takeover-notice strong { display: block; color: #172033; font-size: 16px; }
.saas-takeover-notice p { margin: 7px 0 10px; line-height: 1.7; }
</style>
