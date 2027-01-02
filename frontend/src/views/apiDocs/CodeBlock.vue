<template>
  <div class="code">
    <pre><code>{{ text }}</code></pre>
    <button v-clipboard:copy="text" v-clipboard:success="copied" type="button">{{ done ? '已复制' : '复制' }}</button>
  </div>
</template>

<script>
export default {
  name: 'CodeBlock',
  props: { text: { type: String, required: true } },
  data: () => ({ done: false }),
  beforeDestroy() { clearTimeout(this.timer) },
  methods: {
    copied() {
      this.done = true
      clearTimeout(this.timer)
      this.timer = setTimeout(() => { this.done = false }, 1600)
    }
  }
}
</script>

<style scoped>
.code { position: relative; margin-top: 10px; border-radius: var(--r-sm); background: var(--c-raised); }
pre { margin: 0; padding: 14px 84px 14px 18px; overflow-x: auto; }
code { font: 14px/1.7 Consolas, Menlo, "SFMono-Regular", "Liberation Mono", monospace; }
button { position: absolute; top: 9px; right: 9px; padding: 3px 11px; border: 0; border-radius: 6px; background: var(--c-panel); color: var(--c-ink); font: inherit; font-size: 13px; cursor: pointer; }
button:hover { background: var(--c-hover); }
button:focus-visible { outline: 2px solid var(--c-ink); outline-offset: 2px; }
@media (max-width: 860px) {
  pre { padding: 12px 14px 8px; }
  button { position: static; display: block; margin: 0 0 0 14px; }
  .code { padding-bottom: 12px; }
}
</style>
