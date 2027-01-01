<template>
  <dnsr1-crud-page
    page-name="积分流水"
    :api="api"
    :query-fields="queryFields"
    :columns="columns"
    :form-fields="[]"
    :selection="false"
    mobile-cards
  />
</template>

<script>
import Dnsr1CrudPage from '../components/Dnsr1CrudPage'
import { ledgerBizTypeOptions, ledgerDirectionOptions } from '../components/options'
import { listPointLedger } from '@/api/dnsr1/points'

export default {
  name: 'Dnsr1PointLedger',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listPointLedger },
      queryFields: [
        { prop: 'userName', label: '用户', placeholder: '请输入用户ID或用户名' },
        { prop: 'bizType', label: '业务类型', type: 'select', options: ledgerBizTypeOptions },
        { prop: 'relatedOrderNo', label: '关联单号' }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'ledgerNo', label: '流水号', minWidth: 170 },
        { prop: 'userName', label: '用户', width: 120 },
        { prop: 'bizType', label: '业务类型', type: 'bizType', width: 130 },
        { prop: 'direction', label: '方向', type: 'tag', options: ledgerDirectionOptions, width: 90 },
        { prop: 'changePoints', label: '变动积分', type: 'points', width: 120 },
        { prop: 'balanceBefore', label: '变动前', type: 'points', width: 120 },
        { prop: 'balanceAfter', label: '变动后', type: 'points', width: 120 },
        { prop: 'relatedOrderNo', label: '关联单号', minWidth: 170 },
        { prop: 'description', label: '说明', minWidth: 180 },
        { prop: 'createTime', label: '时间', type: 'time', width: 170 }
      ]
    }
  }
}
</script>
