<template>
  <div class="app-container record-type-page">
    <el-card shadow="never">
      <div slot="header" class="card-header">
        <div><span>记录类型</span><small>决定用户新增解析时可以选择的类型</small></div>
        <div>
          <el-button type="primary" icon="el-icon-plus" size="small" @click="openAdd" v-hasPermi="['dnsr1:domain:edit']">新增类型</el-button>
          <el-button icon="el-icon-refresh" size="small" @click="getList">刷新</el-button>
        </div>
      </div>
      <el-table v-loading="loading" :data="rows" empty-text="暂无记录类型，请点击右上角新增">
        <el-table-column label="类型" prop="typeCode" width="140" align="center" />
        <el-table-column label="名称" prop="typeName" min-width="160" />
        <el-table-column label="说明" prop="remark" min-width="220" show-overflow-tooltip />
        <el-table-column label="状态" prop="status" width="100" align="center">
          <template slot-scope="scope">
            <el-tag :type="scope.row.status === '0' ? 'success' : 'info'">{{ scope.row.status === '0' ? '启用' : '停用' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="150" align="center">
          <template slot-scope="scope">
            <el-button size="mini" type="text" icon="el-icon-edit" @click="openEdit(scope.row)" v-hasPermi="['dnsr1:domain:edit']">编辑</el-button>
            <el-button size="mini" type="text" icon="el-icon-delete" class="danger-btn" @click="removeType(scope.row)" v-hasPermi="['dnsr1:domain:edit']">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-dialog :title="form.id ? '编辑记录类型' : '新增记录类型'" :visible.sync="open" width="540px" append-to-body>
      <el-form ref="form" :model="form" :rules="rules" label-width="90px">
        <el-form-item label="类型" prop="typeCode">
          <el-input v-model.trim="form.typeCode" :disabled="!!form.id" maxlength="16" placeholder="例如 TXT、MX、SRV" @input="normalizeTypeCode" />
          <div class="form-tip">只能使用 1–16 位大写字母或数字，保存后不能修改。</div>
        </el-form-item>
        <el-form-item label="名称" prop="typeName">
          <el-input v-model="form.typeName" />
        </el-form-item>
        <el-form-item label="说明">
          <el-input v-model="form.remark" type="textarea" :rows="5" placeholder="填写给用户看的纯文本说明" />
        </el-form-item>
        <el-form-item label="状态">
          <el-radio-group v-model="form.status">
            <el-radio-button label="0">启用</el-radio-button>
            <el-radio-button label="1">停用</el-radio-button>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="排序">
          <el-input-number v-model="form.sortOrder" :min="0" :max="9999" controls-position="right" />
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitEdit">保 存</el-button>
        <el-button @click="open = false">取 消</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { addRecordType, deleteRecordType, listAdminRecordType, updateRecordType } from '@/api/dnsr1/domain'

export default {
  name: 'Dnsr1RecordType',
  data() {
    return {
      loading: true,
      rows: [],
      open: false,
      form: {},
      rules: {
        typeCode: [
          { required: true, message: '请输入记录类型', trigger: 'blur' },
          { pattern: /^[A-Z0-9]{1,16}$/, message: '记录类型只能使用大写字母或数字', trigger: 'blur' }
        ],
        typeName: [{ required: true, message: '请输入显示名称', trigger: 'blur' }]
      }
    }
  },
  created() {
    this.getList()
  },
  methods: {
    normalizeTypeCode(value) {
      this.form.typeCode = String(value || '').toUpperCase().replace(/[^A-Z0-9]/g, '')
    },
    getList() {
      this.loading = true
      listAdminRecordType().then(response => {
        this.rows = response.rows || response.data || []
        this.loading = false
      }).catch(() => { this.loading = false })
    },
    openAdd() {
      this.form = { id: null, typeCode: '', typeName: '', remark: '', status: '0', sortOrder: 100 }
      this.open = true
      this.$nextTick(() => this.$refs.form && this.$refs.form.clearValidate())
    },
    openEdit(row) {
      this.form = Object.assign({}, row)
      this.open = true
    },
    submitEdit() {
      this.$refs.form.validate(valid => {
        if (!valid) return
        const payload = Object.assign({}, this.form, { typeCode: String(this.form.typeCode || '').toUpperCase() })
        const api = payload.id ? updateRecordType : addRecordType
        api(payload).then(() => {
          this.$modal.msgSuccess(payload.id ? '保存成功' : '记录类型已新增')
          this.open = false
          this.getList()
        })
      })
    },
    removeType(row) {
      this.$modal.confirm(`确认删除记录类型「${row.typeCode}」吗？正在使用的类型不能删除。`).then(() => {
        return deleteRecordType(row.id)
      }).then(() => {
        this.$modal.msgSuccess('记录类型已删除')
        this.getList()
      }).catch(() => {})
    }
  }
}
</script>

<style scoped>
.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-weight: 600;
  color: var(--brand-text);
}
.card-header > div:first-child {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.card-header small,
.form-tip {
  color: #8a94a6;
  font-size: 12px;
  font-weight: 400;
}
.danger-btn {
  color: #f56c6c;
}
</style>
