<template>
  <dnsr1-crud-page
    page-name="域名有效期"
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
import { listDomainPlan, addDomainPlan, updateDomainPlan, delDomainPlan } from '@/api/dnsr1/domain'

export default {
  name: 'Dnsr1DomainPlan',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listDomainPlan, add: addDomainPlan, update: updateDomainPlan, remove: delDomainPlan },
      permissions: { add: 'dnsr1:domain:plan:add', edit: 'dnsr1:domain:plan:edit', remove: 'dnsr1:domain:plan:remove' },
      defaults: { parentId: 0, sameSystemPlanId: 0, days: 30, lowestPoints: 0, soldPoints: 0, renewalPoints: 0, merchantPoints: 0, reviewStatus: 0, status: '0', sortOrder: 0, tenantId: 0 },
      queryFields: [
        { prop: 'domainId', label: '域名ID' },
        { prop: 'planName', label: '有效期名称' },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'domainName', label: '域名', minWidth: 160 },
        { prop: 'planName', label: '有效期名称', minWidth: 150 },
        { prop: 'days', label: '天数', width: 90 },
        { prop: 'soldPoints', label: '售价积分', type: 'points', width: 110 },
        { prop: 'renewalPoints', label: '续费积分', type: 'points', width: 110 },
        { prop: 'lowestPoints', label: '门槛积分', type: 'points', width: 110 },
        { prop: 'reviewStatus', label: '审核', width: 90 },
        { prop: 'status', label: '状态', type: 'tag', options: normalStatusOptions, width: 90 },
        { prop: 'sortOrder', label: '排序', width: 80 }
      ],
      formFields: [
        { prop: 'domainId', label: '域名ID', type: 'number', required: true, min: 1 },
        { prop: 'planName', label: '有效期名称', required: true },
        { prop: 'parentId', label: '父级ID', type: 'number', min: 0 },
        { prop: 'sameSystemPlanId', label: '同系有效期ID', type: 'number', min: 0 },
        { prop: 'days', label: '有效天数', type: 'number', min: 1 },
        { prop: 'lowestPoints', label: '门槛积分', type: 'number', precision: 0 },
        { prop: 'soldPoints', label: '售价积分', type: 'number', precision: 0 },
        { prop: 'renewalPoints', label: '续费积分', type: 'number', precision: 0 },
        { prop: 'merchantPoints', label: '商家积分', type: 'number', precision: 0 },
        { prop: 'reviewStatus', label: '审核状态', type: 'number', min: 0 },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions },
        { prop: 'sortOrder', label: '排序', type: 'number', min: 0 },
        { prop: 'remark', label: '备注', type: 'textarea', span: 24 }
      ]
    }
  }
}
</script>
