<template>
  <dnsr1-crud-page
    page-name="站内消息"
    :api="api"
    :query-fields="queryFields"
    :columns="columns"
    :form-fields="formFields"
    :defaults="defaults"
    :permissions="permissions"
  />
</template>

<script>
import Dnsr1CrudPage from '../components/Dnsr1CrudPage'
import { listSiteMessage, sendSiteMessage } from '@/api/dnsr1/userTenant'

export default {
  name: 'Dnsr1Message',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listSiteMessage, add: sendSiteMessage },
      permissions: { add: 'dnsr1:message:send' },
      defaults: { msgType: 'SYSTEM' },
      queryFields: [
        { prop: 'userName', label: '用户', placeholder: '请输入用户ID或用户名' },
        { prop: 'msgType', label: '类型', type: 'select', options: [
          { label: '系统', value: 'SYSTEM' },
          { label: '订单', value: 'ORDER' },
          { label: '解析', value: 'DNS' },
          { label: '风控', value: 'RISK' },
          { label: '旧系统订单', value: 'LEGACY_ORDER' },
          { label: '旧系统暂停', value: 'LEGACY_PAUSE' },
          { label: '旧系统充值', value: 'LEGACY_RECHARGE' },
          { label: '旧系统扣费', value: 'LEGACY_DEBIT' }
        ] },
        { prop: 'readStatus', label: '读取状态', type: 'select', options: [
          { label: '未读', value: 0 },
          { label: '已读', value: 1 }
        ] }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'userName', label: '接收用户', width: 130 },
        { prop: 'msgTitle', label: '标题', minWidth: 180 },
        { prop: 'msgType', label: '类型', type: 'tag', width: 110, options: [
          { label: '系统', value: 'SYSTEM', type: 'info' },
          { label: '订单', value: 'ORDER', type: 'success' },
          { label: '解析', value: 'DNS', type: 'success' },
          { label: '风控', value: 'RISK', type: 'warning' },
          { label: '旧订单', value: 'LEGACY_ORDER', type: 'info' },
          { label: '旧暂停', value: 'LEGACY_PAUSE', type: 'warning' },
          { label: '旧充值', value: 'LEGACY_RECHARGE', type: 'success' },
          { label: '旧扣费', value: 'LEGACY_DEBIT', type: 'danger' }
        ] },
        { prop: 'readStatus', label: '状态', type: 'tag', width: 90, options: [
          { label: '未读', value: 0, type: 'warning' },
          { label: '已读', value: 1, type: 'success' }
        ] },
        { prop: 'createTime', label: '发送时间', type: 'time', width: 170 }
      ],
      formFields: [
        { prop: 'userId', label: '用户ID', type: 'number', required: true },
        { prop: 'msgTitle', label: '消息标题', required: true, span: 24 },
        { prop: 'msgType', label: '消息类型', type: 'select', options: [
          { label: '系统', value: 'SYSTEM' },
          { label: '订单', value: 'ORDER' },
          { label: '解析', value: 'DNS' },
          { label: '风控', value: 'RISK' }
        ] },
        { prop: 'msgContent', label: '消息内容', type: 'textarea', required: true, span: 24, rows: 5 }
      ]
    }
  }
}
</script>
