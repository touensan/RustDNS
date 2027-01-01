<template>
  <div class="app-container integration-test-page">
    <el-row :gutter="16">
      <el-col v-for="item in integrations" :key="item.type" :xs="24" :sm="12" :lg="8">
        <el-card shadow="never" class="test-card">
          <div class="test-head">
            <div>
              <div class="test-title">{{ item.title }}</div>
              <div class="test-desc">{{ item.desc }}</div>
            </div>
            <el-tag size="mini" :type="item.tagType">{{ item.tag }}</el-tag>
          </div>
          <el-form :model="testForms[item.type]" label-width="92px" size="small" class="mini-form">
            <el-form-item v-for="field in item.fields" :key="field.prop" :label="field.label">
              <el-input v-model="testForms[item.type][field.prop]" :placeholder="field.placeholder" />
            </el-form-item>
          </el-form>
          <el-button
            type="primary"
            plain
            size="small"
            icon="el-icon-connection"
            :loading="testingType === item.type"
            @click="runTest(item)"
          >执行测试</el-button>
        </el-card>
      </el-col>
    </el-row>

    <el-card v-if="lastResult" shadow="never" class="result-card">
      <div class="result-head">
        <div>
          <div class="test-title">{{ lastResult.title }}</div>
          <div class="test-desc">{{ lastResult.message }}</div>
        </div>
        <el-tag :type="levelType(lastResult.level)">
          {{ lastResult.success ? '测试通过' : '需要处理' }}
        </el-tag>
      </div>
      <div class="latency-line">
        <span>请求编号：{{ lastResult.requestId }}</span>
        <span v-if="lastResult.latencyMs !== null && lastResult.latencyMs !== undefined">接口延迟：{{ lastResult.latencyMs }}ms</span>
        <span v-if="lastResult.logId">日志ID：{{ lastResult.logId }}</span>
      </div>
      <el-timeline class="check-list">
        <el-timeline-item
          v-for="check in lastResult.checks || []"
          :key="check.name"
          :type="checkType(check.status)"
          :timestamp="check.name"
        >
          {{ check.message }}
        </el-timeline-item>
      </el-timeline>
      <el-collapse v-if="lastResult.requestSummary || lastResult.responseSummary || lastResult.errorMessage">
        <el-collapse-item title="高级摘要" name="advanced">
          <pre v-if="lastResult.requestSummary">{{ lastResult.requestSummary }}</pre>
          <pre v-if="lastResult.responseSummary">{{ lastResult.responseSummary }}</pre>
          <pre v-if="lastResult.errorMessage">{{ lastResult.errorMessage }}</pre>
        </el-collapse-item>
      </el-collapse>
    </el-card>

    <el-card shadow="never" class="log-card">
      <div class="log-title">测试日志</div>
      <el-form :inline="true" :model="queryParams" size="small">
        <el-form-item label="类型">
          <el-select v-model="queryParams.integrationType" clearable style="width: 180px">
            <el-option v-for="item in integrations" :key="item.type" :label="item.title" :value="item.backendType" />
          </el-select>
        </el-form-item>
        <el-form-item>
          <el-button type="primary" icon="el-icon-search" @click="getLogs">搜索</el-button>
          <el-button icon="el-icon-refresh" @click="resetLogs">重置</el-button>
        </el-form-item>
      </el-form>
      <el-table v-loading="logLoading" :data="logs">
        <el-table-column label="ID" prop="id" width="80" />
        <el-table-column label="类型" prop="integrationType" width="140" />
        <el-table-column label="结果" prop="success" width="90" align="center">
          <template slot-scope="scope">
            <el-tag :type="scope.row.success === 1 ? 'success' : 'danger'">{{ scope.row.success === 1 ? '通过' : '失败' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="延迟" prop="latencyMs" width="100">
          <template slot-scope="scope">{{ scope.row.latencyMs === null || scope.row.latencyMs === undefined ? '-' : scope.row.latencyMs + 'ms' }}</template>
        </el-table-column>
        <el-table-column label="说明" prop="remark" min-width="220" show-overflow-tooltip />
        <el-table-column label="错误" prop="errorMessage" min-width="220" show-overflow-tooltip />
        <el-table-column label="操作人" prop="operatorName" width="120" />
        <el-table-column label="时间" prop="createTime" width="170">
          <template slot-scope="scope">{{ parseTime(scope.row.createTime) }}</template>
        </el-table-column>
      </el-table>
      <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getLogs" />
    </el-card>
  </div>
</template>

<script>
import {
  testEpay,
  testSmtp,
  testBtPanel,
  testAggregateDns,
  testRiskDetection,
  testCdnfly,
  listIntegrationTestLog
} from '@/api/dnsr1/integrationTest'

export default {
  name: 'Dnsr1IntegrationTest',
  data() {
    return {
      testingType: '',
      lastResult: null,
      logLoading: false,
      logs: [],
      total: 0,
      queryParams: {
        pageNum: 1,
        pageSize: 10
      },
      testForms: {
        epay: {},
        smtp: { testEmail: '' },
        bt: {},
        dns: { domainId: '' },
        risk: { targetUrl: '', targetText: 'DNSR1接口测试' },
        cdnfly: { siteId: '', host: '', monitorType: 'bandwidth', startTime: '', endTime: '' }
      },
      integrations: [
        {
          type: 'epay',
          backendType: 'EPAY',
          title: '易支付',
          desc: '生成测试订单参数并访问网关首页。',
          tag: '资金链路',
          tagType: 'warning',
          fields: [],
          api: testEpay
        },
        {
          type: 'smtp',
          backendType: 'SMTP',
          title: 'SMTP邮箱',
          desc: '不填收件邮箱时只测试登录握手。',
          tag: '通知',
          tagType: 'info',
          fields: [{ prop: 'testEmail', label: '收件邮箱', placeholder: '可选，填写后发送测试邮件' }],
          api: testSmtp
        },
        {
          type: 'bt',
          backendType: 'BT_PANEL',
          title: '宝塔面板',
          desc: '读取站点列表，不创建真实业务站点。',
          tag: '运维',
          tagType: 'success',
          fields: [],
          api: testBtPanel
        },
        {
          type: 'dns',
          backendType: 'AGGREGATE_DNS',
          title: '聚合DNS',
          desc: '默认读取域名列表，可填测试域名ID。',
          tag: '解析',
          tagType: 'success',
          fields: [{ prop: 'domainId', label: '域名ID', placeholder: '可选' }],
          api: testAggregateDns
        },
        {
          type: 'risk',
          backendType: 'RISK_DETECTION',
          title: 'AI检测',
          desc: '按 api.php?action=create_task 提交测试 URL；URL 为空时提交文本。',
          tag: '风控',
          tagType: 'danger',
          fields: [
            { prop: 'targetUrl', label: '测试URL', placeholder: '可选，填写完整 URL' },
            { prop: 'targetText', label: '测试文本', placeholder: 'URL 为空时提交文本' }
          ],
          api: testRiskDetection
        },
        {
          type: 'cdnfly',
          backendType: 'CDNFLY',
          title: 'CDNFly',
          desc: '读取站点列表；填写站点或域名后同步测试实时统计。',
          tag: 'CDN检测',
          tagType: 'warning',
          fields: [
            { prop: 'siteId', label: '站点ID', placeholder: '可选，填写后读取单站点' },
            { prop: 'host', label: '域名', placeholder: '可选，用于实时统计' },
            { prop: 'monitorType', label: '监控类型', placeholder: '默认 bandwidth' },
            { prop: 'startTime', label: '开始时间', placeholder: '可选，YYYY-MM-DD HH:mm:ss' },
            { prop: 'endTime', label: '结束时间', placeholder: '可选，YYYY-MM-DD HH:mm:ss' }
          ],
          api: testCdnfly
        }
      ]
    }
  },
  created() {
    this.getLogs()
  },
  methods: {
    runTest(item) {
      this.testingType = item.type
      item.api(this.testForms[item.type]).then(response => {
        this.lastResult = response.data || {}
        if (this.lastResult.success) {
          this.$modal.msgSuccess(this.lastResult.message || '测试通过')
        } else {
          this.$modal.msgError(this.lastResult.message || '测试失败')
        }
        this.getLogs()
      }).finally(() => {
        this.testingType = ''
      })
    },
    getLogs() {
      this.logLoading = true
      listIntegrationTestLog(this.queryParams).then(response => {
        this.logs = response.rows || []
        this.total = response.total || 0
        this.logLoading = false
      }).catch(() => {
        this.logLoading = false
      })
    },
    resetLogs() {
      this.queryParams = { pageNum: 1, pageSize: 10 }
      this.getLogs()
    },
    levelType(level) {
      return level === 'success' ? 'success' : level === 'warning' ? 'warning' : 'danger'
    },
    checkType(status) {
      return status === 'pass' ? 'success' : status === 'warn' ? 'warning' : 'danger'
    }
  }
}
</script>

<style scoped>
.test-card,
.result-card,
.log-card {
  margin-bottom: 16px;
  border-radius: var(--r-md);
}
.test-head,
.result-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 14px;
}
.test-title,
.log-title {
  font-size: 16px;
  font-weight: 700;
  color: #1f2d3d;
}
.test-desc,
.latency-line {
  margin-top: 6px;
  color: #6b778c;
  line-height: 20px;
}
.latency-line {
  display: flex;
  flex-wrap: wrap;
  gap: 16px;
  margin-bottom: 12px;
}
.mini-form {
  min-height: 46px;
}
.check-list {
  margin-top: 12px;
}
pre {
  white-space: pre-wrap;
  word-break: break-all;
  margin: 0 0 10px;
  padding: 10px;
  background: #f6f7f8;
  border-radius: var(--r-md);
  color: #3b475d;
}
</style>
