<template>
  <div class="payment-return-page">
    <div class="payment-return-shell">
      <div class="payment-return-card" :class="'is-' + pageTone">
        <div class="payment-return-orb">
          <i :class="pageIcon" />
        </div>
        <div class="payment-return-kicker">支付结果</div>
        <h1>{{ pageTitle }}</h1>
        <p>{{ pageDesc }}</p>

        <div class="payment-return-info">
          <div>
            <span>平台订单号</span>
            <strong>{{ orderNo || '-' }}</strong>
          </div>
          <div>
            <span>支付方式</span>
            <strong>{{ paymentTypeText }}</strong>
          </div>
          <div v-if="order">
            <span>充值金额</span>
            <strong>￥{{ formatMoney(order.amount) }}</strong>
          </div>
          <div v-if="order">
            <span>到账积分</span>
            <strong>{{ formatPointValue(order.points) }}</strong>
          </div>
        </div>

        <el-alert
          v-if="!hasToken"
          class="payment-return-alert"
          title="支付平台已返回结果。请回到原浏览器或登录控制台查看积分余额。"
          type="info"
          :closable="false"
          show-icon
        />
        <el-alert
          v-else-if="loadError"
          class="payment-return-alert"
          :title="loadError"
          type="warning"
          :closable="false"
          show-icon
        />

        <div class="payment-return-actions">
          <el-button type="primary" icon="el-icon-s-home" @click="goConsole">前往控制台</el-button>
          <el-button v-if="hasToken" plain icon="el-icon-refresh" :loading="loading" @click="refreshOrder">刷新结果</el-button>
          <el-button v-if="hasToken && !isRestrictedRole" plain icon="el-icon-document" @click="goLedger">查看流水</el-button>
          <el-button v-else-if="hasToken && isRestrictedRole" plain icon="el-icon-wallet" @click="goPoints">购买积分</el-button>
          <el-button v-else plain icon="el-icon-user" @click="goLogin">登录查看</el-button>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { getPaymentOrder } from '@/api/dnsr1/payment'
import { getToken } from '@/utils/auth'
import { formatAmount, formatPoints } from '@/utils/dnsr1Format'

export default {
  name: 'Dnsr1PaymentReturn',
  data() {
    return {
      order: null,
      loading: false,
      loadError: '',
      pollTimer: null,
      pollTimes: 0
    }
  },
  computed: {
    hasToken() {
      return !!getToken()
    },
    orderNo() {
      return this.$route.query.out_trade_no || this.$route.query.orderNo || ''
    },
    tradeStatus() {
      return String(this.$route.query.trade_status || '').toUpperCase()
    },
    returnStatus() {
      return String(this.$route.query.status || '').toLowerCase()
    },
    paymentTypeText() {
      const type = String(this.$route.query.type || (this.order && this.order.paymentType) || '').toLowerCase()
      const map = { alipay: '支付宝', wxpay: '微信支付', qqpay: 'QQ钱包' }
      return map[type] || (type ? type : '-')
    },
    paid() {
      return (this.order && Number(this.order.status) === 1)
        || this.returnStatus === 'success'
        || this.tradeStatus === 'TRADE_SUCCESS'
        || this.tradeStatus === 'TRADE_FINISHED'
    },
    pageTone() {
      if (this.paid) return 'success'
      if (this.returnStatus === 'fail') return 'warning'
      return 'pending'
    },
    pageIcon() {
      if (this.paid) return 'el-icon-check'
      if (this.returnStatus === 'fail') return 'el-icon-warning-outline'
      return 'el-icon-loading'
    },
    pageTitle() {
      if (this.paid) return '支付已完成'
      if (this.returnStatus === 'fail') return '支付结果待确认'
      return '正在确认支付结果'
    },
    pageDesc() {
      if (this.paid && this.hasToken && this.isRestrictedRole) return '订单已回到平台处理，积分到账后可继续创建或续费解析。'
      if (this.paid && this.hasToken) return '订单已回到平台处理，积分到账后可在控制台查看余额和流水。'
      if (this.paid) return '支付平台已返回成功状态，登录后可查看积分余额和充值流水。'
      if (this.returnStatus === 'fail') return this.$route.query.message || '平台暂未确认订单，若已扣款请稍后刷新或联系管理员补单。'
      return '支付平台通知可能会有几秒延迟，请稍后刷新结果。'
    },
    isRestrictedRole() {
      const roles = this.$store.getters.roles || []
      return Array.isArray(roles) && roles.indexOf('restricted') !== -1
    }
  },
  created() {
    this.refreshOrder()
    this.startPolling()
  },
  beforeDestroy() {
    this.clearPolling()
  },
  methods: {
    refreshOrder() {
      if (!this.hasToken || !this.orderNo) return
      this.loading = true
      this.loadError = ''
      getPaymentOrder(this.orderNo, { hideErrorMessage: true }).then(response => {
        this.order = response.data || null
        if (this.order && Number(this.order.status) === 1) {
          this.clearPolling()
        }
      }).catch(() => {
        this.loadError = '暂时无法读取订单详情，请稍后刷新。'
      }).finally(() => {
        this.loading = false
      })
    },
    startPolling() {
      if (!this.hasToken || !this.orderNo || this.paid) return
      this.pollTimer = setInterval(() => {
        this.pollTimes += 1
        if (this.pollTimes > 6 || this.paid) {
          this.clearPolling()
          return
        }
        this.refreshOrder()
      }, 3000)
    },
    clearPolling() {
      if (this.pollTimer) {
        clearInterval(this.pollTimer)
        this.pollTimer = null
      }
    },
    goConsole() {
      this.$router.push(this.hasToken ? (this.isRestrictedRole ? '/account/records/list' : '/index') : '/login')
    },
    goLedger() {
      this.$router.push(this.isRestrictedRole ? '/account/points' : '/account/usage-records')
    },
    goPoints() {
      this.$router.push('/account/points')
    },
    goLogin() {
      this.$router.push({ path: '/login', query: { redirect: '/account/points' } })
    },
    formatMoney(value) {
      return formatAmount(value || 0)
    },
    formatPointValue(value) {
      return formatPoints(value || 0) + ' 积分'
    }
  }
}
</script>

<style scoped>
.payment-return-page {
  min-height: 100vh;
  padding: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--control-surface);
  color: var(--brand-text);
}

.payment-return-shell {
  width: 100%;
  max-width: 620px;
}

.payment-return-card {
  position: relative;
  overflow: hidden;
  padding: 42px;
  border: 1px solid rgba(205, 209, 214, .78);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}

.payment-return-card > * {
  position: relative;
  z-index: 1;
}

.payment-return-orb {
  width: 66px;
  height: 66px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: 20px;
  font-size: 34px;
  color: var(--console-on-solid);
  background: var(--console-solid);
  box-shadow: none;
}

.payment-return-card.is-success .payment-return-orb {
  background: var(--console-solid);
}

.payment-return-card.is-warning .payment-return-orb {
  background: #b45309;
  color: #fff;
}

.payment-return-kicker {
  color: var(--brand-text);
  font-size: 15px;
  font-weight: 600;
  margin-bottom: 8px;
}

.payment-return-card h1 {
  margin: 0;
  font-size: 36px;
  line-height: 1.2;
  letter-spacing: 0;
}

.payment-return-card p {
  margin: 14px 0 0;
  color: var(--brand-muted);
  font-size: 16px;
  line-height: 1.8;
}

.payment-return-info {
  margin-top: 26px;
  padding: 18px 20px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--control-surface);
}

.payment-return-info div {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 11px 0;
  border-bottom: 1px solid var(--console-line);
}

.payment-return-info div:last-child {
  border-bottom: 0;
}

.payment-return-info span {
  color: var(--brand-muted);
  font-weight: 600;
}

.payment-return-info strong {
  max-width: 68%;
  text-align: right;
  overflow-wrap: anywhere;
  font-size: 17px;
}

.payment-return-alert {
  margin-top: 18px;
}

.payment-return-actions {
  margin-top: 26px;
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
}

.payment-return-actions ::v-deep .el-button {
  border-radius: 4px;
  min-width: 118px;
  font-weight: 600;
}

.payment-return-actions ::v-deep .el-button--primary {
  border-color: transparent;
  background: var(--console-solid);
  box-shadow: none;
}

@media (max-width: 640px) {
  .payment-return-page {
    padding: 16px;
    align-items: flex-start;
  }

  .payment-return-card {
    padding: 28px 20px;
    border-radius: 6px;
  }

  .payment-return-card h1 {
    font-size: 30px;
  }

  .payment-return-info {
    padding: 12px 14px;
  }

  .payment-return-info div {
    align-items: flex-start;
    flex-direction: column;
    gap: 4px;
  }

  .payment-return-info strong {
    max-width: 100%;
    text-align: left;
  }

  .payment-return-actions {
    flex-direction: column;
  }

  .payment-return-actions ::v-deep .el-button {
    width: 100%;
    margin-left: 0;
  }
}
</style>
