<template>
  <div class="register" :style="authBackgroundStyle">
    <el-form ref="registerForm" :model="registerForm" :rules="registerRules" class="register-form">
      <h3 class="title"><site-wordmark :label="title" :logo="$store.state.settings.siteLogo"><img :src="$store.state.settings.siteLogo || '/favicon.svg'" alt="" />{{title}}</site-wordmark></h3>
      <el-form-item prop="username">
        <el-input
          v-model="registerForm.username"
          type="text"
          v-autofill="{ name: 'register-username', autocomplete: 'username', ignore: false }"
          placeholder="账号"
        >
          <svg-icon slot="prefix" icon-class="user" class="el-input__icon input-icon" />
        </el-input>
      </el-form-item>
      <el-form-item prop="email">
        <el-input
          v-model="registerForm.email"
          type="text"
          v-autofill="{ name: 'register-email', autocomplete: 'email', ignore: false }"
          placeholder="绑定邮箱"
        >
          <svg-icon slot="prefix" icon-class="email" class="el-input__icon input-icon" />
        </el-input>
        <div v-if="mailEmailSuffixTip" class="auth-email-tip">{{ mailEmailSuffixTip }}</div>
      </el-form-item>
      <el-form-item prop="password">
        <el-input
          v-model="registerForm.password"
          type="password"
          v-autofill="{ name: 'register-password', autocomplete: 'new-password', ignore: false }"
          placeholder="密码"
          @keyup.enter.native="handleRegister"
        >
          <svg-icon slot="prefix" icon-class="password" class="el-input__icon input-icon" />
        </el-input>
      </el-form-item>
      <el-form-item prop="confirmPassword">
        <el-input
          v-model="registerForm.confirmPassword"
          type="password"
          v-autofill="{ name: 'register-confirm-password', autocomplete: 'new-password', ignore: false }"
          placeholder="确认密码"
          @keyup.enter.native="handleRegister"
        >
          <svg-icon slot="prefix" icon-class="password" class="el-input__icon input-icon" />
        </el-input>
      </el-form-item>
      <el-form-item prop="code" v-if="captchaEnabled">
        <el-input
          v-model="registerForm.code"
          v-autofill="{ name: 'register-captcha', autocomplete: 'off', ignore: false }"
          placeholder="图形验证码"
          style="width: 63%"
          @keyup.enter.native="handleRegister"
        >
          <svg-icon slot="prefix" icon-class="validCode" class="el-input__icon input-icon" />
        </el-input>
        <div class="register-code">
          <img :src="codeUrl" @click="getCode" class="register-code-img"/>
        </div>
      </el-form-item>
      <el-form-item v-if="registerEmailCodeEnabled" prop="emailCode">
        <div class="auth-code-row">
          <el-input
            v-model="registerForm.emailCode"
            maxlength="6"
            v-autofill="{ name: 'register-email-code', autocomplete: 'off', ignore: false }"
            placeholder="邮箱验证码"
            class="auth-code-input"
            @keyup.enter.native="handleRegister"
          >
            <svg-icon slot="prefix" icon-class="validCode" class="el-input__icon input-icon" />
          </el-input>
          <el-button
            class="auth-code-send"
            :loading="codeSending"
            :disabled="codeCountdown > 0"
            @click="sendEmailCode"
          >{{ codeButtonText }}</el-button>
        </div>
      </el-form-item>
      <el-form-item style="width:100%;">
        <el-button
          :loading="loading || registerNoticeLoading"
          :disabled="registerNoticeLoading"
          size="medium"
          type="primary"
          style="width:100%;"
          @click.native.prevent="handleRegister"
        >
          <span v-if="loading">注 册 中...</span>
          <span v-else-if="registerNoticeLoading">加载注册须知...</span>
          <span v-else>注 册</span>
        </el-button>
        <div class="auth-links">
          <router-link class="link-type" :to="'/login'">已有账号登录</router-link>
          <router-link class="link-type" :to="'/forgot'">忘记密码</router-link>
        </div>
      </el-form-item>
    </el-form>
    <!--  底部  -->
    <div class="el-register-footer">
      <span>{{ footerContent }}</span>
    </div>
    <el-dialog
      :title="registerNotice.noticeTitle || '注册须知'"
      :visible.sync="registerNoticeOpen"
      width="620px"
      append-to-body
      custom-class="dnsr1-register-notice-dialog"
      :show-close="false"
      :close-on-click-modal="false"
      :close-on-press-escape="false"
    >
      <div class="register-notice-meta">
        <span>{{ parseTime(registerNotice.publishTime || registerNotice.updateTime || registerNotice.createTime) }}</span>
      </div>
      <div class="register-notice-content" v-html="registerNotice.noticeContent || '暂无内容'"></div>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="confirmRegisterNotice">我已阅读并同意</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { getCodeImg, register, sendRegisterEmailCode } from "@/api/login"
import { getPublicPortal } from "@/api/dnsr1/portal"
import { getRegisterPopupNotice } from "@/api/system/notice"

const DEFAULT_AUTH_BACKGROUND = ''

export default {
  name: "Register",
  data() {
    const equalToPassword = (rule, value, callback) => {
      if (this.registerForm.password !== value) {
        callback(new Error("两次输入的密码不一致"))
      } else {
        callback()
      }
    }
    const validateCaptcha = (rule, value, callback) => {
      if (this.captchaEnabled && !this.registerEmailCodeEnabled && !value) {
        callback(new Error("请输入验证码"))
      } else {
        callback()
      }
    }
    const validateEmailCode = (rule, value, callback) => {
      if (this.registerEmailCodeEnabled && !value) {
        callback(new Error("请输入邮箱验证码"))
      } else {
        callback()
      }
    }
    return {
      codeUrl: "",
      registerForm: {
        username: "",
        email: "",
        password: "",
        confirmPassword: "",
        code: "",
        uuid: "",
        emailCode: ""
      },
      registerRules: {
        username: [
          { required: true, trigger: "blur", message: "请输入您的账号" },
          { min: 2, max: 20, message: '用户账号长度必须介于 2 和 20 之间', trigger: 'blur' }
        ],
        email: [
          { required: true, trigger: "blur", message: "请输入绑定邮箱" },
          { type: "email", trigger: ["blur", "change"], message: "请输入正确的邮箱地址" },
          { pattern: /^[^+＋]+$/, trigger: ["blur", "change"], message: "注册邮箱不能使用加号别名，请填写原始邮箱地址" }
        ],
        password: [
          { required: true, trigger: "blur", message: "请输入您的密码" },
          { min: 5, max: 20, message: "用户密码长度必须介于 5 和 20 之间", trigger: "blur" },
          { pattern: /^[^<>"'|\\]+$/, message: "不能包含非法字符：< > \" ' \\\ |", trigger: "blur" }
        ],
        confirmPassword: [
          { required: true, trigger: "blur", message: "请再次输入您的密码" },
          { required: true, validator: equalToPassword, trigger: "blur" }
        ],
        code: [{ validator: validateCaptcha, trigger: "change" }],
        emailCode: [{ validator: validateEmailCode, trigger: "blur" }]
      },
      loading: false,
      codeSending: false,
      authBackgroundImage: DEFAULT_AUTH_BACKGROUND,
      codeCountdown: 0,
      codeTimer: null,
      captchaEnabled: true,
      registerEmailCodeEnabled: true,
      mailEmailSuffixTip: "",
      registerNotice: {},
      registerNoticeOpen: false,
      registerNoticeConfirmed: true,
      registerNoticeLoading: true,
      maintenance: {}
    }
  },
  computed: {
    title() {
      return this.$store.state.settings.siteName || process.env.VUE_APP_TITLE
    },
    footerContent() {
      return this.$store.state.settings.footerContent
    },
    codeButtonText() {
      return this.codeCountdown > 0 ? `${this.codeCountdown}s` : "发送验证码"
    },
    authBackgroundStyle() {
      if (!this.authBackgroundImage) return {}
      return {
        backgroundImage: `linear-gradient(135deg, rgba(24, 27, 32, .52), rgba(255, 246, 196, .16)), url("${this.authBackgroundImage}")`
      }
    }
  },
  created() {
    this.getCode()
    this.loadAuthBackground()
    this.loadRegisterNotice()
  },
  beforeDestroy() {
    this.clearCodeTimer()
  },
  methods: {
    loadAuthBackground() {
      getPublicPortal({ hideErrorMessage: true }).then(response => {
        const data = response.data || {}
        const site = data.site || {}
        this.handleMaintenance(data.maintenance)
        this.authBackgroundImage = site.portalHeroImage || DEFAULT_AUTH_BACKGROUND
      }).catch(() => {
        this.authBackgroundImage = DEFAULT_AUTH_BACKGROUND
      })
    },
    loadRegisterNotice() {
      getRegisterPopupNotice().then(response => {
        const notice = response.data || {}
        if (notice.noticeId) {
          this.registerNotice = notice
          this.registerNoticeConfirmed = false
          this.registerNoticeOpen = true
        }
      }).catch(() => {}).finally(() => {
        this.registerNoticeLoading = false
      })
    },
    confirmRegisterNotice() {
      this.registerNoticeConfirmed = true
      this.registerNoticeOpen = false
    },
    getCode() {
      getCodeImg().then(res => {
        this.handleMaintenance(res.maintenance)
        this.captchaEnabled = res.captchaEnabled === undefined ? true : res.captchaEnabled
        this.registerEmailCodeEnabled = this.readSwitch(res.registerEmailCodeEnabled, true)
        this.mailEmailSuffixTip = res.mailEmailSuffixTip || ""
        if (this.captchaEnabled) {
          this.codeUrl = "data:image/gif;base64," + res.img
          this.registerForm.uuid = res.uuid
        }
      })
    },
    readSwitch(value, fallback) {
      if (value === undefined || value === null) return fallback
      return value === true || value === 'true' || value === '1' || value === 1
    },
    sendEmailCode() {
      if (this.maintenance.enabled) {
        this.$router.replace('/maintenance')
        return
      }
      this.$refs.registerForm.validateField("email", error => {
        if (error) return
        if (this.captchaEnabled && !this.registerForm.code) {
          this.$modal.msgWarning("请先填写图形验证码")
          return
        }
        this.codeSending = true
        sendRegisterEmailCode({
          email: this.registerForm.email,
          code: this.registerForm.code,
          uuid: this.registerForm.uuid
        }).then(() => {
          this.$modal.msgSuccess("验证码已发送，请查收邮箱")
          this.startCodeCountdown()
          if (this.captchaEnabled) {
            this.registerForm.code = ""
            this.getCode()
          }
        }).catch(() => {
          if (this.captchaEnabled) {
            this.getCode()
          }
        }).finally(() => {
          this.codeSending = false
        })
      })
    },
    handleRegister() {
      if (this.maintenance.enabled) {
        this.$router.replace('/maintenance')
        return
      }
      if (this.registerNoticeLoading) {
        this.$modal.msgWarning("注册须知加载中，请稍候")
        return
      }
      if (this.registerNotice.noticeId && !this.registerNoticeConfirmed) {
        this.registerNoticeOpen = true
        return
      }
      this.$refs.registerForm.validate(valid => {
        if (valid) {
          this.loading = true
          register(this.registerForm).then(() => {
            const username = this.registerForm.username
            this.$alert(`账号 ${username} 注册成功，默认权限已开通。`, '注册成功', {
              type: 'success',
              customClass: 'dnsr1-auth-message-box',
              confirmButtonText: '去登录',
              closeOnClickModal: false,
              closeOnPressEscape: false,
              callback: () => {
                this.$router.push("/login")
              }
            })
          }).catch(() => {
            this.loading = false
            if (this.captchaEnabled) {
              this.getCode()
            }
          })
        }
      })
    },
    startCodeCountdown() {
      this.clearCodeTimer()
      this.codeCountdown = 60
      this.codeTimer = setInterval(() => {
        this.codeCountdown -= 1
        if (this.codeCountdown <= 0) {
          this.clearCodeTimer()
        }
      }, 1000)
    },
    clearCodeTimer() {
      if (this.codeTimer) {
        clearInterval(this.codeTimer)
        this.codeTimer = null
      }
      if (this.codeCountdown < 0) {
        this.codeCountdown = 0
      }
    },
    handleMaintenance(status) {
      this.maintenance = status || {}
      if (this.maintenance.enabled) {
        this.$router.replace('/maintenance')
      }
    }
  }
}
</script>

<style rel="stylesheet/scss" lang="scss" scoped>
.register {
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100%;
  min-height: 100%;
  padding: 24px;
  position: relative;
  overflow: hidden;
  background-color: #e6e8eb;
  background-position: center;
  background-size: cover;
  background-repeat: no-repeat;
}
.register:before {
  content: "";
  position: absolute;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, .18), rgba(255, 255, 255, .06)),
    linear-gradient(90deg, rgba(255, 255, 255, .34), rgba(255, 255, 255, 0) 48%);
  backdrop-filter: blur(1px);
}
.title {
  margin: 0 auto 28px;
  text-align: center;
  color: #172033;
  font-size: 24px;
  font-weight: 900;
  letter-spacing: 0;
}

.register-form {
  border-radius: var(--r-md);
  background: rgba(255, 255, 255, .80);
  border: 1px solid rgba(255, 255, 255, .86);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .88), 0 24px 70px rgba(24, 27, 32, .24);
  backdrop-filter: blur(22px) saturate(1.25);
  -webkit-backdrop-filter: blur(22px) saturate(1.25);
  width: min(460px, calc(100vw - 32px));
  padding: 30px 30px 12px;
  z-index: 1;
  .el-input {
    height: 42px;
    input {
      height: 42px;
      border-radius: var(--r-md);
      border-color: rgba(132, 151, 174, .24);
      background: rgba(255, 255, 255, .72);
      color: #172033;
      font-weight: 700;
    }
  }
  .input-icon {
    height: 42px;
    width: 14px;
    margin-left: 2px;
    color: #8ea1b8;
  }
}
.register-form ::v-deep .el-button--primary {
  border: 0;
  border-radius: var(--r-md);
  background: linear-gradient(135deg, #45494f, #45494f);
  box-shadow: 0 14px 34px rgba(69, 73, 79, .30);
  font-weight: 900;
}
.auth-code-row {
  display: flex;
  align-items: stretch;
  gap: 10px;
}
.auth-code-input {
  flex: 1;
  min-width: 0;
}
.auth-code-send {
  width: 116px;
  height: 42px;
  padding: 0 12px;
  border-radius: var(--r-md);
  border: 1px solid rgba(132, 151, 174, .26);
  background: rgba(255, 255, 255, .74);
  color: #526173;
  font-weight: 800;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .78);
}
.auth-code-send:hover,
.auth-code-send:focus {
  color: #45494f;
  border-color: rgba(69, 73, 79, .42);
  background: rgba(246, 247, 248, .9);
}
.auth-links {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  margin-top: 14px;
}
.auth-links .link-type {
  font-weight: 700;
  color: #45494f;
}
.auth-email-tip {
  margin-top: 6px;
  color: #6f7f94;
  font-size: 12px;
  line-height: 18px;
}
.register-tip {
  font-size: 13px;
  text-align: center;
  color: #bfbfbf;
}
.register-code {
  width: 33%;
  height: 42px;
  float: right;
  img {
    cursor: pointer;
    vertical-align: middle;
  }
}
.el-register-footer {
  height: 40px;
  line-height: 40px;
  position: fixed;
  bottom: 0;
  width: 100%;
  text-align: center;
  color: rgba(255, 255, 255, .86);
  font-family: Arial;
  font-size: 12px;
  letter-spacing: 1px;
}
.register-code-img {
  height: 42px;
  border-radius: var(--r-md);
}
.register-notice-meta {
  margin-bottom: 12px;
  color: #8a97aa;
  font-size: 12px;
}
.register-notice-content {
  max-height: 56vh;
  overflow: auto;
  padding: 14px 16px;
  border: 1px solid #e6e8eb;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #344054;
  line-height: 1.75;
  word-break: break-word;
}
.register-notice-content ::v-deep p {
  margin: 0 0 8px;
}
.register-notice-content ::v-deep img {
  max-width: 100%;
  height: auto;
}
</style>
