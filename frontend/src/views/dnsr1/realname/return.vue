<template>
  <div class="realname-return">
    <div class="realname-return-card">
      <i class="el-icon-circle-check" />
      <h1>核验已提交</h1>
      <p>请回到原来的页面查看结果。这个页面可以关闭。</p>
      <el-button type="primary" @click="$router.push('/account/realname')">查看认证结果</el-button>
    </div>
  </div>
</template>

<script>
import { getToken } from '@/utils/auth'

export default {
  name: 'Dnsr1RealnameReturn',
  created() {
    // A phone that scanned the code has no session here, so it only sees this note.
    if (getToken()) this.$router.replace('/account/realname?checked=1')
  }
}
</script>

<style scoped>
.realname-return {
  min-height: 100vh;
  padding: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--c-canvas);
  color: var(--brand-text);
}
.realname-return-card {
  width: 100%;
  max-width: 420px;
  padding: 36px 28px;
  border-radius: var(--r-lg);
  box-shadow: var(--c-lift);
  background: var(--brand-surface);
  text-align: center;
}
.realname-return-card i { font-size: 44px; }
.realname-return-card h1 { margin: 16px 0 8px; font-size: 24px; }
.realname-return-card p { margin: 0 0 24px; line-height: 1.7; color: var(--brand-muted); }
</style>
