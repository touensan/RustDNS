<template>
  <div class="forgot" :style="authBackgroundStyle">
    <el-form ref="forgotForm" :model="forgotForm" :rules="forgotRules" class="forgot-form">
      <h3 class="title"><site-wordmark :label="title" :logo="$store.state.settings.siteLogo"><img :src="$store.state.settings.siteLogo || '/favicon.svg'" alt="" />{{ title }}</site-wordmark></h3>
      <el-form-item prop="email">
        <el-input
          v-model="forgotForm.email"
          type="text"
          v-autofill="{ name: 'forgot-email', autocomplete: 'email', ignore: false }"
          placeholder="绑定邮箱"
        >
          <svg-icon slot="prefix" icon-class="email" class="el-input__icon input-icon" />
        </el-input>
        <div v-if="mailEmailSuffixTip" class="auth-email-tip">{{ mailEmailSuffixTip }}</div>
      </el-form-item>
      <el-form-item prop="code" v-if="captchaEnabled">
        <el-input
          v-model="forgotForm.code"
          v-autofill="{ name: 'forgot-captcha', autocomplete: 'off', ignore: false }"
          placeholder="图形验证码"
          style="width: 63%"
        >
          <svg-icon slot="prefix" icon-class="validCode" class="el-input__icon input-icon" />
        </el-input>
        <div class="forgot-code">
          <img :src="codeUrl" @click="getCode" class="forgot-code-img"/>
        </div>
      </el-form-item>
      <el-form-item prop="emailCode">
        <div class="auth-code-row">
          <el-input
            v-model="forgotForm.emailCode"
            maxlength="6"
            v-autofill="{ name: 'forgot-email-code', autocomplete: 'off', ignore: false }"
            placeholder="邮箱验证码"
            class="auth-code-input"
          >
            <svg-icon slot="prefix" icon-class="validCode" class="el-input__icon input-icon" />
          </el-input>
          <el-button class="auth-code-send" :loading="codeSending" :disabled="codeCountdown > 0" @click="sendEmailCode">{{ codeButtonText }}</el-button>
        </div>
      </el-form-item>
      <el-form-item prop="password">
        <el-input
          v-model="forgotForm.password"
          type="password"
          v-autofill="{ name: 'forgot-password', autocomplete: 'new-password', ignore: false }"
          placeholder="新密码"
          show-password
        >
          <svg-icon slot="prefix" icon-class="password" class="el-input__icon input-icon" />
        </el-input>
      </el-form-item>
      <el-form-item prop="confirmPassword">
        <el-input
          v-model="forgotForm.confirmPassword"
          type="password"
          v-autofill="{ name: 'forgot-confirm-password', autocomplete: 'new-password', ignore: false }"
          placeholder="确认新密码"
          show-password
          @keyup.enter.native="handleReset"
        >
          <svg-icon slot="prefix" icon-class="password" class="el-input__icon input-icon" />
        </el-input>
      </el-form-item>
      <el-form-item style="width:100%;">
        <el-button :loading="loading" size="medium" type="primary" style="width:100%;" @click.native.prevent="handleReset">
          <span v-if="!loading">重 置 密 码</span>
          <span v-else>处 理 中...</span>
        </el-button>
        <div class="auth-links">
          <router-link class="link-type" :to="'/login'">返回登录</router-link>
          <router-link class="link-type" :to="'/register'">注册账号</router-link>
        </div>
      </el-form-item>
    </el-form>
    <div class="el-forgot-footer">
      <span>{{ footerContent }}</span>
    </div>
  </div>
</template>

<script>
import { getCodeImg, sendForgotPasswordEmailCode, resetForgotPassword } from "@/api/login"
import { getPublicPortal } from "@/api/dnsr1/portal"

const DEFAULT_AUTH_BACKGROUND = ''

export default {
  name: "ForgotPassword",
  data() {
    const equalToPassword = (rule, value, callback) => {
      if (this.forgotForm.password !== value) {
        callback(new Error("两次输入的密码不一致"))
      } else {
        callback()
      }
    }
    return {
      codeUrl: "",
      forgotForm: {
        email: "",
        code: "",
        uuid: "",
        emailCode: "",
        password: "",
        confirmPassword: ""
      },
      forgotRules: {
        email: [
          { required: true, trigger: "blur", message: "请输入绑定邮箱" },
          { type: "email", trigger: ["blur", "change"], message: "请输入正确的邮箱地址" }
        ],
        code: [{ required: true, trigger: "change", message: "请输入图形验证码" }],
        emailCode: [{ required: true, trigger: "blur", message: "请输入邮箱验证码" }],
        password: [
          { required: true, trigger: "blur", message: "请输入新密码" },
          { min: 5, max: 20, message: "密码长度必须介于 5 和 20 之间", trigger: "blur" },
          { pattern: /^[^<>"'|\\]+$/, message: "不能包含非法字符：< > \" ' \\\ |", trigger: "blur" }
        ],
        confirmPassword: [
          { required: true, trigger: "blur", message: "请再次输入新密码" },
          { required: true, validator: equalToPassword, trigger: "blur" }
        ]
      },
      loading: false,
      codeSending: false,
      authBackgroundImage: DEFAULT_AUTH_BACKGROUND,
      codeCountdown: 0,
      codeTimer: null,
      captchaEnabled: true,
      mailEmailSuffixTip: "",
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
        this.authBackgroundImage = site.authBackgroundImage || DEFAULT_AUTH_BACKGROUND
      }).catch(() => {
        this.authBackgroundImage = DEFAULT_AUTH_BACKGROUND
      })
    },
    getCode() {
      getCodeImg().then(res => {
        this.handleMaintenance(res.maintenance)
        this.captchaEnabled = res.captchaEnabled === undefined ? true : res.captchaEnabled
        this.mailEmailSuffixTip = res.mailEmailSuffixTip || ""
        if (this.captchaEnabled) {
          this.codeUrl = "data:image/gif;base64," + res.img
          this.forgotForm.uuid = res.uuid
        }
      })
    },
    sendEmailCode() {
      if (this.maintenance.enabled) {
        this.$router.replace('/maintenance')
        return
      }
      const fields = this.captchaEnabled ? ["email", "code"] : ["email"]
      Promise.all(fields.map(field => new Promise(resolve => {
        this.$refs["forgotForm"].validateField(field, error => resolve(!error))
      }))).then(results => {
        if (results.some(valid => !valid)) return
        this.codeSending = true
        sendForgotPasswordEmailCode({
          email: this.forgotForm.email,
          code: this.forgotForm.code,
          uuid: this.forgotForm.uuid
        }).then(() => {
          this.$modal.msgSuccess("验证码已发送，请查收邮箱")
          this.startCodeCountdown()
          if (this.captchaEnabled) {
            this.forgotForm.code = ""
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
    handleReset() {
      if (this.maintenance.enabled) {
        this.$router.replace('/maintenance')
        return
      }
      this.$refs.forgotForm.validate(valid => {
        if (valid) {
          this.loading = true
          resetForgotPassword({
            email: this.forgotForm.email,
            emailCode: this.forgotForm.emailCode,
            password: this.forgotForm.password
          }).then(() => {
            this.$modal.msgSuccess("密码已重置，请重新登录")
            this.$router.push("/login")
          }).finally(() => {
            this.loading = false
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
.forgot {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 100%;
  padding: 24px;
  position: relative;
  overflow: hidden;
  background-color: #e6e8eb;
  background-position: center;
  background-size: cover;
  background-repeat: no-repeat;
}
.forgot:before {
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
.forgot-form {
  border-radius: var(--r-md);
  background: rgba(255, 255, 255, .80);
  border: 1px solid rgba(255, 255, 255, .86);
  width: min(440px, calc(100vw - 32px));
  padding: 30px 30px 12px;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .88), 0 24px 70px rgba(24, 27, 32, .24);
  backdrop-filter: blur(22px) saturate(1.25);
  -webkit-backdrop-filter: blur(22px) saturate(1.25);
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
.forgot-form ::v-deep .el-button--primary {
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
.forgot-code {
  width: 33%;
  height: 42px;
  float: right;
  img {
    cursor: pointer;
    vertical-align: middle;
  }
}
.forgot-code-img {
  height: 42px;
  border-radius: var(--r-md);
}
.el-forgot-footer {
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
</style>
