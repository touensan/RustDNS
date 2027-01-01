<template>
  <div class="login" :style="authBackgroundStyle">
    <el-form ref="loginForm" :model="loginForm" :rules="loginRules" class="login-form" autocomplete="on" @submit.native.prevent="handleLogin">
      <h3 class="title"><site-wordmark :label="title" :logo="$store.state.settings.siteLogo"><img :src="$store.state.settings.siteLogo || '/favicon.svg'" alt="" />{{title}}</site-wordmark></h3>
      <el-form-item prop="username">
        <el-input
          v-model="loginForm.username"
          type="text"
          v-autofill="{ name: 'username', autocomplete: 'username', ignore: false }"
          placeholder="账号或邮箱"
        >
          <svg-icon slot="prefix" icon-class="user" class="el-input__icon input-icon" />
        </el-input>
      </el-form-item>
      <el-form-item prop="password">
        <el-input
          v-model="loginForm.password"
          type="password"
          v-autofill="{ name: 'password', autocomplete: 'current-password', ignore: false }"
          placeholder="密码"
          @keyup.enter.native="handleLogin"
        >
          <svg-icon slot="prefix" icon-class="password" class="el-input__icon input-icon" />
        </el-input>
      </el-form-item>
      <el-form-item prop="code" v-if="captchaEnabled">
        <el-input
          v-model="loginForm.code"
          v-autofill="{ name: 'login-captcha', autocomplete: 'off', ignore: false }"
          placeholder="验证码"
          style="width: 63%"
          @keyup.enter.native="handleLogin"
        >
          <svg-icon slot="prefix" icon-class="validCode" class="el-input__icon input-icon" />
        </el-input>
        <div class="login-code">
          <img :src="codeUrl" @click="getCode" class="login-code-img"/>
        </div>
      </el-form-item>
      <div class="remember-row">
        <el-checkbox v-model="loginForm.rememberMe" @change="handleRememberChange">记住密码</el-checkbox>
      </div>
      <el-form-item style="width:100%;">
        <el-button
          :loading="loading"
          size="medium"
          type="primary"
          style="width:100%;"
          @click.native.prevent="handleLogin"
        >
          <span v-if="!loading">登 录</span>
          <span v-else>登 录 中...</span>
        </el-button>
        <div class="auth-links">
          <router-link class="link-type" :to="'/forgot'">忘记密码</router-link>
          <router-link class="link-type" :to="'/register'">注册账号</router-link>
        </div>
      </el-form-item>
    </el-form>
    <!--  底部  -->
    <div class="el-login-footer">
      <span>{{ footerContent }}</span>
    </div>
  </div>
</template>

<script>
import { getCodeImg } from "@/api/login"
import { normalizeLoginTarget } from '@/utils/loginTarget'
import { getPublicPortal } from "@/api/dnsr1/portal"
import Cookies from "js-cookie"
import {
  forgetRememberedPassword,
  loadRememberedCredentials,
  saveRememberedPassword,
  saveToBrowserPasswordManager
} from "@/utils/rememberedCredentials"

const DEFAULT_AUTH_BACKGROUND = ''
const REMEMBER_DAYS = 30
const REMEMBER_STORAGE_KEY = 'dnsr1.remembered-login'

export default {
  name: "Login",
  data() {
    return {
      codeUrl: "",
      loginForm: {
        username: "",
        password: "",
        rememberMe: true,
        code: "",
        uuid: ""
      },
      loginRules: {
        username: [
          { required: true, trigger: "blur", message: "请输入您的账号或邮箱" }
        ],
        password: [
          { required: true, trigger: "blur", message: "请输入您的密码" }
        ],
        code: [{ required: true, trigger: "change", message: "请输入验证码" }]
      },
      loading: false,
      authBackgroundImage: DEFAULT_AUTH_BACKGROUND,
      maintenance: {},
      // 验证码开关
      captchaEnabled: true,
      redirect: undefined
    }
  },
  computed: {
    title() {
      return this.$store.state.settings.siteName || process.env.VUE_APP_TITLE
    },
    footerContent() {
      return this.$store.state.settings.footerContent
    },
    authBackgroundStyle() {
      if (!this.authBackgroundImage) return {}
      return {
        backgroundImage: `linear-gradient(135deg, rgba(var(--brand-navigation-rgb), .58), rgba(var(--brand-navigation-rgb), .18)), url("${this.authBackgroundImage}")`
      }
    }
  },
  watch: {
    $route: {
      handler: function(route) {
        this.redirect = route.query && route.query.redirect
      },
      immediate: true
    }
  },
  created() {
    this.restoreRememberedCredentials()
    this.getCode()
    this.loadAuthBackground()
  },
  methods: {
    loadAuthBackground() {
      getPublicPortal({ hideErrorMessage: true }).then(response => {
        const data = response.data || {}
        const site = data.site || {}
        this.$store.dispatch('settings/applySiteInfo', site)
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
        if (this.captchaEnabled) {
          this.codeUrl = "data:image/gif;base64," + res.img
          this.loginForm.uuid = res.uuid
        }
      })
    },
    rememberCookieOptions() {
      return {
        expires: REMEMBER_DAYS,
        path: "/",
        sameSite: "Lax",
        secure: window.location.protocol === "https:"
      }
    },
    removeRememberCookie(name) {
      Cookies.remove(name)
      Cookies.remove(name, { path: "/" })
    },
    readRememberMetadata() {
      try {
        const value = JSON.parse(window.localStorage.getItem(REMEMBER_STORAGE_KEY) || '{}')
        return value && typeof value === 'object' ? value : {}
      } catch (error) {
        return {}
      }
    },
    saveRememberMetadata(username) {
      try {
        window.localStorage.setItem(REMEMBER_STORAGE_KEY, JSON.stringify({
          remembered: true,
          username,
          savedAt: Date.now()
        }))
      } catch (error) {
        // Cookie and IndexedDB remain available when browser storage is restricted.
      }
    },
    saveForgottenMetadata() {
      try {
        window.localStorage.setItem(REMEMBER_STORAGE_KEY, JSON.stringify({
          remembered: false,
          savedAt: Date.now()
        }))
      } catch (error) {
        // Ignore restricted browser storage; the other stores are still cleared.
      }
    },
    async restoreRememberedCredentials() {
      // G170 之前的可逆密码 Cookie 不再使用，发现后继续清除。
      this.removeRememberCookie("password")
      const metadata = this.readRememberMetadata()
      const savedChoice = Cookies.get("rememberMe")
      const remembered = savedChoice === undefined
        ? metadata.remembered !== false
        : savedChoice === "true"
      const username = remembered ? (Cookies.get("username") || metadata.username || "") : ""
      this.loginForm.rememberMe = remembered
      if (username && !this.loginForm.username) this.loginForm.username = username
      if (!remembered) return
      const credentials = await loadRememberedCredentials(username)
      if (!credentials || !this.loginForm.rememberMe) return
      const currentUsername = (this.loginForm.username || '').trim()
      if (currentUsername && currentUsername !== credentials.username) return
      if (!this.loginForm.username) this.loginForm.username = credentials.username
      if (!this.loginForm.password) {
        this.loginForm.password = credentials.password
        this.$nextTick(() => {
          const input = this.$el && this.$el.querySelector('input[name="password"]')
          if (input && input.value !== credentials.password) {
            input.value = credentials.password
            input.dispatchEvent(new Event('input', { bubbles: true }))
          }
        })
      }
    },
    clearRememberedCredentials() {
      this.removeRememberCookie("username")
      this.removeRememberCookie("password")
      this.removeRememberCookie("rememberMe")
      Cookies.set("rememberMe", "false", this.rememberCookieOptions())
      this.saveForgottenMetadata()
      return forgetRememberedPassword()
    },
    handleRememberChange(remembered) {
      if (!remembered) {
        this.clearRememberedCredentials()
      }
    },
    async persistRememberedCredentials(credentials) {
      if (!credentials.rememberMe) {
        await this.clearRememberedCredentials()
        return
      }
      const options = this.rememberCookieOptions()
      Cookies.set("username", credentials.username, options)
      Cookies.set("rememberMe", "true", options)
      this.removeRememberCookie("password")
      this.saveRememberMetadata(credentials.username)
      const saved = await saveRememberedPassword(credentials.username, credentials.password)
      if (!saved) {
        this.loginForm.rememberMe = false
        await this.clearRememberedCredentials()
        this.$message.warning('当前浏览器禁止设备存储，本次未能记住密码')
        return false
      }
      // Native password managers are an additional convenience, not a prerequisite for navigation.
      saveToBrowserPasswordManager(credentials.username, credentials.password).catch(() => {})
      return true
    },
    handleLogin() {
      if (this.maintenance.enabled && !this.isAdminEntry()) {
        this.$router.replace('/maintenance')
        return
      }
      this.$refs.loginForm.validate(valid => {
        if (valid) {
          this.loading = true
          const credentials = {
            username: this.loginForm.username.trim(),
            password: this.loginForm.password,
            rememberMe: this.loginForm.rememberMe
          }
          this.$store.dispatch("Login", this.loginForm).then(() => {
            this.persistRememberedCredentials(credentials).catch(() => {}).then(() => {
              this.$router.push({ path: this.resolveLoginTarget() }).catch(()=>{})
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
    resolveLoginTarget() {
      // Admin and demo-admin users stay on the real dashboard; ordinary users are redirected
      // from /index to their account console by the dashboard page after roles are loaded.
      return normalizeLoginTarget(this.redirect)
    },
    handleMaintenance(status) {
      this.maintenance = status || {}
      if (this.maintenance.enabled && !this.isAdminEntry()) {
        this.$router.replace('/maintenance')
      }
    },
    isAdminEntry() {
      return this.$route.query && this.$route.query.admin === '1'
    }
  }
}
</script>

<style rel="stylesheet/scss" lang="scss" scoped>
.login {
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100%;
  min-height: 100%;
  padding: 24px;
  position: relative;
  overflow: hidden;
  background-color: var(--brand-background);
  background-position: center;
  background-size: cover;
  background-repeat: no-repeat;
}
.login:before {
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

.login-form {
  border-radius: var(--r-md);
  background: rgba(246, 247, 248, .88);
  border: 1px solid rgba(255, 255, 255, .86);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .88), 0 24px 70px rgba(24, 27, 32, .24);
  backdrop-filter: blur(22px) saturate(1.25);
  -webkit-backdrop-filter: blur(22px) saturate(1.25);
  width: min(420px, calc(100vw - 32px));
  padding: 30px 30px 12px;
  z-index: 1;
  .el-input {
    height: 42px;
    input {
      height: 42px;
      border-radius: var(--r-md);
      border-color: rgba(132, 151, 174, .24);
      background: rgba(255, 255, 255, .72);
      color: #334155;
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
.login-form ::v-deep .el-button--primary {
  border: 0;
  border-radius: var(--r-md);
  background: var(--brand-gradient);
  color: #fff !important;
  box-shadow: 0 14px 34px rgba(var(--brand-action-rgb), .27);
  font-weight: 900;
}
.remember-row {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  gap: 12px;
  margin: -2px 2px 16px;
}
.remember-row ::v-deep .el-checkbox__label {
  color: #475569;
  font-weight: 700;
}
.remember-row ::v-deep .el-checkbox__input.is-checked + .el-checkbox__label {
  color: #334155 !important;
}
.login-tip {
  font-size: 13px;
  text-align: center;
  color: #bfbfbf;
}
.login-code {
  width: 33%;
  height: 42px;
  float: right;
  img {
    cursor: pointer;
    vertical-align: middle;
  }
}
.el-login-footer {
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
.login-code-img {
  height: 42px;
  border-radius: var(--r-md);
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
  color: #334155;
  transition: color .18s ease;
}
.auth-links .link-type:hover,
.auth-links .link-type:focus-visible {
  color: var(--brand-action);
}
</style>
