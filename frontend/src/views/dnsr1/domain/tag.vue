<template>
  <dnsr1-crud-page
    page-name="备案类型"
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
import { listDomainTag, addDomainTag, updateDomainTag, delDomainTag } from '@/api/dnsr1/domain'

const tagTypeOptions = [{ label: '备案类型', value: 'FILING_TYPE' }]

export default {
  name: 'Dnsr1DomainFilingType',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listDomainTag, add: addDomainTag, update: updateDomainTag, remove: delDomainTag },
      permissions: { add: 'dnsr1:domain:tag:add', edit: 'dnsr1:domain:tag:edit', remove: 'dnsr1:domain:tag:remove' },
      defaults: { tagType: 'FILING_TYPE', status: '0', sortOrder: 0 },
      queryFields: [
        { prop: 'tagName', label: '备案类型' },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'tagName', label: '备案类型', minWidth: 160 },
        { prop: 'tagCode', label: '类型值', width: 100 },
        { prop: 'status', label: '状态', type: 'tag', options: normalStatusOptions, width: 90 },
        { prop: 'sortOrder', label: '排序', width: 80 },
        { prop: 'remark', label: '备注', type: 'remark', minWidth: 180 }
      ],
      formFields: [
        { prop: 'tagName', label: '备案类型', required: true },
        { prop: 'tagCode', label: '类型值', required: true, placeholder: '例如 0、1、2、3' },
        { prop: 'tagType', label: '类型', type: 'select', options: tagTypeOptions, hidden: true },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions },
        { prop: 'sortOrder', label: '排序', type: 'number', min: 0 },
        { prop: 'remark', label: '备注', type: 'textarea', span: 24 }
      ]
    }
  }
}
</script>
