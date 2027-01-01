<template>
  <div class="app-container dnsr1-crud">
    <el-form ref="queryForm" :model="queryParams" size="small" :inline="true" v-show="showSearch" label-width="88px">
      <el-form-item v-for="field in queryFields" v-show="!field.advanced || moreFilters" :key="field.prop" :label="field.label" :prop="field.prop">
        <el-select
          v-if="field.type === 'select'"
          v-model="queryParams[field.prop]"
          :placeholder="field.placeholder || '请选择' + field.label"
          clearable
          :style="{ width: field.width || '220px' }"
          @keyup.enter.native="handleQuery"
        >
          <el-option v-for="item in field.options || []" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
        <el-input
          v-else
          v-model="queryParams[field.prop]"
          :placeholder="field.placeholder || '请输入' + field.label"
          clearable
          :style="{ width: field.width || '220px' }"
          @keyup.enter.native="handleQuery"
        />
      </el-form-item>
      <el-form-item class="filter-buttons">
        <el-button v-if="queryFields.some(f => f.advanced)" type="text" @click="moreFilters = !moreFilters">{{ moreFilters ? '收起筛选' : '更多筛选' }}{{ filteredCount ? ' (' + filteredCount + ')' : '' }}</el-button>
        <el-button type="primary" icon="el-icon-search" size="mini" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" size="mini" @click="resetQuery">重置</el-button>
      </el-form-item>
    </el-form>

    <el-row :gutter="10" class="toolbar-line">
      <el-col v-if="api.add" :span="1.5">
        <el-button
          type="primary"
          icon="el-icon-plus"
          size="small"
          @click="handleAdd"
          v-hasPermi="addPerm"
        >新增</el-button>
      </el-col>
      <el-col v-if="enableSelection" :span="1.5">
        <dnsr1-batch-actions
          :selected-count="ids.length"
          :actions="normalizedBatchActions"
          @command="handleBatchCommand"
        />
      </el-col>
      <el-col :span="1.5">
        <el-button icon="el-icon-refresh" size="small" @click="getList">刷新</el-button>
      </el-col>
      <el-col v-if="canExport" :span="1.5">
        <el-button icon="el-icon-download" size="small" :loading="exporting" @click="handleExport">导出</el-button>
      </el-col>
      <el-col v-if="canImport" :span="1.5">
        <el-button icon="el-icon-upload2" size="small" :loading="importing" @click="triggerImport">导入</el-button>
      </el-col>
      <el-col v-for="action in toolbarActions" :key="action.label" :span="1.5">
        <el-button
          :type="action.type || 'default'"
          :icon="action.icon"
          :loading="Boolean(action.loading)"
          size="small"
          @click="action.handler(publicContext)"
          v-hasPermi="action.permission ? [action.permission] : ['*:*:*']"
        >{{ action.label }}</el-button>
      </el-col>
      <el-col v-if="columns.some(c => c.advanced)" :span="1.5">
        <el-button size="small" icon="el-icon-set-up" @click="moreColumns = !moreColumns">{{ moreColumns ? '精简列' : '详细列' }}</el-button>
      </el-col>
    </el-row>
    <input ref="importInput" class="import-input" type="file" accept=".xlsx,.xls" @change="handleImportChange">

    <div v-if="mobileCards && mobileViewport" v-loading="loading" class="dnsr1-mobile-records">
      <div v-for="row in rows" :key="row[rowKey]" class="dnsr1-mobile-record-card">
        <div v-for="column in displayedColumns" :key="column.prop" class="dnsr1-mobile-record-field">
          <span class="dnsr1-mobile-record-label">{{ column.label }}</span>
          <el-switch
            v-if="column.type === 'switch'"
            :value="row[column.prop]"
            :active-value="column.activeValue === undefined ? 1 : column.activeValue"
            :inactive-value="column.inactiveValue === undefined ? 0 : column.inactiveValue"
            :disabled="Boolean(column.disabled || row.__switchSaving)"
            @change="handleColumnSwitch(column, row, $event)"
          />
          <el-tag v-else-if="column.type === 'tag'" size="mini" :type="optionType(column.options, row[column.prop])">
            {{ optionLabel(column.options, row[column.prop]) }}
          </el-tag>
          <span v-else class="dnsr1-mobile-record-value">{{ mobileCellValue(row, column) }}</span>
        </div>
      </div>
      <friendly-empty
        v-if="!loading && !rows.length"
        :title="pageName + '暂无数据'"
        description="可尝试重置筛选条件，或刷新列表。"
      >
        <el-button size="mini" icon="el-icon-refresh" @click="getList">重新加载</el-button>
        <el-button v-if="api.add" type="primary" size="mini" icon="el-icon-plus" @click="handleAdd" v-hasPermi="addPerm">新增{{ pageName }}</el-button>
      </friendly-empty>
    </div>

    <el-table v-else v-loading="loading" :data="rows" @selection-change="handleSelectionChange">
      <template slot="empty">
        <friendly-empty
          :title="pageName + '暂无数据'"
          description="可尝试重置筛选条件，或刷新列表。"
        >
          <el-button size="mini" icon="el-icon-refresh" @click="getList">重新加载</el-button>
          <el-button v-if="api.add" type="primary" size="mini" icon="el-icon-plus" @click="handleAdd" v-hasPermi="addPerm">新增{{ pageName }}</el-button>
        </friendly-empty>
      </template>
      <el-table-column v-if="enableSelection" type="selection" width="55" align="center" />
      <el-table-column
        v-for="column in displayedColumns"
        :key="column.prop"
        :label="column.label"
        :prop="column.prop"
        :width="column.width"
        :min-width="column.minWidth"
        :align="column.align || 'center'"
        :show-overflow-tooltip="column.overflow !== false"
      >
        <template slot-scope="scope">
          <span v-if="typeof column.formatter === 'function'">{{ column.formatter(scope.row, column, publicContext) }}</span>
          <span v-else-if="column.type === 'time'">{{ parseTime(scope.row[column.prop]) }}</span>
          <el-tag v-else-if="column.type === 'tag'" :type="optionType(column.options, scope.row[column.prop])">
            {{ optionLabel(column.options, scope.row[column.prop]) }}
          </el-tag>
          <el-switch
            v-else-if="column.type === 'switch'"
            :value="scope.row[column.prop]"
            :active-value="column.activeValue === undefined ? 1 : column.activeValue"
            :inactive-value="column.inactiveValue === undefined ? 0 : column.inactiveValue"
            :disabled="Boolean(column.disabled || scope.row.__switchSaving)"
            @change="handleColumnSwitch(column, scope.row, $event)"
          />
          <span v-else-if="column.type === 'points' || column.type === 'money'">{{ formatPoints(scope.row[column.prop]) }}</span>
          <span v-else-if="column.type === 'amount'">{{ formatAmount(scope.row[column.prop]) }}</span>
          <span v-else-if="column.type === 'id'">{{ formatDisplayId(scope.row[column.prop]) }}</span>
          <span v-else-if="column.type === 'bizType'">{{ formatBizType(scope.row[column.prop]) }}</span>
          <span v-else-if="column.type === 'remark'">{{ sanitizeLegacyText(scope.row[column.prop]) }}</span>
          <span v-else-if="column.type === 'status'">{{ dnsr1StatusText(scope.row[column.prop], column.statusKind) }}</span>
          <span v-else-if="column.type === 'secret'">{{ scope.row[column.prop] ? '已填写' : '未填写' }}</span>
          <span v-else>{{ scope.row[column.prop] }}</span>
        </template>
      </el-table-column>
      <el-table-column v-if="hasRowActions" label="操作" fixed="right" align="center" class-name="small-padding fixed-width" width="240">
        <template slot-scope="scope">
          <el-button
            v-if="api.update"
            size="mini"
            type="text"
            icon="el-icon-edit"
            @click="handleUpdate(scope.row)"
            v-hasPermi="editPerm"
          >修改</el-button>
          <el-button class="is-danger-link"
            v-if="api.remove"
            size="mini"
            type="text"
            icon="el-icon-delete"
            @click="handleDelete(scope.row)"
            v-hasPermi="removePerm"
          >删除</el-button>
          <el-button
            v-for="action in rowActions"
            :key="action.label"
            size="mini"
            type="text"
            :icon="action.icon"
            @click="action.handler(scope.row, publicContext)"
            v-hasPermi="action.permission ? [action.permission] : ['*:*:*']"
          >{{ action.label }}</el-button>
        </template>
      </el-table-column>
    </el-table>

    <pagination
      v-show="total > 0"
      :total="total"
      :page.sync="queryParams.pageNum"
      :limit.sync="queryParams.pageSize"
      @pagination="getList"
    />

    <el-dialog :title="title" :visible.sync="open" :width="dialogWidth" append-to-body>
      <el-form ref="form" :model="form" :rules="rules" label-width="110px">
        <div aria-hidden="true" style="position:absolute;left:-9999px;top:-9999px;width:1px;height:1px;overflow:hidden;opacity:0;pointer-events:none;">
          <input type="text" name="dnsr1-crud-guard-user" autocomplete="username">
          <input type="password" name="dnsr1-crud-guard-password" autocomplete="current-password">
        </div>
        <el-row :gutter="16" class="crud-fields">
          <el-col v-for="field in visibleFormFields" v-show="moreFields || !field.advanced" :key="field.prop" :xs="24" :span="field.span || 12">
            <el-form-item :label="field.label" :prop="field.prop">
              <el-select
                v-if="field.type === 'select'"
                v-model="form[field.prop]"
                :placeholder="field.placeholder || '请选择' + field.label"
                clearable
                :disabled="isFieldDisabled(field)"
                :filterable="Boolean(field.filterable || field.allowCreate)"
                :allow-create="Boolean(field.allowCreate)"
                :default-first-option="Boolean(field.allowCreate)"
                style="width: 100%"
                @change="handleFieldChange(field)"
              >
                <el-option v-for="item in field.options || []" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
              <el-input-number
                v-else-if="field.type === 'number'"
                v-model="form[field.prop]"
                :min="field.min === undefined ? 0 : field.min"
                :precision="field.precision"
                :step="field.step || 1"
                controls-position="right"
                :disabled="isFieldDisabled(field)"
                style="width: 100%"
                @change="handleFieldChange(field)"
              />
              <el-date-picker
                v-else-if="field.type === 'datetime'"
                v-model="form[field.prop]"
                type="datetime"
                value-format="yyyy-MM-dd HH:mm:ss"
                placeholder="请选择时间"
                :disabled="isFieldDisabled(field)"
                style="width: 100%"
              />
              <el-date-picker
                v-else-if="field.type === 'date'"
                v-model="form[field.prop]"
                type="date"
                value-format="yyyy-MM-dd"
                placeholder="请选择日期"
                :disabled="isFieldDisabled(field)"
                style="width: 100%"
              />
              <el-switch
                v-else-if="field.type === 'switch'"
                v-model="form[field.prop]"
                :active-value="field.activeValue === undefined ? 1 : field.activeValue"
                :inactive-value="field.inactiveValue === undefined ? 0 : field.inactiveValue"
                :disabled="isFieldDisabled(field)"
                @change="handleFieldChange(field)"
              />
              <el-input
                v-else-if="field.type === 'textarea'"
                v-model="form[field.prop]"
                type="textarea"
                :rows="field.rows || 3"
                :placeholder="field.placeholder || '请输入' + field.label"
                :disabled="isFieldDisabled(field)"
              />
              <el-input
                v-else-if="field.type === 'password'"
                v-model="form[field.prop]"
                :placeholder="field.placeholder || '请输入' + field.label"
                v-autofill="buildAutofillConfig(field)"
                show-password
                :disabled="isFieldDisabled(field)"
              />
              <el-input
                v-else
                v-model="form[field.prop]"
                :placeholder="field.placeholder || '请输入' + field.label"
                :disabled="isFieldDisabled(field)"
              />
              <div v-if="field.tip" class="field-tip">{{ typeof field.tip === 'function' ? field.tip(form) : field.tip }}</div>
            </el-form-item>
          </el-col>
        </el-row>
        <el-button v-if="visibleFormFields.some(f => f.advanced)" type="text" :aria-expanded="String(moreFields)" @click="moreFields = !moreFields">
          {{ moreFields ? '收起高级设置' : '高级设置 · 平台状态、排序和备注' }}
          <i :class="moreFields ? 'el-icon-arrow-up' : 'el-icon-arrow-down'" />
        </el-button>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitForm">确 定</el-button>
        <el-button @click="cancel">取 消</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import Dnsr1BatchActions from './Dnsr1BatchActions'
import { optionLabel, optionType } from './options'
import { formatAmount, formatBizType, formatDisplayId, formatPoints, sanitizeLegacyText } from '@/utils/dnsr1Format'
import { parseTime } from '@/utils/ruoyi'
import { exportRowsToExcel, loadPagedRows, readExcelRows } from '@/utils/dnsr1Excel'
import { dnsr1StatusText } from '@/utils/dnsr1Status'

export default {
  name: 'Dnsr1CrudPage',
  components: { Dnsr1BatchActions },
  props: {
    pageName: { type: String, required: true },
    rowKey: { type: String, default: 'id' },
    api: { type: Object, required: true },
    queryFields: { type: Array, default: () => [] },
    columns: { type: Array, default: () => [] },
    formFields: { type: Array, default: () => [] },
    defaults: { type: Object, default: () => ({}) },
    permissions: { type: Object, default: () => ({}) },
    dialogWidth: { type: String, default: '760px' },
    selection: { type: Boolean, default: true },
    rowActions: { type: Array, default: () => [] },
    batchActions: { type: Array, default: () => [] },
    toolbarActions: { type: Array, default: () => [] },
    mobileCards: { type: Boolean, default: false }
  },
  data() {
    return {
      loading: true,
      exporting: false,
      importing: false,
      showSearch: true,
      moreFilters: false,
      moreFields: false,
      moreColumns: false,
      rows: [],
      selectedRows: [],
      ids: [],
      single: true,
      multiple: true,
      total: 0,
      mobileViewport: false,
      open: false,
      title: '',
      form: {},
      queryParams: {
        pageNum: 1,
        pageSize: 10
      }
    }
  },
  computed: {
    addPerm() {
      return this.permissions.add ? [this.permissions.add] : ['*:*:*']
    },
    editPerm() {
      return this.permissions.edit ? [this.permissions.edit] : ['*:*:*']
    },
    removePerm() {
      return this.permissions.remove ? [this.permissions.remove] : ['*:*:*']
    },
    hasRowActions() {
      return this.api.update || this.api.remove || this.rowActions.length > 0
    },
    defaultBatchActions() {
      const actions = []
      if (this.api.update) {
        actions.push({
          command: 'edit',
          label: '修改选中',
          icon: 'el-icon-edit',
          permission: this.permissions.edit,
          single: true
        })
      }
      if (this.api.remove) {
        actions.push({
          command: 'delete',
          label: '删除选中',
          icon: 'el-icon-delete',
          permission: this.permissions.remove,
          divided: actions.length > 0
        })
      }
      return actions
    },
    resolvedBatchActions() {
      return this.batchActions.length ? this.batchActions : this.defaultBatchActions
    },
    normalizedBatchActions() {
      return this.resolvedBatchActions.map(action => {
        const disabled = Boolean(action.disabled || (action.single ? this.single : this.multiple))
        return Object.assign({}, action, { disabled })
      })
    },
    canExport() {
      return typeof this.api.list === 'function' && this.exportColumns.length > 0
    },
    canImport() {
      return Boolean(this.api.add || this.api.update) && this.importFields.length > 0
    },
    exportColumns() {
      return this.columns.filter(column => column.prop && column.exportable !== false)
    },
    importFields() {
      const fields = this.formFields.filter(field => field.prop && field.importable !== false)
      if (!fields.some(field => field.prop === this.rowKey)) {
        const rowKeyColumn = this.columns.find(column => column.prop === this.rowKey)
        if (rowKeyColumn) {
          fields.unshift({ prop: this.rowKey, label: rowKeyColumn.label, type: rowKeyColumn.type })
        }
      }
      return fields
    },
    enableSelection() {
      return this.selection && this.resolvedBatchActions.length > 0
    },
    publicContext() {
      return {
        refresh: this.getList,
        selectedIds: this.ids,
        selectedRows: this.selectedRows
      }
    },
    filteredCount() {
      return this.queryFields.filter(f => f.advanced && this.queryParams[f.prop] != null && this.queryParams[f.prop] !== '').length
    },
    displayedColumns() {
      return this.columns.filter(c => !c.advanced || this.moreColumns)
    },
    visibleFormFields() {
      return this.formFields.filter(field => this.isFieldVisible(field))
    },
    rules() {
      const rules = {}
      this.formFields.forEach(field => {
        if (field.required) {
          rules[field.prop] = [{ required: true, message: field.label + '不能为空', trigger: field.type === 'select' ? 'change' : 'blur' }]
        }
      })
      return rules
    }
  },
  created() {
    this.getList()
  },
  mounted() {
    this.syncMobileViewport()
    window.addEventListener('resize', this.syncMobileViewport)
  },
  beforeDestroy() {
    window.removeEventListener('resize', this.syncMobileViewport)
  },
  methods: {
    optionLabel,
    optionType,
    formatAmount,
    formatBizType,
    formatDisplayId,
    formatPoints,
    parseTime,
    sanitizeLegacyText,
    dnsr1StatusText,
    syncMobileViewport() {
      this.mobileViewport = window.innerWidth <= 768
    },
    mobileCellValue(row, column) {
      if (typeof column.formatter === 'function') return column.formatter(row, column, this.publicContext)
      const value = row[column.prop]
      if (column.type === 'time') return this.parseTime(value)
      if (column.type === 'points' || column.type === 'money') return this.formatPoints(value)
      if (column.type === 'amount') return this.formatAmount(value)
      if (column.type === 'id') return this.formatDisplayId(value)
      if (column.type === 'bizType') return this.formatBizType(value)
      if (column.type === 'remark') return this.sanitizeLegacyText(value)
      if (column.type === 'status') return this.dnsr1StatusText(value, column.statusKind)
      if (column.type === 'secret') return value ? '已填写' : '未填写'
      return value === undefined || value === null || value === '' ? '-' : value
    },
    handleColumnSwitch(column, row, value) {
      if (typeof column.onChange !== 'function') return
      this.$set(row, '__switchSaving', true)
      Promise.resolve(column.onChange(row, value, this.publicContext)).catch(() => {
        this.$set(row, column.prop, value === (column.activeValue === undefined ? 1 : column.activeValue)
          ? (column.inactiveValue === undefined ? 0 : column.inactiveValue)
          : (column.activeValue === undefined ? 1 : column.activeValue))
      }).finally(() => {
        this.$set(row, '__switchSaving', false)
      })
    },
    buildAutofillConfig(field, autocomplete = 'new-password', ignore = true) {
      const prop = String(field && field.prop ? field.prop : 'field').toLowerCase().replace(/[^a-z0-9]+/g, '-')
      return {
        name: `dnsr1-crud-${prop || 'field'}`,
        autocomplete,
        ignore
      }
    },
    getList() {
      this.loading = true
      this.api.list(this.queryParams).then(response => {
        this.rows = response.rows || response.data || []
        this.total = response.total || this.rows.length
        this.selectedRows = []
        this.ids = []
        this.single = true
        this.multiple = true
        this.loading = false
      }).catch(() => {
        this.loading = false
      })
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.resetForm('queryForm')
      this.handleQuery()
    },
    reset() {
      this.moreFields = false;
      this.form = Object.assign({}, this.defaults)
      this.resetForm('form')
    },
    handleSelectionChange(selection) {
      this.selectedRows = selection
      this.ids = selection.map(item => item[this.rowKey])
      this.single = selection.length !== 1
      this.multiple = !selection.length
    },
    handleAdd() {
      this.reset()
      this.open = true
      this.title = '新增' + this.pageName
    },
    handleUpdate(row) {
      this.reset()
      const current = row || this.rows.find(item => String(item[this.rowKey]) === String(this.ids[0]))
      this.form = Object.assign({}, this.defaults, current)
      this.formFields.forEach(field => {
        if (field.type === 'textarea' && field.prop && field.prop.toLowerCase().includes('remark')) {
          this.form[field.prop] = sanitizeLegacyText(this.form[field.prop])
        }
      })
      this.open = true
      this.title = '修改' + this.pageName
    },
    isFieldDisabled(field) {
      if (typeof field.disabledWhen === 'function') {
        return field.disabledWhen(this.form)
      }
      return Boolean(field.disabled)
    },
    isFieldVisible(field) {
      if (typeof field.visibleWhen === 'function') {
        return field.visibleWhen(this.form)
      }
      if (typeof field.hiddenWhen === 'function') {
        return !field.hiddenWhen(this.form)
      }
      return !field.hidden
    },
    handleFieldChange(field) {
      if (typeof field.change === 'function') {
        field.change(this.form, field)
      }
    },
    submitForm() {
      this.$refs.form.validate(valid => {
        if (!valid) return
        const action = this.form[this.rowKey] !== undefined && this.form[this.rowKey] !== null ? this.api.update : this.api.add
        action(this.form).then(() => {
          this.$modal.msgSuccess('保存成功')
          this.open = false
          this.getList()
        })
      })
    },
    handleDelete(row) {
      const ids = row ? row[this.rowKey] : this.ids
      this.$modal.confirm('确认删除选中的' + this.pageName + '吗？').then(() => {
        const idList = Array.isArray(ids) ? ids : [ids]
        return Promise.all(idList.map(id => this.api.remove(id)))
      }).then(() => {
        this.getList()
        this.$modal.msgSuccess('删除成功')
      }).catch(() => {})
    },
    handleBatchCommand(command) {
      if (command === 'edit') {
        this.handleUpdate()
        return
      }
      if (command === 'delete') {
        this.handleDelete()
        return
      }
      const action = this.resolvedBatchActions.find(item => item.command === command)
      if (action && typeof action.handler === 'function') {
        action.handler(this.ids, this.selectedRows, this.publicContext)
      }
    },
    exportFileName() {
      const stamp = this.parseTime(new Date(), '{y}{m}{d}{h}{i}{s}')
      return `${this.pageName || 'dnsr1'}_${stamp}.xlsx`
    },
    exportCellValue(row, column) {
      if (typeof column.export === 'function') {
        return column.export(row, column, this.publicContext)
      }
      if (typeof column.formatter === 'function') {
        return column.formatter(row, column, this.publicContext)
      }
      const value = row[column.prop]
      if (column.type === 'time') {
        return this.parseTime(value)
      }
      if (column.type === 'tag') {
        return optionLabel(column.options, value)
      }
      if (column.type === 'points' || column.type === 'money') {
        return this.formatPoints(value)
      }
      if (column.type === 'amount') {
        return this.formatAmount(value)
      }
      if (column.type === 'id') {
        return this.formatDisplayId(value)
      }
      if (column.type === 'bizType') {
        return this.formatBizType(value)
      }
      if (column.type === 'remark') {
        return this.sanitizeLegacyText(value)
      }
      if (column.type === 'status') {
        return this.dnsr1StatusText(value, column.statusKind)
      }
      if (column.type === 'secret') {
        return value ? '已填写' : '未填写'
      }
      return value
    },
    async handleExport() {
      this.exporting = true
      try {
        const rows = await loadPagedRows(this.api.list, this.queryParams)
        exportRowsToExcel({
          fileName: this.exportFileName(),
          sheetName: this.pageName,
          columns: this.exportColumns.map(column => ({
            label: column.label,
            prop: column.prop,
            value: row => this.exportCellValue(row, column)
          })),
          rows
        })
        this.$modal.msgSuccess('导出成功')
      } finally {
        this.exporting = false
      }
    },
    triggerImport() {
      if (!this.$refs.importInput) {
        return
      }
      this.$refs.importInput.value = ''
      this.$refs.importInput.click()
    },
    importFieldMap() {
      const map = new Map()
      this.importFields.forEach(field => {
        const labels = [field.label].concat(field.importAliases || [])
        labels.filter(Boolean).forEach(label => {
          map.set(String(label).trim(), field)
        })
      })
      return map
    },
    normalizeImportOption(field, value) {
      const raw = String(value).trim()
      const options = field.options || []
      const matched = options.find(item => String(item.label).trim() === raw || String(item.value).trim() === raw)
      return matched ? matched.value : raw
    },
    normalizeImportValue(field, value) {
      if (value === null || value === undefined || String(value).trim() === '') {
        return undefined
      }
      if (typeof field.import === 'function') {
        return field.import(value, field)
      }
      if (field.type === 'number' || field.type === 'id' || field.type === 'points' || field.type === 'amount') {
        const parsed = Number(value)
        return Number.isFinite(parsed) ? parsed : undefined
      }
      if (field.type === 'switch') {
        return ['1', '是', '开', '开启', '启用', 'true'].includes(String(value).trim().toLowerCase()) ? 1 : 0
      }
      if (field.type === 'select' || (field.options && field.options.length)) {
        return this.normalizeImportOption(field, value)
      }
      if (field.type === 'datetime' || field.type === 'date') {
        return String(value).trim()
      }
      return typeof value === 'string' ? value.trim() : value
    },
    async handleImportChange(event) {
      const file = event.target.files && event.target.files[0]
      if (!file) {
        return
      }
      this.importing = true
      try {
        const sheetRows = await readExcelRows(file)
        const fieldMap = this.importFieldMap()
        const payloads = sheetRows.map(row => {
          const payload = {}
          Object.keys(row || {}).forEach(header => {
            const field = fieldMap.get(String(header).trim())
            if (!field) {
              return
            }
            const value = this.normalizeImportValue(field, row[header])
            if (value !== undefined) {
              payload[field.prop] = value
            }
          })
          return payload
        }).filter(item => Object.keys(item).length > 0)
        if (!payloads.length) {
          this.$modal.msgError('Excel 中没有可导入的数据列')
          return
        }
        let success = 0
        const errors = []
        for (let index = 0; index < payloads.length; index++) {
          const payload = Object.assign({}, this.defaults, payloads[index])
          const rawKey = payload[this.rowKey]
          const hasKey = rawKey !== undefined && rawKey !== null && String(rawKey).trim() !== ''
          try {
            if (hasKey && this.api.update) {
              await this.api.update(payload)
            } else if (this.api.add) {
              delete payload[this.rowKey]
              await this.api.add(payload)
            } else {
              throw new Error('当前列表不支持导入')
            }
            success++
          } catch (error) {
            errors.push(`第 ${index + 2} 行失败：${(error && error.message) || '保存失败'}`)
          }
        }
        if (success > 0) {
          this.getList()
          this.$modal.msgSuccess(`导入完成，成功 ${success} 条`)
        }
        if (errors.length) {
          this.$alert(errors.slice(0, 10).join('\n'), '导入结果', { confirmButtonText: '知道了' })
        }
      } finally {
        this.importing = false
        if (this.$refs.importInput) {
          this.$refs.importInput.value = ''
        }
      }
    },
    cancel() {
      this.open = false
      this.reset()
    }
  }
}
</script>

<style scoped>
.dnsr1-crud {
  color: var(--brand-text);
}
.toolbar-line {
  margin-bottom: 14px;
}
.dnsr1-crud ::v-deep .el-table .cell {
  line-height: 22px;
}
.field-tip {
  margin-top: 5px;
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 18px;
}
.import-input {
  display: none;
}
.dnsr1-mobile-records {
  min-height: 120px;
}
.dnsr1-mobile-record-card {
  margin-bottom: 12px;
  padding: 13px 14px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}
.dnsr1-mobile-record-field {
  display: flex;
  min-width: 0;
  padding: 5px 0;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}
.dnsr1-mobile-record-label {
  flex: 0 0 74px;
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
  line-height: 24px;
}
.dnsr1-mobile-record-value {
  min-width: 0;
  color: var(--brand-text);
  line-height: 24px;
  text-align: right;
  overflow-wrap: anywhere;
}
.dnsr1-mobile-record-empty {
  padding: 42px 0;
  color: var(--brand-muted);
  text-align: center;
}
</style>
