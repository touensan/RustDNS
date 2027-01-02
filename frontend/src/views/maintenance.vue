<template>
  <div class="maintenance-page">
    <main class="maintenance-panel">
      <div class="status-mark" :class="{ recovered: recovered }">
        <i :class="recovered ? 'el-icon-circle-check' : 'el-icon-warning-outline'" />
      </div>
      <div class="status-copy">
        <p class="eyebrow">服务状态</p>
        <h1>{{ statusTitle }}</h1>
        <p class="message">{{ statusMessage }}</p>
      </div>

      <div class="progress-block">
        <div class="progress-head">
          <span>维护进度</span>
          <strong>{{ progress }}%</strong>
        </div>
        <el-progress :percentage="progress" :stroke-width="12" :show-text="false" color="var(--c-mark)" define-back-color="var(--c-line)" />
      </div>

      <div class="time-grid">
        <div>
          <span>开始时间</span>
          <strong>{{ status.startTime || '-' }}</strong>
        </div>
        <div>
          <span>预计恢复</span>
          <strong>{{ status.endTime || '请稍后刷新' }}</strong>
        </div>
      </div>

      <div v-if="apiUnavailable" class="quiet-note">
        当前维护期间接口可能正在重启，页面已隐藏后台错误详情。
      </div>
      <div v-else-if="!status.enabled" class="quiet-note">
        维护已结束，{{ redirectCountdown }} 秒后自动进入{{ hasToken ? '用户后台' : '登录页' }}。
      </div>

      <div class="actions">
        <el-button icon="el-icon-refresh" :loading="loading" @click="loadStatus">刷新状态</el-button>
        <el-button v-if="!status.enabled" type="primary" icon="el-icon-s-home" @click="goUserEntry">{{ hasToken ? '进入用户后台' : '返回登录' }}</el-button>
        <el-button v-else type="primary" icon="el-icon-key" @click="adminLogin">管理员登录</el-button>
      </div>
    </main>
  </div>
</template>

<script>
import { getPublicPortal } from '@/api/dnsr1/portal'
import { getToken } from '@/utils/auth'

export default {
  name: 'Maintenance',
  data() {
    return {
      loading: false,
      apiUnavailable: false,
      timer: null,
      recoveryTimer: null,
      redirectCountdown: 0,
      defaultStatus: {
        enabled: true,
        title: '系统维护中',
        message: '平台正在进行计划维护，维护期间暂时无法登录或办理业务。',
        startTime: '',
        endTime: '',
        progress: 0
      },
      status: {}
    }
  },
  computed: {
    hasToken() {
      return !!getToken()
    },
    recovered() {
      return !this.apiUnavailable && this.status && this.status.enabled === false
    },
    statusTitle() {
      return this.recovered ? '维护已结束' : (this.status.title || this.defaultStatus.title)
    },
    statusMessage() {
      return this.recovered ? '平台已经恢复访问，可以继续使用。' : (this.status.message || this.defaultStatus.message)
    },
    progress() {
      if (this.recovered) return 100
      const value = Number(this.status.progress)
      if (!Number.isFinite(value)) return 0
      return Math.max(0, Math.min(100, Math.round(value)))
    }
  },
  created() {
    this.status = { ...this.defaultStatus }
    this.loadStatus()
    this.timer = setInterval(this.loadStatus, 60000)
  },
  beforeDestroy() {
    if (this.timer) {
      clearInterval(this.timer)
      this.timer = null
    }
    this.clearRecoveryTimer()
  },
  methods: {
    loadStatus() {
      this.loading = true
      getPublicPortal({ hideErrorMessage: true, timeout: 5000 }).then(response => {
        const maintenance = (response.data || {}).maintenance || {}
        this.status = { ...this.defaultStatus, ...maintenance }
        this.apiUnavailable = false
        if (this.status.enabled === false) {
          this.startRecoveryRedirect()
        } else {
          this.clearRecoveryTimer()
        }
      }).catch(() => {
        this.status = {
          ...this.defaultStatus,
          message: '平台正在进行升级维护，部分接口正在重启，请稍后刷新。'
        }
        this.apiUnavailable = true
        this.clearRecoveryTimer()
      }).finally(() => {
        this.loading = false
      })
    },
    startRecoveryRedirect() {
      if (this.recoveryTimer) return
      this.redirectCountdown = 5
      this.recoveryTimer = setInterval(() => {
        this.redirectCountdown -= 1
        if (this.redirectCountdown <= 0) {
          this.clearRecoveryTimer()
          this.goUserEntry()
        }
      }, 1000)
    },
    clearRecoveryTimer() {
      if (this.recoveryTimer) {
        clearInterval(this.recoveryTimer)
        this.recoveryTimer = null
      }
    },
    goUserEntry() {
      this.$router.replace(this.hasToken ? '/index' : '/login')
    },
    adminLogin() {
      this.$router.push('/login?admin=1')
    }
  }
}
</script>

<style scoped>
.maintenance-page {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 28px;
  background: var(--c-canvas);
  color: var(--c-ink);
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", "Helvetica Neue", "PingFang SC", "Microsoft YaHei", Arial, sans-serif;
}
.maintenance-panel {
  width: 100%;
  max-width: 620px;
  padding: 34px;
  border-radius: var(--r-lg);
  background: var(--c-panel);
  box-shadow: var(--c-lift);
}
.status-mark {
  width: 54px;
  height: 54px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--r-md);
  color: var(--c-ink);
  background: var(--c-tint);
  font-size: 28px;
}
.status-mark.recovered {
  color: var(--c-good);
  background: var(--c-good-bg);
}
.status-copy {
  margin-top: 20px;
}
.eyebrow {
  margin: 0 0 8px;
  color: var(--c-muted);
  font-size: 13px;
  font-weight: 600;
}
h1 {
  margin: 0;
  font-size: 32px;
  line-height: 40px;
  font-weight: 700;
  letter-spacing: 0;
}
.message {
  margin: 14px 0 0;
  color: var(--c-muted);
  font-size: 16px;
  line-height: 26px;
}
.progress-block {
  margin-top: 28px;
}
.progress-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 10px;
  color: var(--c-ink);
  font-weight: 800;
}
.actions .el-button--default {
  border-color: var(--c-line-strong);
  background: none;
  color: var(--c-ink);
}
.time-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
  margin-top: 22px;
}
.time-grid > div {
  padding: 14px;
  border-radius: var(--r-md);
  background: var(--c-raised);
}
.time-grid span {
  display: block;
  color: var(--c-muted);
  font-size: 13px;
  font-weight: 700;
}
.time-grid strong {
  display: block;
  margin-top: 6px;
  color: var(--c-ink);
  font-size: 15px;
  line-height: 22px;
  overflow-wrap: anywhere;
}
.quiet-note {
  margin-top: 18px;
  padding: 11px 13px;
  border-radius: var(--r-md);
  color: var(--c-muted);
  background: var(--c-raised);
  line-height: 22px;
}
.actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 24px;
}
@media (max-width: 640px) {
  .maintenance-page {
    padding: 18px;
    align-items: stretch;
  }
  .maintenance-panel {
    padding: 24px;
  }
  h1 {
    font-size: 26px;
    line-height: 34px;
  }
  .time-grid,
  .actions {
    grid-template-columns: 1fr;
    display: block;
  }
  .time-grid > div + div {
    margin-top: 10px;
  }
  .actions .el-button {
    width: 100%;
    margin: 0 0 10px 0;
  }
}
</style>
