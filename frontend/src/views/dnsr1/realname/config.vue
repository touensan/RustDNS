<template>
  <div :class="['realname-config-page', { 'is-embedded': embedded }]">
    <saas-takeover-notice
      v-if="saasManaged"
      title="实名认证接口已由白云 SaaS 接管"
      description="实名认证请求会转发到白云主站，本页自有服务商和接口密钥已锁定。请到“系统配置 → 站点配置 → 白云 SaaS”关闭实名认证接管后再修改。"
    />
    <el-alert
      v-else-if="embedded"
      title="实名认证方式可以同时开启多种；用户认证时会从已开启的方式中自行选择。"
      type="info"
      :closable="false"
      show-icon
      class="realname-guide"
    />
    <dnsr1-crud-page
      v-if="!saasManaged"
      page-name="实名配置"
      :api="api"
      :query-fields="queryFields"
      :columns="columns"
      :form-fields="formFields"
      :defaults="defaults"
      :permissions="permissions"
      mobile-cards
    />
  </div>
</template>

<script>
import Dnsr1CrudPage from '../components/Dnsr1CrudPage'
import { normalStatusOptions, yesNoOptions } from '../components/options'
import { listRealnameConfig, saveRealnameConfig } from '@/api/dnsr1/userTenant'
import { getSystemConfig } from '@/api/dnsr1/systemConfig'
import SaasTakeoverNotice from '@/views/dnsr1/components/SaasTakeoverNotice'

export default {
  name: 'Dnsr1RealnameConfig',
  components: { Dnsr1CrudPage, SaasTakeoverNotice },
  props: {
    embedded: { type: Boolean, default: false }
  },
  data() {
    return {
      saasManaged: false,
      api: { list: listRealnameConfig, add: saveRealnameConfig, update: saveRealnameConfig },
      permissions: { add: 'dnsr1:realname:config:edit', edit: 'dnsr1:realname:config:edit' },
      defaults: { tenantId: 0, providerCode: 'MANUAL', enabled: 0, requireForDns: 0, status: '0' },
      providerOptions: [
        { label: '手动审核', value: 'MANUAL' },
        { label: '幻影实名认证', value: 'HUANYING' },
        { label: '腾讯云实名认证', value: 'TENCENT_FACEID' },
        { label: '白云支付宝实名认证', value: 'WHITEYUN_ALIPAY' }
      ],
      queryFields: [
        { prop: 'providerCode', label: '服务商', type: 'select', options: [] },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'providerCode', label: '认证方式', minWidth: 170, formatter: row => this.providerLabel(row.providerCode) },
        { prop: 'enabled', label: '启用', type: 'switch', width: 100, onChange: (row, value, context) => this.changeEnabled(row, value, context) },
        { prop: 'requireForDns', label: '解析实名', type: 'tag', options: yesNoOptions, width: 100 },
        { prop: 'configRef', label: '接口密钥', type: 'secret', minWidth: 120 },
        { prop: 'status', label: '状态', type: 'tag', options: normalStatusOptions, width: 90 }
      ],
      formFields: [
        { prop: 'providerCode', label: '认证方式', type: 'select', options: [], required: true, disabledWhen: form => Boolean(form.id) },
        { prop: 'enabled', label: '开启实名', type: 'switch' },
        { prop: 'requireForDns', label: '创建解析要求实名', type: 'switch' },
        { prop: 'configRef', label: '接口授权', type: 'password', span: 24, placeholder: '填写接口密钥或安全环境变量引用', tip: form => this.configTip(form) },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions },
        { prop: 'remark', label: '用户端实名说明', type: 'textarea', span: 24, placeholder: '例如：全站部分域名暂未强制要求实名认证；仅当域名、会员组或平台策略要求实名时需要先完成认证。' }
      ]
    }
  },
  created() {
    this.queryFields[0].options = this.providerOptions
    this.formFields[0].options = this.providerOptions
    getSystemConfig().then(response => {
      const data = response.data || {}
      this.saasManaged = data['saas.enabled'] === '1' && data['saas.realnameEnabled'] === '1'
    })
  },
  methods: {
    configTip(form) {
      const provider = form && form.providerCode
      if (provider === 'TENCENT_FACEID') {
        return '示例：{"secretId":"env:TENCENT_SECRET_ID","secretKey":"env:TENCENT_SECRET_KEY","region":"ap-guangzhou","ruleId":"可选"}'
      }
      if (provider === 'HUANYING') {
        return '填写幻影 API apikey，或 env:HY_REALNAME_APIKEY'
      }
      if (provider === 'WHITEYUN_ALIPAY') {
        return '填写 APIAuth 授权密钥；推荐使用 env:DNSR1_WHITEYUN_REALNAME_API_KEY'
      }
      return '手动审核可留空'
    },
    providerLabel(value) {
      const item = this.providerOptions.find(option => option.value === value)
      return item ? item.label : value
    },
    changeEnabled(row, value, context) {
      const payload = Object.assign({}, row, { enabled: value })
      delete payload.__switchSaving
      return saveRealnameConfig(payload).then(() => {
        this.$modal.msgSuccess(value === 1 ? `已开启${this.providerLabel(row.providerCode)}` : `已关闭${this.providerLabel(row.providerCode)}`)
        if (context && context.refresh) context.refresh()
      })
    }
  }
}
</script>

<style scoped>
.realname-guide {
  margin: 2px 0 14px;
}
.is-embedded /deep/ .dnsr1-crud {
  padding: 0;
}
</style>
