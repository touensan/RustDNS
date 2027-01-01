<template>
  <div class="shortcut-strip">
    <button v-for="item in items" :key="item.path || item.tab" type="button" @click="$emit('select', item)">
      <i class="tile" aria-hidden="true">
        <svg viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path :d="paths[item.tab || item.icon] || paths.domains" />
        </svg>
      </i>
      <span>{{ item.title }}</span>
      <small>{{ item.desc }}</small>
    </button>
  </div>
</template>

<script>
const domains = 'M27 17a12 12 0 1 1-24 0 12 12 0 0 1 24 0M3 17h24M15 5c-7 6-7 18 0 24 7-6 7-18 0-24'
const records = 'M12 4h7v7h-7zM4 22h7v7H4zM20 22h7v7h-7zM15.5 11v6M7.5 22v-5h16v5'
const ledger = 'M6 4h20v25l-5-3-5 3-5-3-5 3zM11 11h10M11 16h10M11 21h5'
export default {
  name: 'ConsoleShortcuts',
  props: { items: { type: Array, required: true } },
  data() {
    return { paths: {
      domains, records, ledger,
      'el-icon-menu': domains, 'el-icon-connection': records, 'el-icon-s-order': ledger,
      'el-icon-user': 'M16 11a5 5 0 1 1-10 0 5 5 0 0 1 10 0M2 28v-2a8 7 0 0 1 18 0v2M21 7a5 5 0 0 1 0 9M24 20q6 2 5 8',
      'el-icon-setting': 'M4 8h6m6 0h12M4 17h14m6 0h4M4 26h3m6 0h15M16 8a3 3 0 1 1-6 0 3 3 0 1 1 6 0M24 17a3 3 0 1 1-6 0 3 3 0 1 1 6 0M13 26a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
      'el-icon-monitor': 'M3 6h26v17H3zM16 23v5M10 28h12M7 15h5l3-5 3 9 2-4h5',
      'el-icon-document': ledger,
      realname: 'M16 3 5 8v8q0 8 11 14 11-6 11-14V8zM11 16l4 4 7-8',
      recharge: 'M4 11V9q0-3 3-3h16v5M4 10h23v17H7q-3 0-3-3zM27 15h-7a4 4 0 0 0 0 8h7M20 19h1',
      message: 'M3 7h26v19H3zM3 8l13 10L29 8',
      rewards: 'M3 11h26v6H3zM5 17v12h22V17M16 11v18M16 11C1 11 8-5 16 11 24-5 31 11 16 11'
    } }
  }
}
</script>

<style scoped>
.shortcut-strip { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); grid-gap: 16px; }
.shortcut-strip button {
  /* Older browsers ignore grid on <button>, so the icon is positioned instead. */
  position: relative; min-width: 0; min-height: 84px; padding: 18px 76px 18px 20px; border: 0; border-radius: var(--r-lg); background: var(--c-panel); box-shadow: var(--c-lift); color: var(--c-ink); font: inherit; text-align: left; cursor: pointer;
}
.shortcut-strip button:hover .tile { background: var(--c-mark); color: #22242a; }
.tile { position: absolute; top: 50%; right: 18px; width: 44px; height: 44px; margin-top: -22px; padding: 11px; border-radius: 14px; background: var(--c-tint); transition: background-color .12s; }
.tile svg { display: block; width: 22px; height: 22px; }
span, small { display: block; }
span { font-size: 16px; font-weight: 600; line-height: 1.5; }
small { color: var(--c-muted); font-size: 13px; line-height: 1.5; }
@media (max-width: 767px) {
  .shortcut-strip { grid-template-columns: repeat(2, minmax(0, 1fr)); grid-gap: 12px; }
  .shortcut-strip button { display: flex; flex-direction: column; align-items: stretch; justify-content: flex-start; min-height: 0; padding: 16px; }
  .tile { top: 16px; right: 16px; width: 38px; height: 38px; margin: 0; padding: 9px; border-radius: 12px; }
  .tile svg { width: 20px; height: 20px; }
  span { padding-right: 42px; line-height: 38px; }
  small { margin-top: 4px; }
}
</style>
