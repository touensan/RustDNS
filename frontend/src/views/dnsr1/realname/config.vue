<template>
  <div :class="['realname-config-page', { 'is-embedded': embedded }]">
    <saas-takeover-notice
      v-if="saasManaged"
      title="实名认证接口已由白云 SaaS 接管"
      description="实名认证请求会转发到白云主站，本页自有服务商和接口密钥已锁定。请到“系统配置 → 站点配置 → 白云 SaaS”关闭实名认证接管后再修改。"
    />
    <el-alert
      v-else-if="embedded"
      title="姓名和身份证核对便宜，人脸核身更可靠。可以只开一种，也可以开启多种让用户选择。"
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
      :toolbar-actions="toolbarActions"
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
import { REALNAME_PROVIDERS, realnameProvider } from '@/utils/realname'

const CREDENTIALS = {
  secretId: ['SecretId', '腾讯云 API 密钥的 SecretId'],
  secretKey: ['SecretKey', '腾讯云 API 密钥的 SecretKey'],
  ruleId: ['RuleId', '人脸核身业务流程的 RuleId'],
  accessKeyId: ['Key ID', '阿里云 AccessKey ID'],
  accessKeySecret: ['Key Secret', '阿里云 AccessKey Secret'],
  sceneId: ['场景 ID', '金融级实人认证的场景 ID']
}

export default {
  name: 'Dnsr1RealnameConfig',
  components: { Dnsr1CrudPage, SaasTakeoverNotice },
  props: {
    embedded: { type: Boolean, default: false }
  },
  data() {
    return {
      saasManaged: false,
      api: { list: listRealnameConfig, add: this.save, update: this.save },
      permissions: { add: 'dnsr1:realname:config:edit', edit: 'dnsr1:realname:config:edit' },
      defaults: { tenantId: 0, providerCode: 'MANUAL', enabled: 0, requireForDns: 0, status: '0' },
      toolbarActions: [
        { label: '接入教程', icon: 'el-icon-reading', permission: 'dnsr1:realname:config:list', handler: () => this.$router.push('/help/realname') }
      ],
      providerOptions: Object.keys(REALNAME_PROVIDERS).map(value => ({ value, label: REALNAME_PROVIDERS[value].label })),
      queryFields: [
        { prop: 'providerCode', label: '服务商', type: 'select', options: [] },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
      ],
      columns: [
        { prop: 'id', label: 'ID', type: 'id', width: 80 },
        { prop: 'providerCode', label: '认证方式', minWidth: 220, formatter: row => this.providerLabel(row.providerCode) },
        { prop: 'enabled', label: '启用', type: 'switch', width: 100, onChange: (row, value, context) => this.changeEnabled(row, value, context) },
        { prop: 'requireForDns', label: '解析实名', type: 'tag', options: yesNoOptions, width: 100 },
        { prop: 'configRef', label: '接口密钥', type: 'secret', minWidth: 120 },
        { prop: 'status', label: '状态', type: 'tag', options: normalStatusOptions, width: 90 }
      ],
      formFields: [
        { prop: 'providerCode', label: '认证方式', type: 'select', options: [], required: true, disabledWhen: form => Boolean(form.id) },
        { prop: 'enabled', label: '开启实名', type: 'switch' },
        { prop: 'requireForDns', label: '解析前须实名', type: 'switch' },
        ...Object.keys(CREDENTIALS).map(prop => ({
          prop,
          label: CREDENTIALS[prop][0],
          type: /secret$|key$/i.test(prop) ? 'password' : 'text',
          placeholder: CREDENTIALS[prop][1],
          tip: form => form.id ? '不修改密钥时留空。修改时，这一组要全部重新填写。' : '',
          visibleWhen: form => (realnameProvider(form.providerCode).fields || []).includes(prop)
        })),
        {
          prop: 'configRef', label: '接口授权', type: 'password', span: 24, placeholder: '填写服务商提供的密钥', tip: form => this.configTip(form),
          visibleWhen: form => ['HUANYING', 'WHITEYUN_ALIPAY'].includes(form.providerCode)
        },
        { prop: 'status', label: '状态', type: 'select', options: normalStatusOptions }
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
    save(form) {
      const payload = Object.assign({}, form)
      const filled = {}
      Object.keys(CREDENTIALS).forEach(prop => {
        const value = String(payload[prop] || '').trim()
        delete payload[prop]
        if (value && (realnameProvider(form.providerCode).fields || []).includes(prop)) filled[prop] = value
      })
      if (Object.keys(filled).length) payload.configRef = JSON.stringify(filled)
      return saveRealnameConfig(payload)
    },
    configTip(form) {
      const provider = form && form.providerCode
      if (provider === 'HUANYING') {
        return '填写幻影 API apikey，或 env:HY_REALNAME_APIKEY'
      }
      if (provider === 'WHITEYUN_ALIPAY') {
        return '填写 APIAuth 授权密钥；推荐使用 env:DNSR1_WHITEYUN_REALNAME_API_KEY'
      }
      return ''
    },
    providerLabel(value) {
      return realnameProvider(value).label || value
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
