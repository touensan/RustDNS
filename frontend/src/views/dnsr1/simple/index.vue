<template>
  <div class="app-container simple-page">
    <el-card shadow="never" class="simple-card">
      <div class="simple-icon"><i :class="icon" /></div>
      <h2>{{ title }}</h2>
      <p>暂无数据</p>
      <el-button type="primary" plain icon="el-icon-back" @click="$router.push('/index')">返回首页</el-button>
    </el-card>
  </div>
</template>

<script>
export default {
  name: 'Dnsr1SimplePage',
  computed: {
    title() {
      return this.$route.meta && this.$route.meta.title ? this.$route.meta.title : '页面'
    },
    icon() {
      return this.$route.meta && this.$route.meta.icon ? 'el-icon-menu' : 'el-icon-menu'
    }
  }
}
</script>

<style scoped>
.simple-page {
  min-height: calc(100vh - 64px);
  display: flex;
  align-items: center;
  justify-content: center;
}
.simple-card {
  width: min(520px, 100%);
  text-align: center;
  padding: 24px 0;
}
.simple-icon {
  width: 68px;
  height: 68px;
  margin: 0 auto 14px;
  border-radius: 22px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #f6f7f8;
  color: #45494f;
  font-size: 30px;
}
.simple-card h2 {
  margin: 0 0 8px;
  color: #26324a;
  letter-spacing: 0;
}
.simple-card p {
  margin: 0 0 18px;
  color: #8a97aa;
}
</style>
