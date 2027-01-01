<template>
  <div v-if="session" class="impersonation-banner" role="status">
    <div class="impersonation-copy">
      <i class="el-icon-view" />
      <span>用户视角：<strong>{{ displayName }}</strong></span>
      <span class="impersonation-tip">当前权限、菜单和数据均来自该用户</span>
    </div>
    <el-button size="mini" type="warning" plain @click="handleExit">退出用户视角</el-button>
  </div>
</template>

<script>
import { getImpersonation, exitImpersonation } from '@/utils/impersonation'

export default {
  name: 'ImpersonationBanner',
  data() {
    return { session: getImpersonation() }
  },
  computed: {
    displayName() {
      return this.session && (this.session.nickName || this.session.userName || ('用户 ' + this.session.userId))
    }
  },
  methods: {
    handleExit() {
      const session = exitImpersonation()
      window.location.replace((session && session.returnPath) || '/')
    }
  }
}
</script>

<style scoped>
.impersonation-banner { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 46px; padding: 7px 18px; border-bottom: 1px solid #f0c36d; background: #fff6df; color: #7a4b00; box-sizing: border-box; }
.impersonation-copy { display: flex; align-items: center; gap: 8px; min-width: 0; }
.impersonation-tip { color: #9a6b1c; font-size: 12px; }
@media (max-width: 640px) {
  .impersonation-banner { padding: 7px 12px; }
  .impersonation-tip { display: none; }
  .impersonation-copy { font-size: 13px; }
}
</style>
