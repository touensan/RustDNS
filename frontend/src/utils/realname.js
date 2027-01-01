// Every check a site can offer. Cheap checks compare text, costly ones check the person.
export const REALNAME_PROVIDERS = {
  TENCENT_ID2: {
    label: '腾讯云 · 姓名和身份证核对',
    fields: ['secretId', 'secretKey'],
    hint: '核对姓名和身份证号是否一致，提交后马上出结果。'
  },
  TENCENT_FACEID: {
    label: '腾讯云 · 人脸核身',
    fields: ['secretId', 'secretKey', 'ruleId'],
    open: 'scan',
    hint: '提交后用微信扫码，按提示完成人脸核验。'
  },
  ALIYUN_ID2: {
    label: '阿里云 · 姓名和身份证核对',
    fields: ['accessKeyId', 'accessKeySecret'],
    hint: '核对姓名和身份证号是否一致，提交后马上出结果。'
  },
  ALIYUN_FACE: {
    label: '阿里云 · 人脸核身',
    fields: ['accessKeyId', 'accessKeySecret', 'sceneId'],
    open: 'here',
    hint: '需要使用当前设备的摄像头，建议用手机浏览器操作。'
  },
  HUANYING: { label: '幻影实名认证', open: 'alipay', hint: '提交后在支付宝内完成核验。' },
  WHITEYUN_ALIPAY: { label: '白云支付宝实名认证', open: 'alipay', hint: '提交后在支付宝内完成核验。' },
  MANUAL: { label: '手动审核', hint: '提交后由管理员审核。' }
}

const LEGACY = { TENCENT: 'TENCENT_FACEID', ALIPAY: 'HUANYING', HUANYING_ALIPAY: 'HUANYING' }

export function realnameProvider(code) {
  return REALNAME_PROVIDERS[LEGACY[code] || code] || {}
}

// Alibaba Cloud requires the visitor's device details to open its face page.
export function aliyunDeviceInfo() {
  const read = () => JSON.stringify(window.getMetaInfo())
  if (typeof window.getMetaInfo === 'function') return Promise.resolve().then(read)
  return new Promise((resolve, reject) => {
    const script = document.createElement('script')
    const fail = () => {
      script.remove()
      reject(new Error('人脸核身组件加载失败，请检查网络后重试。'))
    }
    script.src = 'https://o.alicdn.com/yd-cloudauth/cloudauth-cdn/jsvm_all.js'
    script.onload = resolve
    script.onerror = fail
    setTimeout(fail, 10000)
    document.head.appendChild(script)
  }).then(read)
}
