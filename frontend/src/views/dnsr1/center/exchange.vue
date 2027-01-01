<template>
  <div class="app-container user-exchange-page">
    <div class="page-nav"><el-button type="text" icon="el-icon-back" @click="$router.push('/index')">返回控制台</el-button><span>用户兑换中心</span></div>
    <rainyun-reward-center @balance-changed="handleBalanceChanged" />
  </div>
</template>

<script>
import RainyunRewardCenter from './components/RainyunRewardCenter'
export default {
  name: 'Dnsr1UserExchangeCenter',
  components: { RainyunRewardCenter },
  methods: { handleBalanceChanged() { this.$store.dispatch('GetInfo').catch(() => {}) } }
}
</script>

<style scoped>
.user-exchange-page{min-height:calc(100vh - 84px);background:var(--control-surface)}.page-nav{max-width:1120px;margin:0 auto 12px;display:flex;align-items:center;justify-content:space-between;color:#6b778b;font-size:13px}
</style>
