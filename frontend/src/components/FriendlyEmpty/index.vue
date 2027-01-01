<template>
  <div class="dnsr1-friendly-empty" role="status" aria-live="polite">
    <strong>{{ title }}</strong>
    <p>{{ description }}</p>
    <div v-if="$slots.default" class="dnsr1-friendly-empty__actions">
      <slot />
    </div>
  </div>
</template>

<script>
export default {
  name: 'FriendlyEmpty',
  props: {
    title: {
      type: String,
      default: '当前没有数据'
    },
    description: {
      type: String,
      default: '请调整筛选条件或刷新列表。'
    },
    icon: {
      type: String,
      default: 'el-icon-folder-opened'
    }
  }
}
</script>

<style scoped>
.dnsr1-friendly-empty {
  width: min(460px, calc(100vw - 64px));
  max-width: 100%;
  box-sizing: border-box;
  margin: 0 auto;
  padding: 28px 18px 22px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: var(--brand-muted);
  text-align: center;
}


.dnsr1-friendly-empty strong {
  color: var(--brand-text);
  font-size: 15px;
  font-weight: 600;
  line-height: 1.4;
}

.dnsr1-friendly-empty p {
  max-width: 400px;
  margin: 7px 0 0;
  color: var(--brand-muted);
  font-size: 14px;
  line-height: 1.7;
}

.dnsr1-friendly-empty__actions {
  margin-top: 14px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.dnsr1-friendly-empty__actions ::v-deep .el-button + .el-button {
  margin-left: 0;
}

@media (max-width: 768px) {
  .dnsr1-friendly-empty {
    width: calc(100vw - 44px);

    padding: 22px 12px 18px;
  }

}
</style>
