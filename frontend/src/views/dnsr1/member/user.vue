<template>
  <dnsr1-crud-page
    page-name="用户会员"
    row-key="id"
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
import { normalStatusOptions } from '../components/options'
import { listUserMember, assignUserMember } from '@/api/dnsr1/userTenant'

export default {
  name: 'Dnsr1UserMember',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listUserMember, add: assignUserMember },
      permissions: { add: 'dnsr1:member:user:assign' },
      defaults: { userId: undefined, groupId: undefined },
      queryFields: [
        { prop: 'userName', label: '用户', placeholder: '请输入用户ID或用户名' },
        { prop: 'groupId', label: '会员组ID' },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'userId', label: '用户ID', type: 'id', width: 90 },
        { prop: 'userName', label: '账号', width: 130 },
        { prop: 'groupName', label: '会员组', width: 150 },
        { prop: 'startTime', label: '开始时间', type: 'time', width: 170 },
        { prop: 'expireTime', label: '到期时间', type: 'time', width: 170 },
        { prop: 'status', label: '状态', type: 'tag', options: normalStatusOptions, width: 90 }
      ],
      formFields: [
        { prop: 'userId', label: '用户ID', type: 'number', required: true },
        { prop: 'groupId', label: '会员组ID', type: 'number', required: true },
        { prop: 'expireTime', label: '到期时间', type: 'datetime' },
        { prop: 'remark', label: '备注', type: 'textarea', span: 24 }
      ]
    }
  }
}
</script>
