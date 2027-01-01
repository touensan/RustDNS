<template>
  <dnsr1-crud-page
    page-name="积分配置"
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
import { normalStatusOptions, pointPackageTypeOptions, yesNoOptions } from '../components/options'
import { listPointPackage, addPointPackage, updatePointPackage, delPointPackage } from '@/api/dnsr1/payment'

function compactNumber(value) {
  const number = Number(value || 0)
  if (!Number.isFinite(number)) return '0'
  return Number.isInteger(number) ? String(number) : number.toFixed(2).replace(/0+$/, '').replace(/\.$/, '')
}

function bonusPoints(row) {
  if (!row || row.packageType === 'PAYMENT_TEST') return 0
  const difference = Number(row.points || 0) - Number(row.amount || 0)
  return Number.isFinite(difference) ? Math.round(difference * 100) / 100 : 0
}

function bonusPreview(row) {
  if (row && row.packageType === 'PAYMENT_TEST') return '不适用'
  const bonus = bonusPoints(row)
  if (bonus > 0) return '+' + compactNumber(bonus) + ' 积分'
  if (bonus === 0) return '无赠送（1:1）'
  return '低于基础比例 ' + compactNumber(Math.abs(bonus))
}

function packageTierPreview(row) {
  if (row && row.packageType === 'PAYMENT_TEST') return row.packageName || '支付测试'
  return compactNumber(row && row.amount) + ' 元档'
}

function pointsFieldTip(form) {
  if (form && form.packageType === 'PAYMENT_TEST') return '支付测试可配置正数、0 或负数，用于验证入账与扣减链路。'
  const amount = Number(form && form.amount || 0)
  const points = Number(form && form.points || 0)
  if (amount <= 0 || !Number.isFinite(points)) return '最终到账积分包含基础积分和额外赠送。'
  const bonus = Math.round((points - amount) * 100) / 100
  if (bonus > 0) return '当前方案：基础 ' + compactNumber(amount) + ' + 赠送 ' + compactNumber(bonus) + ' = 到账 ' + compactNumber(points) + ' 积分。'
  if (bonus === 0) return '当前方案按 1 元 = 1 积分等额到账，没有额外赠送。'
  return '当前到账积分低于 1 元 = 1 积分，请确认是否填写错误。'
}

export default {
  name: 'Dnsr1PointPackage',
  components: { Dnsr1CrudPage },
  data() {
    return {
      api: { list: listPointPackage, add: addPointPackage, update: updatePointPackage, remove: delPointPackage },
      permissions: { add: 'dnsr1:payment:package:add', edit: 'dnsr1:payment:package:edit', remove: 'dnsr1:payment:package:remove' },
      defaults: { points: 0, amount: 0, packageType: 'NORMAL', visibleToUser: 1, status: '0', sortOrder: 0, tenantId: 0 },
      queryFields: [
        { prop: 'packageName', label: '内部名称' },
        { prop: 'packageType', label: '类型', type: 'select', options: pointPackageTypeOptions },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'packageName', label: '套餐档位', formatter: packageTierPreview, minWidth: 120 },
        { prop: 'packageType', label: '类型', type: 'tag', options: pointPackageTypeOptions, width: 110 },
        { prop: 'amount', label: '用户实付', type: 'amount', width: 110 },
        { prop: 'points', label: '最终到账', type: 'points', width: 110 },
        { prop: 'bonusPoints', label: '额外赠送', formatter: bonusPreview, width: 140 },
        { prop: 'visibleToUser', label: '用户可购买', type: 'tag', options: yesNoOptions, width: 110 },
        { prop: 'status', label: '状态', type: 'tag', options: normalStatusOptions, width: 90 },
        { prop: 'sortOrder', label: '排序', width: 80 },
        { prop: 'createTime', label: '创建时间', type: 'time', width: 170 }
      ],
      formFields: [
        { prop: 'packageName', label: '内部套餐名称', required: true, tip: '仅用于后台识别；用户商城会自动按“实付 / 到账 / 额外赠送”展示。' },
        { prop: 'packageType', label: '套餐类型', type: 'select', required: true, options: pointPackageTypeOptions },
        { prop: 'amount', label: '用户实付金额', type: 'number', precision: 2, required: true, tip: '用户实际支付的人民币金额，例如 70 元。' },
        { prop: 'points', label: '最终到账积分', type: 'number', precision: 0, min: -999999, required: true, tip: pointsFieldTip },
        { prop: 'visibleToUser', label: '用户可购买', type: 'select', options: yesNoOptions },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions },
        { prop: 'sortOrder', label: '排序', type: 'number', min: 0 },
        { prop: 'remark', label: '备注', type: 'textarea', span: 24 }
      ]
    }
  }
}
</script>
