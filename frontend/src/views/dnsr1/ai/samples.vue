<template>
  <div class="app-container ai-samples-page">
    <el-alert
      title="样本可以新增、编辑、停用或删除。带“测试站暂许”的样本统一按每小时少于 30 次访问、每日少于 200 位真实访客判断；其他明确违规样本仍按自身规则处理。"
      type="info"
      :closable="false"
      show-icon
      class="sample-tip"
    />
    <el-form :model="queryParams" size="small" :inline="true" label-width="72px" class="sample-query">
      <el-form-item label="样本名称">
        <el-input v-model="queryParams.ruleName" placeholder="名称关键词" clearable style="width: 220px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="标签/正文">
        <el-input v-model="queryParams.keyword" placeholder="标签、关键词、正文" clearable style="width: 220px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="作用范围">
        <el-select v-model="queryParams.sampleScope" clearable style="width: 130px" @change="handleQuery">
          <el-option label="全局基础规则" value="GLOBAL" />
          <el-option label="场景样本" value="SCENE" />
        </el-select>
      </el-form-item>
      <el-form-item label="状态">
        <el-select v-model="queryParams.status" clearable style="width: 120px" @change="handleQuery">
          <el-option label="启用" value="0" />
          <el-option label="停用" value="1" />
        </el-select>
      </el-form-item>
      <el-form-item label="自动封禁">
        <el-select v-model="queryParams.autoEnabled" clearable style="width: 120px" @change="handleQuery">
          <el-option label="已开启" :value="1" />
          <el-option label="仅复核" :value="0" />
        </el-select>
      </el-form-item>
      <el-form-item>
        <el-button type="primary" icon="el-icon-search" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" @click="resetQuery">重置</el-button>
        <el-button type="primary" plain icon="el-icon-plus" @click="openRule()">新增样本文章</el-button>
      </el-form-item>
    </el-form>

    <el-table v-loading="loading" :data="sampleList">
      <el-table-column label="ID" prop="id" width="78" align="center" />
      <el-table-column label="样本名称" min-width="220" show-overflow-tooltip>
        <template slot-scope="scope">
          <div class="sample-name">{{ scope.row.ruleName }}</div>
          <div class="sample-code">{{ scope.row.ruleCode }}</div>
        </template>
      </el-table-column>
      <el-table-column label="范围" width="110" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="scope.row.sampleScope === 'GLOBAL' ? 'info' : 'success'">
            {{ scope.row.sampleScope === 'GLOBAL' ? '全局基础' : '场景样本' }}
          </el-tag>
        </template>
      </el-table-column>
      <el-table-column label="测试站" width="142" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="testSitePolicy(scope.row).type">{{ testSitePolicy(scope.row).label }}</el-tag>
          <div class="sample-code">{{ testSitePolicy(scope.row).hint }}</div>
        </template>
      </el-table-column>
      <el-table-column label="标签" prop="sampleTags" min-width="180" show-overflow-tooltip />
      <el-table-column label="依据正文" min-width="320" show-overflow-tooltip>
        <template slot-scope="scope">{{ articlePreview(scope.row.articleContent) }}</template>
      </el-table-column>
      <el-table-column label="风险" width="110" align="center">
        <template slot-scope="scope">
          <div>{{ dnsr1StatusText(scope.row.riskLevel, 'risk') }}</div>
          <div class="sample-code">风险 {{ scope.row.riskScore || 0 }} 分</div>
          <div class="sample-code">怀疑 {{ sampleSuspicionScore(scope.row) }} 分</div>
        </template>
      </el-table-column>
      <el-table-column label="自动封禁" width="116" align="center">
        <template slot-scope="scope">
          <el-switch
            :value="Number(scope.row.autoEnabled) === 1"
            :disabled="scope.row.sampleScope === 'GLOBAL'"
            active-color="#13ce66"
            @change="toggleAutoEnabled(scope.row, $event)"
          />
          <div :class="['sample-code', Number(scope.row.autoEnabled) === 1 ? 'auto-on' : '']">
            {{ scope.row.sampleScope === 'GLOBAL' ? '仅作依据' : (Number(scope.row.autoEnabled) === 1 ? '已开启' : '仅复核') }}
          </div>
        </template>
      </el-table-column>
      <el-table-column label="状态" width="92" align="center">
        <template slot-scope="scope">
          <el-switch :value="scope.row.status === '0'" @change="toggleStatus(scope.row, $event)" />
        </template>
      </el-table-column>
      <el-table-column label="更新时间" prop="updateTime" width="160" align="center" />
      <el-table-column label="操作" width="170" align="center" fixed="right">
        <template slot-scope="scope">
          <el-button type="text" size="mini" icon="el-icon-edit" @click="openRule(scope.row)">编辑</el-button>
          <el-button type="text" size="mini" icon="el-icon-delete" class="danger-btn" @click="removeRule(scope.row)">删除</el-button>
        </template>
      </el-table-column>
    </el-table>

    <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    <el-dialog :title="ruleTitle" :visible.sync="ruleOpen" width="1180px" append-to-body class="sample-dialog">
      <el-form ref="ruleFormRef" :model="ruleForm" label-width="96px" class="sample-form">
        <el-row :gutter="14">
          <el-col :xs="24" :md="12">
            <el-form-item label="样本名称">
              <el-input v-model="ruleForm.ruleName" placeholder="例如：需要人工复核的平台规则" />
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="6">
            <el-form-item label="作用范围">
              <el-select v-model="ruleForm.sampleScope" style="width: 100%" @change="handleSampleScopeChange">
                <el-option label="全局基础规则" value="GLOBAL" />
                <el-option label="场景样本" value="SCENE" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="6">
            <el-form-item label="启用状态">
              <el-switch v-model="ruleForm.status" active-value="0" inactive-value="1" />
            </el-form-item>
          </el-col>

          <el-col :xs="24" :md="8">
            <el-form-item label="样本标签">
              <el-input v-model="ruleForm.sampleTags" placeholder="多个标签用逗号分隔，如：微信,外链,支付" />
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="4">
            <el-form-item label="风险等级">
              <el-select v-model="ruleForm.riskLevel" style="width: 100%" @change="applySafetyPreset">
                <el-option label="风险" value="MEDIUM" />
                <el-option label="违规" value="HIGH" />
                <el-option label="违法/命中" value="CRITICAL" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="6">
            <el-form-item label="风险分值">
              <el-input-number v-model="ruleForm.riskScore" :min="1" :max="100" disabled style="width: 100%" />
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="6">
            <el-form-item label="怀疑分数">
              <el-input-number v-model="ruleForm.suspicionScore" :min="1" :max="100" disabled style="width: 100%" />
            </el-form-item>
          </el-col>

          <el-col :xs="24" :md="8">
            <el-form-item label="命中范围">
              <el-select v-model="ruleForm.matchScope" style="width: 100%">
                <el-option v-for="item in scopeOptions" :key="item" :label="item" :value="item" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="8">
            <el-form-item label="处置动作">
              <el-select v-model="ruleForm.action" style="width: 100%" @change="handleActionChange">
                <el-option label="标记复核" value="MARK_REVIEW" />
                <el-option label="暂停解析" value="PAUSE_RECORD_AND_SITE" :disabled="ruleForm.sampleScope === 'GLOBAL'" />
                <el-option label="仅记录" value="NONE" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="4">
            <el-form-item label="自动封禁">
              <el-switch v-model="ruleForm.autoEnabled" :active-value="1" :inactive-value="0" :disabled="ruleForm.sampleScope === 'GLOBAL'" active-color="#13ce66" @change="handleAutoEnabledChange" />
            </el-form-item>
          </el-col>
          <el-col :xs="24">
            <div class="score-preset-tip">
              全局基础规则只提供判断依据；普通平台限制建议选择“标记复核”或“仅记录”；只有明确违法违规的精确场景才建议开启自动封禁。
            </div>
          </el-col>
          <el-col :xs="24" :md="8">
            <el-form-item label="样本编码">
              <el-input v-model="ruleForm.ruleCode" placeholder="留空则自动生成" />
            </el-form-item>
          </el-col>

          <el-col :xs="24">
            <el-form-item label="样本正文">
              <div class="editor-hint">这里写依据、示例、页面特征、关键词、HTML/CSS 片段、误判边界。AI 检测只允许按这里的文章内容判断。</div>
              <ai-rich-editor
                v-model="ruleForm.articleContent"
                :attachments="articleAttachments"
                :height="320"
                :min-height="260"
                :file-size="20"
                @update:attachments="handleAttachmentsUpdate"
              />
            </el-form-item>
          </el-col>

          <el-col :xs="24" :md="12">
            <el-form-item label="辅助关键词">
              <el-input v-model="ruleForm.keyword" placeholder="可选；仅当样本正文明确要求按关键词判断时再填写" />
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="辅助表达式">
              <el-input v-model="ruleForm.pattern" placeholder="可选；用于补充特殊路径或结构特征" />
            </el-form-item>
          </el-col>
          <el-col :xs="24">
            <el-form-item label="备注">
              <el-input v-model="ruleForm.remark" type="textarea" :rows="3" placeholder="补充说明、适用边界、维护说明" />
            </el-form-item>
          </el-col>
        </el-row>
      </el-form>
      <div slot="footer">
        <el-button type="primary" @click="submitRule">保存样本</el-button>
        <el-button @click="ruleOpen = false">取消</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import {
  listAiSample,
  addAiSample,
  updateAiSample,
  updateAiSampleStatus,
  deleteAiSample
} from '@/api/dnsr1/ai'
import AiRichEditor from './components/AiRichEditor'
import { dnsr1StatusText } from '@/utils/dnsr1Status'

const DEFAULT_RULE = {
  ruleType: 'PROGRAM_SAMPLE',
  ruleCode: undefined,
  ruleName: '',
  sampleScope: 'SCENE',
  sampleTags: '',
  articleContent: '',
  attachmentsJson: '[]',
  matchScope: 'ALL',
  matchMode: 'CONTAINS',
  keyword: '',
  pattern: '',
  riskLevel: 'CRITICAL',
  riskScore: 55,
  suspicionScore: 55,
  action: 'MARK_REVIEW',
  autoEnabled: 0,
  status: '0',
  tenantId: 0,
  remark: ''
}

export default {
  name: 'Dnsr1AiSamples',
  components: { AiRichEditor },
  data() {
    return {
      loading: false,
      total: 0,
      sampleList: [],
      queryParams: {
        pageNum: 1,
        pageSize: 10,
        ruleName: undefined,
        keyword: undefined,
        sampleScope: undefined,
        autoEnabled: undefined,
        status: undefined
      },
      ruleOpen: false,
      ruleTitle: '新增样本',
      ruleForm: { ...DEFAULT_RULE },
      articleAttachments: [],
      scopeOptions: ['ALL', 'URL', 'CONTENT', 'IMAGE', 'FQDN']
    }
  },
  created() {
    this.getList()
  },
  methods: {
    dnsr1StatusText,
    getList() {
      this.loading = true
      listAiSample(this.queryParams).then(response => {
        this.sampleList = response.rows || []
        this.total = response.total || 0
      }).finally(() => {
        this.loading = false
      })
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.queryParams = {
        pageNum: 1,
        pageSize: 10,
        ruleName: undefined,
        keyword: undefined,
        sampleScope: undefined,
        autoEnabled: undefined,
        status: undefined
      }
      this.getList()
    },
    articlePreview(html) {
      const text = String(html || '')
        .replace(/<style[\s\S]*?<\/style>/gi, ' ')
        .replace(/<script[\s\S]*?<\/script>/gi, ' ')
        .replace(/<[^>]+>/g, ' ')
        .replace(/&nbsp;/g, ' ')
        .replace(/&lt;/g, '<')
        .replace(/&gt;/g, '>')
        .replace(/&amp;/g, '&')
        .replace(/\s+/g, ' ')
        .trim()
      return text || '-'
    },
    parseAttachments(value) {
      if (!value) return []
      if (Array.isArray(value)) return value
      try {
        const parsed = JSON.parse(value)
        return Array.isArray(parsed) ? parsed : []
      } catch (e) {
        return []
      }
    },
    openRule(row) {
      this.ruleTitle = row && row.id ? '编辑样本文章' : '新增样本文章'
      this.ruleForm = row ? { ...DEFAULT_RULE, ...row, ruleType: 'PROGRAM_SAMPLE' } : { ...DEFAULT_RULE }
      if (this.ruleForm.suspicionScore === undefined || this.ruleForm.suspicionScore === null) {
        this.ruleForm.suspicionScore = this.ruleForm.riskScore
      }
      this.applySafetyPreset()
      this.articleAttachments = this.parseAttachments(this.ruleForm.attachmentsJson)
      this.ruleOpen = true
    },
    applySafetyPreset() {
      if (this.ruleForm.sampleScope === 'GLOBAL') {
        this.ruleForm.autoEnabled = 0
        this.ruleForm.action = 'MARK_REVIEW'
      }
      const automatic = this.ruleForm.sampleScope === 'SCENE' &&
        (Number(this.ruleForm.autoEnabled) === 1 || this.ruleForm.action === 'PAUSE_RECORD_AND_SITE')
      if (automatic) {
        this.ruleForm.riskLevel = 'CRITICAL'
        this.ruleForm.riskScore = Math.max(96, Number(this.ruleForm.riskScore) || 0)
        this.ruleForm.suspicionScore = Math.max(96, Number(this.ruleForm.suspicionScore) || 0)
        return
      }
      const scoreByLevel = { MEDIUM: 55, HIGH: 85, CRITICAL: 96 }
      const score = scoreByLevel[this.ruleForm.riskLevel] || 55
      this.ruleForm.riskScore = score
      this.ruleForm.suspicionScore = score
    },
    handleActionChange(action) {
      if (this.ruleForm.sampleScope === 'GLOBAL' && action === 'PAUSE_RECORD_AND_SITE') {
        this.ruleForm.action = 'MARK_REVIEW'
        this.ruleForm.autoEnabled = 0
        this.$modal.msgWarning('全局基础规则不能自动封禁，请改为精确场景样本')
        this.applySafetyPreset()
        return
      }
      if (action === 'PAUSE_RECORD_AND_SITE') {
        this.ruleForm.autoEnabled = 1
      }
      this.applySafetyPreset()
    },
    handleSampleScopeChange(scope) {
      if (scope === 'GLOBAL') {
        this.ruleForm.autoEnabled = 0
        this.ruleForm.action = 'MARK_REVIEW'
      }
      this.applySafetyPreset()
    },
    handleAutoEnabledChange(enabled) {
      if (this.ruleForm.sampleScope === 'GLOBAL' && Number(enabled) === 1) {
        this.ruleForm.autoEnabled = 0
        this.ruleForm.action = 'MARK_REVIEW'
        this.$modal.msgWarning('全局基础规则不能自动封禁，请改为精确场景样本')
        this.applySafetyPreset()
        return
      }
      if (Number(enabled) === 1) {
        this.ruleForm.action = 'PAUSE_RECORD_AND_SITE'
      }
      this.applySafetyPreset()
    },
    handleAttachmentsUpdate(list) {
      this.articleAttachments = Array.isArray(list) ? list : []
    },
    submitRule() {
      if (!this.ruleForm.ruleName) {
        this.$modal.msgWarning('请填写样本名称')
        return
      }
      if (!this.ruleForm.articleContent) {
        this.$modal.msgWarning('请填写样本正文')
        return
      }
      this.applySafetyPreset()
      const payload = {
        ...this.ruleForm,
        ruleType: 'PROGRAM_SAMPLE',
        suspicionScore: this.ruleForm.suspicionScore === undefined || this.ruleForm.suspicionScore === null
          ? this.ruleForm.riskScore
          : this.ruleForm.suspicionScore,
        attachmentsJson: JSON.stringify(this.articleAttachments || [])
      }
      const api = payload.id ? updateAiSample : addAiSample
      api(payload).then(() => {
        this.$modal.msgSuccess('样本已保存')
        this.ruleOpen = false
        this.getList()
      })
    },
    toggleStatus(row, enabled) {
      const nextStatus = enabled ? '0' : '1'
      const previous = row.status
      this.$set(row, 'status', nextStatus)
      updateAiSampleStatus(row.id, { status: nextStatus }).then(() => {
        this.$modal.msgSuccess(nextStatus === '0' ? '样本已启用' : '样本已停用')
      }).catch(() => {
        this.$set(row, 'status', previous)
      })
    },
    toggleAutoEnabled(row, enabled) {
      if (row.sampleScope === 'GLOBAL') {
        this.$set(row, 'autoEnabled', 0)
        this.$modal.msgWarning('全局基础规则只作为判断依据，不能开启自动封禁')
        return
      }
      const nextValue = enabled ? 1 : 0
      const previous = row.autoEnabled
      this.$set(row, 'autoEnabled', nextValue)
      if (nextValue === 1) {
        this.$set(row, 'action', 'PAUSE_RECORD_AND_SITE')
        this.$set(row, 'riskLevel', 'CRITICAL')
        this.$set(row, 'riskScore', Math.max(96, Number(row.riskScore) || 0))
        this.$set(row, 'suspicionScore', Math.max(96, Number(row.suspicionScore) || 0))
      }
      updateAiSampleStatus(row.id, { autoEnabled: nextValue }).then(() => {
        this.$modal.msgSuccess(nextValue === 1 ? '自动封禁已开启，系统已套用 96 分安全预设' : '样本已改为仅人工复核')
        this.getList()
      }).catch(() => {
        this.$set(row, 'autoEnabled', previous)
        this.getList()
      })
    },
    sampleSuspicionScore(row) {
      return row && row.suspicionScore !== undefined && row.suspicionScore !== null
        ? row.suspicionScore
        : (row && row.riskScore) || 0
    },
    testSitePolicy(row) {
      const trafficRules = [
        'SCENE_H5_ORDER_FORMAL_TRAFFIC_BLOCK',
        'SCENE_RAINBOW_EPAY_FORMAL_TRAFFIC_BLOCK',
        'SCENE_CARD_STORE_FORMAL_TRAFFIC_BLOCK',
        'SCENE_RESOURCE_SITE_FORMAL_TRAFFIC_BLOCK'
      ]
      if (trafficRules.indexOf(row && row.ruleCode) > -1) {
        return { label: '测试站暂许', hint: '小时 < 30 · 日 < 200', type: 'success' }
      }
      if (row && row.sampleScope === 'GLOBAL') {
        return { label: '人工判断', hint: '仅作判断依据', type: 'info' }
      }
      if (row && Number(row.autoEnabled) === 1) {
        return { label: '不适用', hint: '按样本规则处置', type: 'danger' }
      }
      return { label: '人工判断', hint: '由站长复核', type: 'warning' }
    },
    removeRule(row) {
      this.$modal.confirm(`确认删除样本「${row.ruleName}」吗？删除后 AI 将不再使用这条依据。`).then(() => {
        return deleteAiSample(row.id)
      }).then(() => {
        this.$modal.msgSuccess('样本已删除')
        this.getList()
      }).catch(() => {})
    }
  }
}
</script>

<style scoped>
.sample-tip {
  margin-bottom: 14px;
}
.sample-query {
  margin-bottom: 14px;
}
.sample-name {
  font-weight: 600;
  color: #172033;
}
.sample-code {
  margin-top: 2px;
  font-size: 12px;
  color: #8a94a6;
}
.sample-code.auto-on {
  color: #13a87b;
  font-weight: 600;
}
.score-preset-tip {
  margin: -4px 0 14px 96px;
  padding: 9px 12px;
  color: #667085;
  font-size: 12px;
  line-height: 1.6;
  background: #f6f8fb;
  border-radius: var(--r-md);
}
.editor-hint {
  margin-bottom: 8px;
  color: #667085;
  font-size: 12px;
  line-height: 1.6;
}
.danger-btn {
  color: #f56c6c;
}
.sample-dialog /deep/ .el-dialog__body {
  padding-top: 18px;
}
</style>
