import request from '@/utils/request'

// 登录方法
export function login(username, password, code, uuid) {
  const data = {
    username,
    password,
    code,
    uuid
  }
  return request({
    url: '/login',
    headers: {
      isToken: false,
      repeatSubmit: false
    },
    method: 'post',
    data: data
  })
}

// 注册方法
export function register(data) {
  return request({
    url: '/register',
    headers: {
      isToken: false
    },
    method: 'post',
    data: data
  })
}

// 发送注册邮箱验证码
export function sendRegisterEmailCode(data) {
  return request({
    url: '/register/emailCode',
    headers: {
      isToken: false
    },
    method: 'post',
    data: data
  })
}

// 发送找回密码邮箱验证码
export function sendForgotPasswordEmailCode(data) {
  return request({
    url: '/forgot-password/emailCode',
    headers: {
      isToken: false
    },
    method: 'post',
    data: data
  })
}

// 找回密码重置
export function resetForgotPassword(data) {
  return request({
    url: '/forgot-password/reset',
    headers: {
      isToken: false
    },
    method: 'post',
    data: data
  })
}

// 获取用户详细信息
export function getInfo() {
  return request({
    url: '/getInfo',
    method: 'get'
  })
}

// 解锁屏幕
export function unlockScreen(password) {
  return request({
    url: '/unlockscreen',
    method: 'post',
    data: { password }
  })
}

// 退出方法
export function logout() {
  return request({
    url: '/logout',
    method: 'post'
  })
}

// 获取验证码
export function getCodeImg() {
  return request({
    url: '/captchaImage',
    headers: {
      isToken: false
    },
    method: 'get',
    timeout: 20000
  })
}
