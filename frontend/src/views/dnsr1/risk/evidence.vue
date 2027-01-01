<template>
  <dnsr1-crud-page
    page-name="证据链"
    :api="api"
    :query-fields="queryFields"
    :columns="columns"
    :form-fields="[]"
    :selection="false"
  />
</template>

<script>
import Dnsr1CrudPage from '../components/Dnsr1CrudPage'
import { riskLevelOptions } from '../components/options'
import { listRiskEvidence } from '@/api/dnsr1/risk'

export default {
  name: 'Dnsr1RiskEvidence',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listRiskEvidence },
      queryFields: [
        { prop: 'taskId', label: '任务ID' },
        { prop: 'recordId', label: '解析ID' },
        { prop: 'riskLevel', label: '风险等级', type: 'select', options: riskLevelOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'evidenceNo', label: '证据单号', minWidth: 170 },
        { prop: 'taskNo', label: '任务单号', minWidth: 170 },
        { prop: 'fqdn', label: '域名', minWidth: 180 },
        { prop: 'evidenceType', label: '类型', type: 'status', statusKind: 'evidence', width: 100 },
        { prop: 'riskLevel', label: '等级', type: 'tag', options: riskLevelOptions, width: 90 },
        { prop: 'riskScore', label: '分值', width: 80 },
        { prop: 'title', label: '标题', minWidth: 160 },
        { prop: 'ruleCode', label: '样本编码', width: 150 },
        { prop: 'matchText', label: '命中', minWidth: 150 },
        { prop: 'actionTaken', label: '动作', type: 'status', statusKind: 'action', width: 150 },
        { prop: 'createTime', label: '时间', type: 'time', width: 170 }
      ]
    }
  }
}
</script>
