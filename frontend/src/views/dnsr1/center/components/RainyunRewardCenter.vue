<template>
  <el-form class="redeem" @submit.native.prevent="submit">
    <div class="rd-section"><i class="el-icon-postcard" /><div><h2>兑换积分</h2><p>输入站长提供的兑换码。每个账号对同一码限兑一次。</p></div></div>
    <el-form-item label="兑换码"><el-input v-model.trim="code" maxlength="64" autocomplete="off" placeholder="请输入兑换码" clearable /></el-form-item>
    <el-button type="primary" native-type="submit" :disabled="!code" :loading="busy">确认兑换</el-button>
    <p role="status">{{ message }}</p>
  </el-form>
</template>
<script>
import { redeemExchangeCode } from '@/api/dnsr1/exchange'
export default {
  name: 'RedeemPoints',
  data: () => ({ code: '', message: '', busy: false }),
  methods: {
    async submit() {
      if (this.busy || !this.code) return
      this.busy = true
      this.message = ''
      try {
        const { data } = await redeemExchangeCode({ code: this.code })
        this.message = '已到账 ' + data.points + ' 积分'
        this.code = ''
        this.$emit('balance-changed')
      } finally { this.busy = false }
    }
  }
}
</script>
<style scoped>.redeem { max-width:620px; padding:12px; color:var(--brand-text); }</style>
