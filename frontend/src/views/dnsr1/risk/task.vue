<template>
  <div class="app-container risk-task-page">
    <el-form ref="queryForm" :model="queryParams" size="small" :inline="true" v-show="showSearch" label-width="88px" class="risk-task-query">
      <el-form-item label="任务单号" prop="taskNo">
        <el-input v-model="queryParams.taskNo" clearable placeholder="请输入任务单号" style="width: 220px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="解析ID" prop="recordId">
        <el-input v-model="queryParams.recordId" clearable placeholder="请输入解析ID" style="width: 160px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="风险等级" prop="riskLevel">
        <el-select v-model="queryParams.riskLevel" clearable placeholder="请选择风险等级" style="width: 160px">
          <el-option v-for="item in riskOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item label="任务状态" prop="status">
        <el-select v-model="queryParams.status" clearable placeholder="请选择任务状态" style="width: 160px">
          <el-option v-for="item in taskStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item>
        <el-button type="primary" icon="el-icon-search" size="mini" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" size="mini" @click="resetQuery">重置</el-button>
      </el-form-item>
    </el-form>

    <el-row :gutter="10" class="mb8 risk-task-toolbar">
      <el-col :span="1.5">
        <dnsr1-batch-actions
          :selected-count="selectedTaskIds.length"
          :actions="taskBatchActions"
          @command="handleBatchCommand"
        />
      </el-col>
      <el-col :span="1.5">
        <el-button type="primary" plain icon="el-icon-plus" size="mini" @click="handleAdd" v-hasPermi="['dnsr1:risk:task:add']">新增</el-button>
      </el-col>
      <el-col :span="1.5">
        <el-button icon="el-icon-download" size="mini" @click="handleExport">导出</el-button>
      </el-col>
      <right-toolbar :showSearch.sync="showSearch" @queryTable="getList"></right-toolbar>
    </el-row>

    <el-table v-loading="loading" :data="taskList" class="risk-task-table" @selection-change="handleSelectionChange">
      <template slot="empty">
        <friendly-empty
          title="暂无检测任务"
          description="页面已经加载完成，当前筛选条件下没有任务。你可以新建检测任务，或者重置筛选后查看全部任务。"
          icon="el-icon-search"
        >
          <el-button size="mini" icon="el-icon-refresh" @click="resetQuery">重置筛选</el-button>
          <el-button type="primary" size="mini" icon="el-icon-plus" @click="handleAdd" v-hasPermi="['dnsr1:risk:task:add']">新建检测任务</el-button>
        </friendly-empty>
      </template>
      <el-table-column type="selection" width="55" align="center" />
      <el-table-column label="任务单号" align="center" prop="taskNo" min-width="170" show-overflow-tooltip />
      <el-table-column label="解析ID" align="center" prop="recordId" width="90" />
      <el-table-column label="解析" align="center" prop="fqdn" min-width="180" show-overflow-tooltip />
      <el-table-column label="目标URL" align="center" prop="targetUrl" min-width="220" show-overflow-tooltip />
      <el-table-column label="状态" align="center" width="110"><template slot-scope="scope">{{ dnsr1StatusText(scope.row.status, 'task') }}</template></el-table-column>
      <el-table-column label="等级" align="center" prop="riskLevel" width="90">
        <template slot-scope="scope">
          <el-tag :type="optionType(riskOptions, scope.row.riskLevel)">{{ optionLabel(riskOptions, scope.row.riskLevel) }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column label="风险分" align="center" prop="riskScore" width="80" />
      <el-table-column label="怀疑分" align="center" width="90">
        <template slot-scope="scope">
          <el-tag v-if="(scope.row.suspicionScore || 0) >= 70" size="mini" type="warning">{{ scope.row.suspicionScore }}</el-tag>
          <span v-else>{{ scope.row.suspicionScore === undefined || scope.row.suspicionScore === null ? '-' : scope.row.suspicionScore }}</span>
        </template>
      </el-table-column>
      <el-table-column label="怀疑原因" align="center" prop="suspicionReason" min-width="220" show-overflow-tooltip />
      <el-table-column label="规则命中" align="center" prop="ruleHitCount" width="90" />
      <el-table-column label="模型状态" align="center" width="110"><template slot-scope="scope">{{ dnsr1StatusText(scope.row.modelStatus, 'model') }}</template></el-table-column>
      <el-table-column label="描述词" align="center" min-width="220" show-overflow-tooltip>
        <template slot-scope="scope">{{ localizeDnsr1Text(scope.row.modelDescription || scope.row.modelSummary) || '-' }}</template>
      </el-table-column>
      <el-table-column label="队列信息" align="center" min-width="120" show-overflow-tooltip><template slot-scope="scope">{{ localizeDnsr1Text(scope.row.queueInfoText) }}</template></el-table-column>
      <el-table-column label="耗时" align="center" prop="modelElapsedText" width="100" />
      <el-table-column label="处置" align="center" width="120"><template slot-scope="scope">{{ dnsr1StatusText(scope.row.dispositionStatus, 'disposition') }}</template></el-table-column>
      <el-table-column label="复核" align="center" width="110"><template slot-scope="scope">{{ dnsr1StatusText(scope.row.reviewStatus, 'review') }}</template></el-table-column>
      <el-table-column label="最近消息" align="center" min-width="180" show-overflow-tooltip><template slot-scope="scope">{{ localizeDnsr1Text(scope.row.lastMessage) }}</template></el-table-column>
      <el-table-column label="创建时间" align="center" prop="createTime" width="170">
        <template slot-scope="scope">{{ parseTime(scope.row.createTime) }}</template>
      </el-table-column>
      <el-table-column label="操作" align="center" class-name="small-padding fixed-width mobile-action-column" :fixed="isMobileTable ? false : 'right'" :width="isMobileTable ? 160 : 300">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-search" @click="handleRules(scope.row)" v-hasPermi="['dnsr1:risk:task:rule']">规则</el-button>
          <el-button size="mini" type="text" icon="el-icon-upload2" @click="handleModel(scope.row)" v-hasPermi="['dnsr1:risk:task:model']">模型</el-button>
          <el-button size="mini" type="text" icon="el-icon-refresh" @click="handlePoll(scope.row)" v-hasPermi="['dnsr1:risk:task:model']">轮询</el-button>
          <el-button size="mini" type="text" icon="el-icon-warning-outline" @click="openDispose(scope.row)" v-hasPermi="['dnsr1:risk:task:dispose']">处置</el-button>
          <el-button size="mini" type="text" icon="el-icon-finished" @click="openReview(scope.row)" v-hasPermi="['dnsr1:risk:task:review']">复核</el-button>
          <el-button size="mini" type="text" icon="el-icon-delete" @click="handleDelete(scope.row)" v-hasPermi="['dnsr1:risk:task:remove']">删除</el-button>
        </template>
      </el-table-column>
    </el-table>

    <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    <el-dialog title="新增检测任务" :visible.sync="open" width="720px" append-to-body class="risk-task-dialog">
      <el-form ref="form" :model="form" :rules="rules" label-width="130px">
        <el-row :gutter="16">
          <el-col :span="12"><el-form-item label="解析记录ID" prop="recordId"><el-input-number v-model="form.recordId" :min="1" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :span="12"><el-form-item label="反代站点ID"><el-input-number v-model="form.proxySiteId" :min="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :span="24"><el-form-item label="目标URL"><el-input v-model="form.targetUrl" placeholder="为空时由后端按解析或反代站点推断" /></el-form-item></el-col>
          <el-col :span="12"><el-form-item label="来源类型"><el-select v-model="form.sourceType" style="width:100%"><el-option label="链接URL" value="URL" /></el-select></el-form-item></el-col>
          <el-col :span="12"><el-form-item label="执行规则"><el-switch v-model="form.runRuleEngine" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
          <el-col :span="12"><el-form-item label="提交模型"><el-switch v-model="form.runModelDetection" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
          <el-col :span="12"><el-form-item label="自动处置"><el-switch v-model="form.autoDispose" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
          <el-col :span="24"><el-form-item label="内容快照"><el-input v-model="form.contentSnapshot" type="textarea" :rows="4" /></el-form-item></el-col>
          <el-col :span="24"><el-form-item label="备注"><el-input v-model="form.remark" type="textarea" :rows="3" /></el-form-item></el-col>
        </el-row>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitForm">确 定</el-button>
        <el-button @click="open = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="人工处置" :visible.sync="disposeOpen" width="560px" append-to-body class="risk-task-dialog">
      <el-form ref="disposeForm" :model="disposeForm" :rules="disposeRules" label-width="110px">
        <el-form-item label="任务单号"><el-input v-model="disposeForm.taskNo" disabled /></el-form-item>
        <el-form-item label="处置动作" prop="action">
          <el-select v-model="disposeForm.action" style="width:100%">
            <el-option label="暂停解析和站点" value="PAUSE_RECORD_AND_SITE" />
            <el-option label="暂停解析" value="PAUSE_RECORD" />
            <el-option label="暂停站点" value="PAUSE_SITE" />
            <el-option label="恢复解析" value="RESUME_RECORD" />
            <el-option label="恢复站点" value="RESUME_SITE" />
            <el-option label="标记安全" value="MARK_SAFE" />
            <el-option label="进入复核" value="MARK_REVIEW" />
          </el-select>
        </el-form-item>
        <el-form-item label="原因" prop="reason"><el-input v-model="disposeForm.reason" type="textarea" :rows="4" /></el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitDispose">确 定</el-button>
        <el-button @click="disposeOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="人工复核" :visible.sync="reviewOpen" width="560px" append-to-body class="risk-task-dialog">
      <el-form ref="reviewForm" :model="reviewForm" :rules="reviewRules" label-width="110px">
        <el-form-item label="任务单号"><el-input v-model="reviewForm.taskNo" disabled /></el-form-item>
        <el-form-item label="复核结果" prop="reviewResult">
          <el-select v-model="reviewForm.reviewResult" style="width:100%">
            <el-option label="确认风险" value="CONFIRMED_RISK" />
            <el-option label="误判解除" value="FALSE_POSITIVE" />
            <el-option label="人工确认安全" value="SAFE" />
            <el-option label="需要观察" value="NEED_OBSERVE" />
          </el-select>
        </el-form-item>
        <el-form-item label="恢复解析"><el-switch v-model="reviewForm.resumeRecord" :active-value="1" :inactive-value="0" /></el-form-item>
        <el-form-item label="恢复站点"><el-switch v-model="reviewForm.resumeProxySite" :active-value="1" :inactive-value="0" /></el-form-item>
        <el-form-item label="复核备注" prop="reviewRemark"><el-input v-model="reviewForm.reviewRemark" type="textarea" :rows="4" /></el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitReview">确 定</el-button>
        <el-button @click="reviewOpen = false">取 消</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import Dnsr1BatchActions from '../components/Dnsr1BatchActions'
import {
  listRiskTask,
  addRiskTask,
  runRiskRules,
  submitRiskModel,
  pollRiskModel,
  disposeRiskTask,
  reviewRiskTask,
  delRiskTask
} from '@/api/dnsr1/risk'
import { optionLabel, optionType, riskLevelOptions } from '../components/options'
import { parseTime } from '@/utils/ruoyi'
import { exportRowsToExcel, loadPagedRows } from '@/utils/dnsr1Excel'
import { dnsr1StatusText, localizeDnsr1Text } from '@/utils/dnsr1Status'

export default {
  name: 'Dnsr1RiskTask',
  components: { Dnsr1BatchActions },
  data() {
    return {
      loading: true,
      showSearch: true,
      open: false,
      disposeOpen: false,
      reviewOpen: false,
      total: 0,
      taskList: [],
      selectedTaskIds: [],
      riskOptions: riskLevelOptions,
      taskStatusOptions: [
        { label: '待处理', value: 'PENDING' }, { label: '检测中', value: 'SUBMITTED' },
        { label: '正常', value: 'SAFE' }, { label: '有风险', value: 'RISKY' },
        { label: '待复核', value: 'REVIEW' }, { label: '待议', value: 'HOLD' },
        { label: '已处置', value: 'DISPOSED' }, { label: '失败', value: 'FAILED' }
      ],
      form: {},
      disposeForm: {},
      reviewForm: {},
      rules: { recordId: [{ required: true, message: '解析记录ID不能为空', trigger: 'blur' }] },
      disposeRules: {
        action: [{ required: true, message: '处置动作不能为空', trigger: 'change' }],
        reason: [{ required: true, message: '原因不能为空', trigger: 'blur' }]
      },
      reviewRules: {
        reviewResult: [{ required: true, message: '复核结果不能为空', trigger: 'change' }],
        reviewRemark: [{ required: true, message: '复核备注不能为空', trigger: 'blur' }]
      },
      queryParams: { pageNum: 1, pageSize: 10, taskNo: undefined, recordId: undefined, riskLevel: undefined, status: undefined }
    }
  },
  computed: {
    isMobileTable() {
      return this.$store.state.app.device === 'mobile' || (typeof window !== 'undefined' && window.innerWidth <= 768)
    },
    taskBatchActions() {
      const none = this.selectedTaskIds.length === 0
      return [
        { command: 'rules', label: '运行规则检测', icon: 'el-icon-search', permission: 'dnsr1:risk:task:rule', disabled: none },
        { command: 'model', label: '提交模型检测', icon: 'el-icon-upload2', permission: 'dnsr1:risk:task:model', disabled: none },
        { command: 'poll', label: '轮询模型结果', icon: 'el-icon-refresh', permission: 'dnsr1:risk:task:model', disabled: none },
        { command: 'delete', label: '删除任务', icon: 'el-icon-delete', permission: 'dnsr1:risk:task:remove', disabled: none, divided: true }
      ]
    }
  },
  created() {
    this.getList()
  },
  methods: {
    dnsr1StatusText,
    localizeDnsr1Text,
    optionLabel,
    optionType,
    parseTime,
    getList() {
      this.loading = true
      listRiskTask(this.queryParams).then(response => {
        this.taskList = response.rows || []
        this.total = response.total || 0
        this.selectedTaskIds = []
        this.loading = false
      }).catch(() => {
        this.loading = false
      })
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.resetForm('queryForm')
      this.handleQuery()
    },
    handleSelectionChange(selection) {
      this.selectedTaskIds = selection.map(item => item.id)
    },
    handleAdd() {
      this.form = { sourceType: 'URL', runRuleEngine: 1, runModelDetection: 0, autoDispose: 0 }
      this.open = true
    },
    async handleExport() {
      const rows = await loadPagedRows(listRiskTask, this.queryParams)
      exportRowsToExcel({
        fileName: `风控任务_${this.parseTime(new Date(), '{y}{m}{d}{h}{i}{s}')}.xlsx`,
        sheetName: '风控任务',
        columns: [
          { label: '任务单号', value: row => row.taskNo || '' },
          { label: '解析ID', value: row => row.recordId || '' },
          { label: '解析域名', value: row => row.fqdn || '' },
          { label: '目标URL', value: row => row.targetUrl || '' },
          { label: '状态', value: row => this.dnsr1StatusText(row.status, 'task') },
          { label: '风险等级', value: row => this.optionLabel(this.riskOptions, row.riskLevel) },
          { label: '风险分', value: row => row.riskScore || 0 },
          { label: '怀疑分', value: row => row.suspicionScore || 0 },
          { label: '怀疑原因', value: row => row.suspicionReason || '' },
          { label: '规则命中', value: row => row.ruleHitCount || 0 },
          { label: '模型状态', value: row => this.dnsr1StatusText(row.modelStatus, 'model') },
          { label: '描述词', value: row => this.localizeDnsr1Text(row.modelDescription || row.modelSummary) },
          { label: '队列信息', value: row => this.localizeDnsr1Text(row.queueInfoText) },
          { label: '耗时', value: row => row.modelElapsedText || '' },
          { label: '处置', value: row => this.dnsr1StatusText(row.dispositionStatus, 'disposition') },
          { label: '复核', value: row => this.dnsr1StatusText(row.reviewStatus, 'review') },
          { label: '最近消息', value: row => this.localizeDnsr1Text(row.lastMessage) },
          { label: '创建时间', value: row => this.parseTime(row.createTime) }
        ],
        rows
      })
      this.$modal.msgSuccess('风控任务已导出')
    },
    submitForm() {
      this.$refs.form.validate(valid => {
        if (!valid) return
        addRiskTask(this.form).then(() => {
          this.$modal.msgSuccess('检测任务已创建')
          this.open = false
          this.getList()
        })
      })
    },
    handleRules(row) {
      runRiskRules(row.id).then(() => { this.$modal.msgSuccess('规则检测完成'); this.getList() })
    },
    handleModel(row) {
      submitRiskModel(row.id).then(() => { this.$modal.msgSuccess('模型任务已提交'); this.getList() })
    },
    handlePoll(row) {
      pollRiskModel(row.id).then(() => { this.$modal.msgSuccess('模型结果已轮询'); this.getList() })
    },
    openDispose(row) {
      this.disposeForm = { id: row.id, taskNo: row.taskNo, action: 'MARK_REVIEW', reason: '' }
      this.disposeOpen = true
    },
    submitDispose() {
      this.$refs.disposeForm.validate(valid => {
        if (!valid) return
        this.$modal.confirm('确认执行该风险处置动作吗？').then(() => {
          return disposeRiskTask(this.disposeForm.id, { action: this.disposeForm.action, reason: this.disposeForm.reason })
        }).then(() => {
          this.$modal.msgSuccess('处置完成')
          this.disposeOpen = false
          this.getList()
        }).catch(() => {})
      })
    },
    openReview(row) {
      this.reviewForm = { id: row.id, taskNo: row.taskNo, reviewResult: 'NEED_OBSERVE', resumeRecord: 0, resumeProxySite: 0, reviewRemark: '' }
      this.reviewOpen = true
    },
    submitReview() {
      this.$refs.reviewForm.validate(valid => {
        if (!valid) return
        reviewRiskTask(this.reviewForm.id, {
          reviewResult: this.reviewForm.reviewResult,
          reviewRemark: this.reviewForm.reviewRemark,
          resumeRecord: this.reviewForm.resumeRecord,
          resumeProxySite: this.reviewForm.resumeProxySite
        }).then(() => {
          this.$modal.msgSuccess('复核完成')
          this.reviewOpen = false
          this.getList()
        })
      })
    },
    handleDelete(row) {
      this.$modal.confirm('确认删除该检测任务吗？').then(() => delRiskTask(row.id)).then(() => {
        this.$modal.msgSuccess('已删除')
        this.getList()
      }).catch(() => {})
    },
    handleBatchCommand(command) {
      if (command === 'rules') {
        this.runTaskBatch('运行规则检测', id => runRiskRules(id))
      } else if (command === 'model') {
        this.runTaskBatch('提交模型检测', id => submitRiskModel(id))
      } else if (command === 'poll') {
        this.runTaskBatch('轮询模型结果', id => pollRiskModel(id))
      } else if (command === 'delete') {
        this.runTaskBatch('删除任务', id => delRiskTask(id))
      }
    },
    runTaskBatch(label, handler) {
      if (!this.selectedTaskIds.length) {
        this.$modal.msgWarning('请先勾选检测任务')
        return
      }
      this.$modal.confirm('确认对选中的 ' + this.selectedTaskIds.length + ' 个检测任务执行“' + label + '”吗？').then(() => {
        return Promise.all(this.selectedTaskIds.map(id => handler(id)))
      }).then(() => {
        this.$modal.msgSuccess(label + '完成')
        this.getList()
      }).catch(() => {})
    }
  }
}
</script>

<style scoped>
@media (max-width: 768px) {
  .risk-task-page {
    padding: 10px;
    overflow-x: hidden;
  }

  .risk-task-query /deep/ .el-form-item {
    display: block;
    margin-right: 0;
  }

  .risk-task-query /deep/ .el-form-item__content,
  .risk-task-query /deep/ .el-input,
  .risk-task-query /deep/ .el-select {
    width: 100% !important;
  }

  .risk-task-toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 0;
  }

  .risk-task-toolbar /deep/ .el-col {
    width: auto;
    margin-bottom: 0;
  }

  .risk-task-table /deep/ .el-table__body-wrapper,
  .risk-task-table /deep/ .el-table__header-wrapper {
    overflow-x: auto;
  }

  .risk-task-table /deep/ .el-table__header,
  .risk-task-table /deep/ .el-table__body {
    min-width: 1320px;
  }

  .risk-task-table /deep/ .mobile-action-column .cell {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 2px 8px;
  }

  .risk-task-dialog /deep/ .el-dialog {
    width: calc(100vw - 20px) !important;
    max-width: calc(100vw - 20px);
    margin-top: 5vh !important;
  }

  .risk-task-dialog /deep/ .el-dialog__body {
    padding: 16px 14px;
  }

  .risk-task-dialog /deep/ .el-form-item__label {
    float: none;
    display: block;
    width: auto !important;
    padding: 0 0 6px;
    text-align: left;
  }

  .risk-task-dialog /deep/ .el-form-item__content {
    margin-left: 0 !important;
  }

  .risk-task-dialog /deep/ .el-col {
    width: 100%;
  }
}
</style>
