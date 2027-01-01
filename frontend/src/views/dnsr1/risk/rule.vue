<template>
  <div class="legacy-sample-route">
    <el-alert
      title="封禁样本已升级为文章化样本库，这个旧入口已自动切换到新的编辑器页面。"
      type="info"
      :closable="false"
      show-icon
      class="sample-upgrade-tip"
    />
    <dnsr1-ai-samples />
  </div>
</template>

<script>
import Dnsr1AiSamples from '../ai/samples'

export default {
  name: 'Dnsr1RiskRule',
  components: { Dnsr1AiSamples }
}
</script>

<style scoped>
.sample-upgrade-tip {
  margin-bottom: 14px;
}
</style>
