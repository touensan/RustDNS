<template>
  <div class="app-container">
    <div class="rd-section"><i class="el-icon-postcard" /><div><h2>生成兑换码</h2><p>每个账号限兑一次。多人共用时，调高每码可用次数。</p></div></div>
    <el-form label-position="top" class="issue-form" @submit.native.prevent="issue">
      <el-form-item label="每次兑换积分"><el-input-number v-model="points" :min="0.0001" :max="100000" :precision="4" controls-position="right" /></el-form-item>
      <el-form-item label="生成码数"><el-input-number v-model="count" :min="1" :max="100" :precision="0" controls-position="right" /></el-form-item>
      <el-form-item label="每码可用次数"><el-input-number v-model="maxUses" :min="1" :max="10000" :precision="0" controls-position="right" /></el-form-item>
      <el-form-item label="有效期至"><el-date-picker v-model="expires" type="datetime" value-format="yyyy-MM-dd HH:mm:ss" placeholder="长期有效" /></el-form-item>
      <el-form-item class="wide" label="备注"><el-input v-model.trim="description" maxlength="160" placeholder="可选，将显示在积分流水中" /></el-form-item>
      <div class="wide"><el-button native-type="submit" type="primary" icon="el-icon-plus" :loading="busy" :disabled="!points || !count || !maxUses">生成兑换码</el-button>
        <span class="budget">最多发放 {{ Number(((points || 0) * (count || 0) * (maxUses || 0)).toFixed(4)) }} 积分</span>
      </div>
      <div v-if="codes" class="wide"><p>请及时复制保存，离开页面后不再展示。</p><el-input readonly type="textarea" :rows="5" :value="codes" @focus="$event.target.select()" /></div>
    </el-form>
  </div>
</template>
<script>
import { generateExchangeCodes } from '@/api/dnsr1/exchange'
import { fromServerTime } from '@/utils/ruoyi'
export default {
  name: 'CodeIssuer',
  data: () => ({ points: 10, count: 1, maxUses: 1, expires: null, description: '', codes: '', busy: false }),
  methods: {
    async issue() {
      if (this.busy || !this.points || !this.count || !this.maxUses) return
      if (this.expires && fromServerTime(this.expires) <= Date.now()) return this.$message.warning('请选择未来的到期时间')
      if (this.codes) {
        try { await this.$confirm('请确认已保存上批兑换码。继续生成将替换当前显示的结果。') } catch { return }
      }
      this.busy = true
      try {
        const { points, count, maxUses, description } = this
        const res = await generateExchangeCodes({ points: String(points), count, maxUses, description, expiresTime: this.expires || null })
        this.codes = res.data.map(item => item.codeValue).join('\n')
      } finally { this.busy = false }
    }
  }
}
</script>
<style scoped>
.issue-form { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,210px),1fr)); gap:0 20px; max-width:1100px; }
.issue-form .el-input-number,.issue-form .el-date-editor { width:100%; }
.wide { grid-column:1/-1; }
.budget { margin-left:12px; color:var(--brand-muted); font-size:13px; }
</style>
