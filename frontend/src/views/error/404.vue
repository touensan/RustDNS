<template>
  <div class="dnsr1-not-found">
    <main class="not-found-panel">
      <div class="not-found-mark">
        <span>{{ code }}</span>
      </div>
      <section class="not-found-copy">
        <div class="not-found-kicker">{{ kicker }}</div>
        <h1>{{ title }}</h1>
        <p>{{ text }}</p>
        <div v-if="code === '404'" class="not-found-path">{{ $route.fullPath || '/' }}</div>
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
  props: {
    code: { type: String, default: '404' },
    kicker: { type: String, default: '页面不存在' },
    title: { type: String, default: '没有找到这个页面' },
    text: { type: String, default: '当前地址暂时无法访问，可能是链接写错了，或者页面已经移走。' }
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
  background: var(--c-canvas);
  color: var(--c-ink);
}

.not-found-panel {
  width: 100%;
  max-width: 920px;
  display: grid;
  grid-template-columns: 260px minmax(0, 1fr);
  gap: 34px;
  align-items: center;
  padding: 42px;
  border-radius: var(--r-lg);
  background: var(--c-panel);
  box-shadow: var(--c-lift);
}

.not-found-mark {
  min-height: 210px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--r-md);
  background: var(--c-sun);
}

.not-found-mark span {
  font-size: 62px;
  font-weight: 600;
  letter-spacing: 0;
  color: var(--c-ink);
}

.not-found-copy {
  min-width: 0;
}

.not-found-kicker {
  margin-bottom: 10px;
  color: var(--c-muted);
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
  color: var(--c-muted);
  font-size: 15px;
  line-height: 1.8;
}

.not-found-path {
  margin-top: 18px;
  padding: 12px 14px;
  border-radius: var(--r-sm);
  background: var(--c-raised);
  color: var(--c-muted);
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
  border-radius: var(--r-sm);
  font-weight: 600;
  text-decoration: none;
}

.not-found-primary {
  color: var(--c-on-solid);
  background: var(--c-solid);
}

.not-found-secondary {
  color: var(--c-ink);
  border: 1px solid var(--c-line-strong);
  background: var(--c-panel);
}

@media (max-width: 760px) {
  .dnsr1-not-found {
    align-items: stretch;
    padding: 18px;
  }

  .not-found-panel {
    grid-template-columns: 1fr;
    gap: 20px;
    align-content: start;
    padding: 24px;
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
