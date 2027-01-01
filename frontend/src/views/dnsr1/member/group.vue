<template>
  <dnsr1-crud-page
    page-name="会员组"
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
import { normalStatusOptions, yesNoOptions } from '../components/options'
import { listMemberGroup, addMemberGroup, updateMemberGroup, delMemberGroup } from '@/api/dnsr1/userTenant'

export default {
  name: 'Dnsr1MemberGroup',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listMemberGroup, add: addMemberGroup, update: updateMemberGroup, remove: delMemberGroup },
      permissions: { add: 'dnsr1:member:group:add', edit: 'dnsr1:member:group:edit', remove: 'dnsr1:member:group:remove' },
      defaults: { tenantId: 0, parentId: 0, lowestPoints: 0, soldPoints: 0, discountRate: 1, maxRecords: 0, requireRealName: 0, allowHiddenDomain: 0, defaultFlag: 0, status: '0', sortOrder: 0 },
      queryFields: [
        { prop: 'groupName', label: '组名称' },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'groupName', label: '组名称', minWidth: 140 },
        { prop: 'lowestPoints', label: '积分门槛', type: 'points', width: 110 },
        { prop: 'soldPoints', label: '售卖积分', type: 'points', width: 110 },
        { prop: 'discountRate', label: '折扣', width: 90 },
        { prop: 'maxRecords', label: '解析上限', width: 100 },
        { prop: 'requireRealName', label: '需实名', type: 'tag', options: yesNoOptions, width: 90 },
        { prop: 'defaultFlag', label: '默认组', type: 'tag', options: yesNoOptions, width: 90 },
        { prop: 'status', label: '状态', type: 'tag', options: normalStatusOptions, width: 90 }
      ],
      formFields: [
        { prop: 'groupName', label: '组名称', required: true },
        { prop: 'lowestPoints', label: '积分门槛', type: 'number', precision: 0 },
        { prop: 'soldPoints', label: '售卖积分', type: 'number', precision: 0 },
        { prop: 'discountRate', label: '权益折扣', type: 'number', precision: 4, step: 0.01 },
        { prop: 'maxRecords', label: '解析上限', type: 'number', min: 0 },
        { prop: 'requireRealName', label: '要求实名', type: 'switch' },
        { prop: 'defaultFlag', label: '默认组', type: 'switch' },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions },
        { prop: 'sortOrder', label: '排序', type: 'number', min: 0 },
        { prop: 'remark', label: '备注', type: 'textarea', span: 24 }
      ]
    }
  }
}
</script>
