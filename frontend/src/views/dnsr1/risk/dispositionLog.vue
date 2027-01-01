<template>
  <dnsr1-crud-page
    page-name="处置日志"
    :api="api"
    :query-fields="queryFields"
    :columns="columns"
    :form-fields="[]"
    :selection="false"
  />
</template>

<script>
import Dnsr1CrudPage from '../components/Dnsr1CrudPage'
import { listRiskDispositionLog } from '@/api/dnsr1/risk'

export default {
  name: 'Dnsr1RiskDispositionLog',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listRiskDispositionLog },
      queryFields: [
        { prop: 'taskId', label: '任务ID' },
        { prop: 'recordId', label: '解析ID' },
        { prop: 'action', label: '动作' }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'taskNo', label: '任务单号', minWidth: 170 },
        { prop: 'fqdn', label: '域名', minWidth: 180 },
        { prop: 'action', label: '动作', type: 'status', statusKind: 'action', width: 170 },
        { prop: 'actionStatus', label: '状态', type: 'status', statusKind: 'actionStatus', width: 120 },
        { prop: 'actionResult', label: '结果', minWidth: 220 },
        { prop: 'beforeProxyStatus', label: '前站点', type: 'status', statusKind: 'proxy', width: 100 },
        { prop: 'afterProxyStatus', label: '后站点', type: 'status', statusKind: 'proxy', width: 100 },
        { prop: 'createBy', label: '操作者', width: 120 },
        { prop: 'createTime', label: '时间', type: 'time', width: 170 }
      ]
    }
  }
}
</script>
