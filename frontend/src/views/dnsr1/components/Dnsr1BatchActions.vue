<template>
  <div class="dnsr1-batch-actions">
    <el-dropdown
      trigger="click"
      :disabled="disabled || !actions.length"
      @command="handleCommand"
    >
      <el-button
        icon="el-icon-s-operation"
        size="small"
        :disabled="disabled || !actions.length"
      >
        批量操作
        <span v-if="selectedCount" class="selected-count">{{ selectedCount }}</span>
        <i class="el-icon-arrow-down el-icon--right" />
      </el-button>
      <el-dropdown-menu slot="dropdown">
        <el-dropdown-item
          v-for="action in actions"
          :key="action.command"
          :command="action.command"
          :icon="action.icon"
          :disabled="action.disabled"
          :divided="action.divided"
          v-hasPermi="action.permission ? [action.permission] : ['*:*:*']"
        >
          {{ action.label }}
        </el-dropdown-item>
      </el-dropdown-menu>
    </el-dropdown>
    <span v-if="hint" class="batch-hint">{{ hint }}</span>
  </div>
</template>

<script>
export default {
  name: 'Dnsr1BatchActions',
  props: {
    selectedCount: { type: Number, default: 0 },
    actions: { type: Array, default: () => [] },
    disabled: { type: Boolean, default: false }
  },
  computed: {
    hint() {
      return this.selectedCount ? '已选择 ' + this.selectedCount + ' 项' : '先勾选列表项'
    }
  },
  methods: {
    handleCommand(command) {
      const action = this.actions.find(item => item.command === command)
      if (action && action.disabled) {
        return
      }
      this.$emit('command', command)
    }
  }
}
</script>

<style scoped>
.dnsr1-batch-actions {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  vertical-align: middle;
}

.selected-count {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 20px;
  margin-left: 6px;
  padding: 0 6px;
  color: var(--brand-text);
  font-size: 12px;
  line-height: 20px;
  background: var(--brand-primary-soft);
  border-radius: var(--r-md);
}

.batch-hint {
  color: var(--brand-muted);
  font-size: 12px;
}

</style>
