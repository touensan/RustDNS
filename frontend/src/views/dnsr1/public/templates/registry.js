import DefaultPortalTemplate from './default/index.vue'
import CleanPortalTemplate from './clean/index.vue'
import DarkPortalTemplate from './dark/index.vue'
import CustomPortalTemplate from './custom/index.vue'

export const portalTemplates = [
  {
    code: 'default',
    name: '默认模板',
    version: '1.0.0',
    description: '适合二级域名分发平台的默认官网模板',
    component: DefaultPortalTemplate
  },
  {
    code: 'clean',
    name: '简洁商务',
    version: '1.0.0',
    description: '明亮留白风格，适合个人站长和服务型站点',
    component: CleanPortalTemplate
  },
  {
    code: 'dark',
    name: '深色科技',
    version: '1.0.0',
    description: '深色数据感风格，适合技术与运营型站点',
    component: DarkPortalTemplate
  },
  {
    code: 'custom',
    name: '自定义 HTML',
    version: '1.0.0',
    description: '上传或粘贴完整 HTML，作为独立首页展示',
    custom: true,
    component: CustomPortalTemplate
  }
]

export function resolvePortalTemplate(code) {
  const template = portalTemplates.find(item => item.code === code)
  return template || portalTemplates.find(item => item.code === 'clean') || portalTemplates[0]
}
