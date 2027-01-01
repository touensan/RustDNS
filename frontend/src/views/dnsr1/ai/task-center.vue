<template>
  <div class="app-container ai-task-center-page">
    <div class="task-center-head">
      <div>
        <div class="task-center-kicker">AI 检测</div>
        <h2>检测任务</h2>
        <p>每条解析子域名对应一组检测任务；可在同一页面查看任务队列和域名汇总。</p>
      </div>
    </div>

    <el-tabs v-model="activeTab" class="task-center-tabs" @tab-click="handleTabChange">
      <el-tab-pane label="任务列表" name="tasks">
        <risk-task v-if="activeTab === 'tasks'" />
      </el-tab-pane>
      <el-tab-pane label="域名与任务" name="domains">
        <ai-domains v-if="activeTab === 'domains'" />
      </el-tab-pane>
    </el-tabs>
  </div>
</template>

<script>
import RiskTask from '@/views/dnsr1/risk/task'
import AiDomains from '@/views/dnsr1/ai/domains'

export default {
  name: 'Dnsr1AiTaskCenter',
  components: { RiskTask, AiDomains },
  data() {
    return {
      activeTab: this.$route.query.view === 'domains' ? 'domains' : 'tasks'
    }
  },
  watch: {
    '$route.query.view'(value) {
      this.activeTab = value === 'domains' ? 'domains' : 'tasks'
    }
  },
  methods: {
    handleTabChange(tab) {
      const view = tab && tab.name === 'domains' ? 'domains' : 'tasks'
      this.$router.replace({ path: this.$route.path, query: Object.assign({}, this.$route.query, { view }) }).catch(() => {})
    }
  }
}
</script>

<style scoped>
.ai-task-center-page {
  padding-bottom: 24px;
}
.task-center-head {
  margin-bottom: 14px;
  padding: 20px 22px;
  border: 1px solid rgba(230, 232, 235, 0.9);
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.92);
  box-shadow: 0 14px 36px rgba(41, 45, 51, 0.08);
}
.task-center-kicker {
  color: var(--dnsr1-brand-primary, #45494f);
  font-size: 13px;
  font-weight: 800;
}
.task-center-head h2 {
  margin: 4px 0 6px;
  color: var(--dnsr1-brand-text, #172033);
  font-size: 24px;
}
.task-center-head p {
  margin: 0;
  color: #66758d;
  font-size: 14px;
  line-height: 1.7;
}
.task-center-tabs {
  padding: 0 18px 18px;
  border: 1px solid rgba(230, 232, 235, 0.9);
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.94);
}
.task-center-tabs /deep/ > .el-tabs__header {
  margin: 0;
  padding-top: 4px;
}
.task-center-tabs /deep/ > .el-tabs__content > .el-tab-pane > .app-container {
  padding: 18px 0 0;
}
@media (max-width: 767px) {
  .task-center-head {
    padding: 16px;
  }
  .task-center-tabs {
    padding: 0 12px 12px;
  }
}
</style>
