<template>
  <div class="app-container profile-page">
    <div class="profile-layout">
      <el-card shadow="never" class="profile-card">
        <div class="profile-hero">
          <div class="avatar-shell">
            <userAvatar />
          </div>
          <div class="profile-name">{{ user.userName || '-' }}</div>
          <div class="profile-subtitle">{{ user.nickName || '未设置昵称' }}</div>
          <div class="profile-badges">
            <span class="profile-badge success">{{ accountStatusText }}</span>
            <span class="profile-badge">{{ securityStatusText }}</span>
          </div>
        </div>

        <div class="profile-metrics">
          <div class="metric-item">
            <div class="metric-value">{{ user.email ? '已绑定' : '未绑定' }}</div>
            <div class="metric-label">邮箱</div>
          </div>
          <div class="metric-item">
            <div class="metric-value">{{ user.phonenumber ? '已绑定' : '未绑定' }}</div>
            <div class="metric-label">手机</div>
          </div>
        </div>

        <div class="profile-realname-bar" :class="'status-' + realnameStatusClass">
          <div class="realname-bar-icon"><svg-icon icon-class="validCode" /></div>
          <div class="realname-bar-body">
            <div class="realname-bar-label">实名认证</div>
            <div class="realname-bar-value">{{ realnameStatusText }}</div>
            <div class="realname-bar-meta">{{ realnameProviderText }}</div>
          </div>
          <el-button size="mini" @click="goRealname">{{ realnameActionText }}</el-button>
        </div>

        <div v-if="!isRestrictedRole" class="profile-realname-bar">
          <div class="realname-bar-icon"><i class="el-icon-key" /></div>
          <div class="realname-bar-body">
            <div class="realname-bar-label">账号授权</div>
            <div class="realname-bar-value">API 密钥</div>
            <div class="realname-bar-meta">供脚本和其他程序调用</div>
          </div>
          <el-button size="mini" @click="goApiKey">管理密钥</el-button>
        </div>
        <div class="profile-info-list">
          <div class="profile-info-row">
            <div class="info-label"><svg-icon icon-class="user" />用户名</div>
            <div class="info-value">{{ user.userName || '-' }}</div>
          </div>
          <div class="profile-info-row">
            <div class="info-label"><svg-icon icon-class="validCode" />实名状态</div>
            <div class="info-value">{{ realnameStatusText }}</div>
          </div>
          <div v-if="showRealnameIdentity" class="profile-info-row">
            <div class="info-label"><svg-icon icon-class="people" />实名姓名</div>
            <div class="info-value">{{ realnameMaskedName }}</div>
          </div>
          <div v-if="showRealnameIdentity" class="profile-info-row">
            <div class="info-label"><svg-icon icon-class="documentation" />证件号码</div>
            <div class="info-value">{{ realnameMaskedId }}</div>
          </div>
          <div class="profile-info-row" v-if="user.email">
            <div class="info-label"><svg-icon icon-class="email" />邮箱</div>
            <div class="info-value">{{ user.email }}</div>
          </div>
          <div class="profile-info-row" v-if="user.phonenumber">
            <div class="info-label"><svg-icon icon-class="phone" />手机</div>
            <div class="info-value">{{ user.phonenumber }}</div>
          </div>
          <div class="profile-info-row">
            <div class="info-label"><svg-icon icon-class="peoples" />角色</div>
            <div class="info-value">{{ roleGroup || '-' }}</div>
          </div>
          <div class="profile-info-row">
            <div class="info-label"><svg-icon icon-class="date" />创建日期</div>
            <div class="info-value">{{ user.createTime || '-' }}</div>
          </div>
        </div>
      </el-card>

      <el-card ref="profileEditor" shadow="never" class="profile-editor-card">
        <div class="editor-header">
          <div class="editor-title">账号设置</div>
          <el-tag v-if="emailVerifyRequired" type="success" effect="plain">邮箱验证已开启</el-tag>
          <el-tag v-else type="info" effect="plain">邮箱验证未强制</el-tag>
        </div>
        <el-tabs v-model="selectedTab" class="profile-tabs">
          <el-tab-pane label="基本资料" name="userinfo">
            <userInfo
              :user="user"
              :email-verify-required="emailVerifyRequired"
              :mail-email-suffix-tip="mailEmailSuffixTip"
              @refresh="getUser"
            />
          </el-tab-pane>
          <el-tab-pane label="修改密码" name="resetPwd">
            <resetPwd :email-verify-required="emailVerifyRequired" :mail-email-suffix-tip="mailEmailSuffixTip" />
          </el-tab-pane>
          <el-tab-pane v-if="!isRestrictedRole" label="API 密钥" name="api">
            <account-keys v-if="selectedTab === 'api'" />
          </el-tab-pane>
        </el-tabs>
      </el-card>
    </div>
  </div>
</template>

<script>
import AccountKeys from './AccountKeys.vue'
import '@/assets/styles/whiteyun-pages.css'
import userAvatar from "./userAvatar"
import userInfo from "./userInfo"
import resetPwd from "./resetPwd"
import { getUserProfile } from "@/api/system/user"
import { getUserContext, latestUserRealname } from "@/api/dnsr1/userTenant"

export default {
  name: "Profile",
  components: { AccountKeys, userAvatar, userInfo, resetPwd },
  data() {
    return {
      user: {},
      roleGroup: {},
      postGroup: {},
      dnsr1Context: {},
      realnameResult: {},
      mailEnabled: false,
      emailCodeEnabled: false,
      emailVerifyRequired: false,
      mailEmailSuffixTip: "",
      selectedTab: "userinfo"
    }
  },
  computed: {
    isRestrictedRole() { return (this.$store.getters.roles || []).includes('restricted') },
    accountStatusText() {
      return this.user.status === "1" ? "账号停用" : "账号正常"
    },
    securityStatusText() {
      if (this.emailVerifyRequired) {
        return "邮箱验证码"
      }
      if (!this.mailEnabled) {
        return "发信关闭"
      }
      return this.emailCodeEnabled ? "等待启用" : "便捷模式"
    },
    realnameProfile() {
      return (this.dnsr1Context && this.dnsr1Context.profile) || {}
    },
    realnameConfig() {
      return (this.dnsr1Context && this.dnsr1Context.realnameConfig) || {}
    },
    realnameStatusValue() {
      const profileStatus = this.realnameProfile.realnameStatus
      if (profileStatus !== undefined && profileStatus !== null && profileStatus !== "" && Number(profileStatus) > 0) {
        return Number(profileStatus)
      }
      const latestStatus = this.realnameResult && this.realnameResult.status
      if (latestStatus !== undefined && latestStatus !== null && latestStatus !== "") {
        return Number(latestStatus)
      }
      return Number(profileStatus || 0)
    },
    realnameStatusText() {
      if (this.realnameStatusValue === 1) {
        return "已实名"
      }
      if (this.realnameStatusValue === 2) {
        return "已驳回"
      }
      return "未实名"
    },
    realnameStatusClass() {
      if (this.realnameStatusValue === 1) {
        return "passed"
      }
      if (this.realnameStatusValue === 2) {
        return "rejected"
      }
      return "pending"
    },
    realnameProviderText() {
      const providerCode = (this.realnameResult && this.realnameResult.providerCode) || this.realnameConfig.providerCode
      const map = {
        MANUAL: "手动审核",
        ALIPAY: "幻影接口",
        HUANYING: "幻影接口",
        HUANYING_ALIPAY: "幻影接口",
        TENCENT: "腾讯云人脸核身",
        TENCENT_FACEID: "腾讯云人脸核身"
      }
      return map[providerCode] || providerCode || "暂未配置"
    },
    realnameMaskedName() {
      return (this.realnameResult && this.realnameResult.realNameMasked) || this.realnameProfile.realNameMasked || "-"
    },
    realnameMaskedId() {
      return (this.realnameResult && this.realnameResult.idcardMasked) || this.realnameProfile.idcardMasked || "-"
    },
    showRealnameIdentity() {
      return this.realnameStatusValue === 1
    },
    realnameActionText() {
      return this.realnameStatusValue === 1 ? "查看" : "去认证"
    }
  },
  created() {
    const activeTab = this.$route.params && this.$route.params.activeTab
    if (activeTab) {
      this.selectedTab = activeTab
    }
    this.getUser()
    this.getRealnameInfo()
  },
  watch: { '$route.fullPath'() { this.followKeyLink() } },
  mounted() { this.followKeyLink() },
  methods: {
    followKeyLink() {
      if (this.$route.query.tab === 'api' && !this.isRestrictedRole) this.goApiKey()
    },
    goApiKey() {
      this.selectedTab = 'api'
      this.$nextTick(() => this.$refs.profileEditor.$el.scrollIntoView({ block: 'start' }))
    },
    getUser() {
      getUserProfile().then(response => {
        this.user = response.data
        this.roleGroup = response.roleGroup
        this.postGroup = response.postGroup
        this.mailEnabled = !!response.mailEnabled
        this.emailCodeEnabled = !!response.emailCodeEnabled
        this.emailVerifyRequired = !!response.emailVerifyRequired
        this.mailEmailSuffixTip = response.mailEmailSuffixTip || ""
      })
    },
    getRealnameInfo() {
      getUserContext().then(response => {
        this.dnsr1Context = response.data || {}
      })
      latestUserRealname().then(response => {
        this.realnameResult = response.data || {}
      })
    },
    goRealname() {
      const target = { path: "/account/realname", query: { tab: "realname" }}
      const resolved = this.$router.resolve(target)
      const route = resolved && resolved.route
      const matched = route && route.matched && route.matched.length > 0
      if (matched && route.path !== "/404" && route.path !== "*") {
        this.$router.push(target)
        return
      }
      this.$router.push({ path: "/account/console", query: { tab: "realname" }})
    }
  }
}
</script>

<style scoped>
.profile-page {
  background: var(--control-surface);
  min-height: calc(100vh - 84px);
}
.profile-layout {
  display: grid;
  grid-template-columns: minmax(280px, 360px) minmax(0, 1fr);
  gap: 20px;
}
.profile-card,
.profile-editor-card {
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}
.profile-hero {
  margin: -20px -20px 0;
  padding: 28px 20px 24px;
  text-align: center;
  background: var(--brand-surface);
  border-bottom: 1px solid var(--console-line);
}
.avatar-shell {
  display: inline-block;
  padding: 8px;
  border-radius: 50%;
  background: var(--brand-surface);
  box-shadow: none;
}
.profile-name {
  margin-top: 14px;
  font-size: 22px;
  font-weight: 600;
  color: var(--c-ink);
}
.profile-subtitle {
  margin-top: 5px;
  color: var(--c-muted);
  font-size: 13px;
}
.profile-badges {
  margin-top: 14px;
}
.profile-badge {
  display: inline-block;
  margin: 0 4px 6px;
  padding: 2px 8px;
  border-radius: 3px;
  color: var(--brand-muted);
  background: var(--control-surface);
  border: 1px solid var(--console-line);
  font-size: 12px;
  font-weight: 600;
}
.profile-badge.success {
  color: var(--c-good);
  background: var(--c-good-bg);
  border-color: transparent;
}
.profile-metrics {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  margin: 0;
}
.metric-item {
  padding: 16px 10px;
  text-align: center;
}
.metric-value {
  color: var(--brand-text);
  font-weight: 600;
}
.metric-label {
  margin-top: 4px;
  color: var(--brand-muted);
  font-size: 12px;
}
.profile-realname-bar {
  padding: 14px 0;
  display: grid;
  grid-template-columns: 24px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: center;
  border-top: 1px solid var(--console-line);
}
.realname-bar-icon {
  width: 24px;
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--brand-text);
}
.realname-bar-icon .svg-icon {
  width: 18px;
  height: 18px;
}
.realname-bar-body {
  min-width: 0;
}
.realname-bar-label {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.realname-bar-value {
  margin-top: 2px;
  color: var(--c-ink);
  font-size: 16px;
  font-weight: 600;
}
.realname-bar-meta {
  margin-top: 2px;
  color: var(--brand-muted);
  font-size: 12px;
  overflow-wrap: anywhere;
}
.profile-realname-bar.status-passed {
  border-color: var(--c-line);
}
.profile-realname-bar.status-passed .realname-bar-icon {
  color: var(--c-good);
}
.profile-realname-bar.status-rejected {
  border-color: var(--c-line);
}
.profile-realname-bar.status-rejected .realname-bar-icon {
  color: var(--c-bad);
}
.profile-info-list {
  border-top: 1px solid var(--console-line);
}
.profile-info-row {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 0;
  border-bottom: 1px solid var(--console-line);
}
.info-label {
  flex: 0 0 auto;
  color: var(--c-muted);
  font-weight: 600;
}
.info-label .svg-icon {
  margin-right: 8px;
  color: var(--c-muted);
}
.info-value {
  min-width: 0;
  color: var(--c-ink);
  text-align: right;
  overflow-wrap: anywhere;
}
.editor-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding-bottom: 18px;
  border-bottom: 1px solid var(--console-line);
}
.editor-title {
  color: var(--brand-text);
  font-size: 20px;
  font-weight: 600;
}
.editor-subtitle {
  margin-top: 5px;
  color: var(--brand-muted);
  font-size: 13px;
}
.profile-tabs {
  margin-top: 14px;
}
@media (max-width: 900px) {
  .profile-layout {
    grid-template-columns: 1fr;
  }
}
@media (max-width: 480px) {
  .profile-realname-bar {
    grid-template-columns: 24px minmax(0, 1fr);
  }
  .profile-realname-bar .el-button {
    grid-column: 1 / -1;
    width: 100%;
  }
}
</style>
