<template>
  <div class="dnsr1-not-found">
    <main class="not-found-panel">
      <div class="not-found-mark">
        <span>404</span>
      </div>
      <section class="not-found-copy">
        <div class="not-found-kicker">页面不存在</div>
        <h1>{{ message }}</h1>
        <p>当前地址暂时无法访问，可能是链接写错了，或者页面已经移走。</p>
        <div class="not-found-path">{{ currentPath }}</div>
        <div class="not-found-actions">
          <router-link class="not-found-primary" to="/index">前往控制台</router-link>
          <router-link class="not-found-secondary" to="/">返回首页</router-link>
        </div>
      </section>
    </main>
  </div>
</template>

<script>
export default {
  name: 'Page404',
  computed: {
    message() {
      return '没有找到这个页面'
    },
    currentPath() {
      return this.$route.fullPath || '/'
    }
  }
}
</script>

<style lang="scss" scoped>
.dnsr1-not-found {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 28px;
  background: #f2f3f5;
  color: #172033;
}

.not-found-panel {
  width: 100%;
  max-width: 920px;
  display: grid;
  grid-template-columns: 260px minmax(0, 1fr);
  gap: 34px;
  align-items: center;
  padding: 42px;
  border: 1px solid #e0e3e7;
  border-radius: 8px;
  background: #fff;
}

.not-found-mark {
  min-height: 210px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  background: #f2f3f5;
}

.not-found-mark span {
  font-size: 62px;
  font-weight: 600;
  letter-spacing: 0;
  color: var(--brand-primary);
}

.not-found-copy {
  min-width: 0;
}

.not-found-kicker {
  margin-bottom: 10px;
  color: var(--brand-primary-deep);
  font-size: 14px;
  font-weight: 600;
}

.not-found-copy h1 {
  margin: 0;
  font-size: 36px;
  line-height: 1.25;
  font-weight: 600;
  letter-spacing: 0;
}

.not-found-copy p {
  margin: 14px 0 0;
  max-width: 560px;
  color: #65748a;
  font-size: 15px;
  line-height: 1.8;
}

.not-found-path {
  margin-top: 18px;
  padding: 12px 14px;
  border: 1px solid rgba(230, 232, 235, 0.92);
  border-radius: 4px;
  background: rgba(246, 247, 248, 0.84);
  color: #6f7d91;
  font-size: 13px;
  line-height: 1.6;
  word-break: break-all;
}

.not-found-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  margin-top: 24px;
}

.not-found-primary,
.not-found-secondary {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 118px;
  height: 42px;
  padding: 0 18px;
  border-radius: 4px;
  font-weight: 600;
  text-decoration: none;
}

.not-found-primary {
  color: #fff;
  background: #252a31;
}

.not-found-secondary {
  color: #292d33;
  border: 1px solid rgba(205, 209, 214, 0.96);
  background: rgba(255, 255, 255, 0.74);
}

@media (max-width: 760px) {
  .dnsr1-not-found {
    align-items: stretch;
    padding: 18px;
  }

  .not-found-panel {
    grid-template-columns: 1fr;
    gap: 20px;
    padding: 24px;
    border-radius: 8px;
  }

  .not-found-mark {
    min-height: 138px;
  }

  .not-found-mark span {
    font-size: 48px;
  }

  .not-found-copy h1 {
    font-size: 28px;
  }

  .not-found-actions {
    display: grid;
    grid-template-columns: 1fr;
  }
}
</style>
