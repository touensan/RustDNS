<template>
  <div class="app-container user-list-page">
    <el-form ref="queryForm" :model="queryParams" size="small" :inline="true" v-show="showSearch" label-width="88px">
      <el-form-item label="用户" prop="userName">
        <el-input v-model="queryParams.userName" clearable placeholder="请输入用户ID或用户名" style="width: 200px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="昵称" prop="nickName">
        <el-input v-model="queryParams.nickName" clearable placeholder="请输入昵称" style="width: 180px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="邮箱" prop="email">
        <el-input v-model="queryParams.email" clearable placeholder="请输入邮箱" style="width: 200px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="实名状态" prop="realnameStatus">
        <el-select v-model="queryParams.realnameStatus" clearable placeholder="请选择实名状态" style="width: 150px">
          <el-option v-for="item in realnameOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item label="账号状态" prop="accountStatus">
        <el-select v-model="queryParams.accountStatus" clearable placeholder="请选择账号状态" style="width: 140px">
          <el-option v-for="item in statusOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item>
        <el-button type="primary" icon="el-icon-search" size="mini" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" size="mini" @click="resetQuery">重置</el-button>
      </el-form-item>
    </el-form>

    <el-row :gutter="10" class="mb8 user-toolbar">
      <el-col :span="1.5">
        <el-button type="primary" icon="el-icon-plus" size="small" @click="openQuickCreate" v-hasPermi="['dnsr1:user:profile:edit', 'system:user:add']">快捷新增用户</el-button>
      </el-col>
      <el-col :span="1.5">
        <dnsr1-batch-actions
          :selected-count="selectedUserIds.length"
          :actions="userBatchActions"
          @command="handleBatchCommand"
        />
      </el-col>
      <el-col :span="1.5">
        <el-button icon="el-icon-refresh" size="small" @click="getList">刷新</el-button>
      </el-col>
    </el-row>

    <el-table v-loading="loading" :data="userList" @selection-change="handleSelectionChange">
      <el-table-column type="selection" width="55" align="center" />
      <el-table-column label="用户ID" align="center" prop="userId" width="90">
        <template slot-scope="scope">{{ formatDisplayId(scope.row.userId) }}</template>
      </el-table-column>
      <el-table-column label="用户名" align="center" prop="userName" min-width="120" show-overflow-tooltip />
      <el-table-column label="昵称" align="center" prop="nickName" min-width="120" show-overflow-tooltip />
      <el-table-column label="邮箱" align="center" prop="email" min-width="170" show-overflow-tooltip />
      <el-table-column label="实名认证" align="center" prop="realnameStatus" width="150">
        <template slot-scope="scope">
          <div class="realname-actions">
            <button type="button" class="realname-status-link" @click.stop="openRealnameInfo(scope.row)">
              <el-tag :type="optionType(realnameOptions, scope.row.realnameStatus)">{{ optionLabel(realnameOptions, scope.row.realnameStatus) }}</el-tag>
            </button>
            <el-button
              size="mini"
              type="text"
              icon="el-icon-document-copy"
              :disabled="!hasRealnameCopy(scope.row)"
              @click.stop="copyRealnameInfo(scope.row)"
            >复制</el-button>
          </div>
        </template>
      </el-table-column>
      <el-table-column label="账号状态" align="center" prop="accountStatus" width="100">
        <template slot-scope="scope">
          <el-tag :type="optionType(statusOptions, scope.row.accountStatus)">{{ optionLabel(statusOptions, scope.row.accountStatus) }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column label="用户组" align="center" prop="memberGroupName" min-width="130" show-overflow-tooltip />
      <el-table-column label="积分余额" align="center" prop="pointBalance" width="110">
        <template slot-scope="scope">{{ formatPoints(scope.row.pointBalance) }}</template>
      </el-table-column>
      <el-table-column label="创建时间" align="center" prop="createTime" width="170">
        <template slot-scope="scope">{{ parseTime(scope.row.createTime) }}</template>
      </el-table-column>
      <el-table-column label="操作" align="center" class-name="small-padding fixed-width" width="330" :fixed="isMobileTable ? false : 'right'">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-edit" @click="openEdit(scope.row)" v-hasPermi="['dnsr1:user:profile:edit']">编辑</el-button>
          <el-button size="mini" type="text" icon="el-icon-collection-tag" @click="openGroup(scope.row)" v-hasPermi="['dnsr1:member:user:assign']">用户组</el-button>
          <el-button size="mini" type="text" icon="el-icon-coin" @click="openPoints(scope.row, 1)" v-hasPermi="['dnsr1:points:ledger:adjust']">充值</el-button>
          <el-button size="mini" type="text" icon="el-icon-remove-outline" @click="openPoints(scope.row, 2)" v-hasPermi="['dnsr1:points:ledger:adjust']">扣除</el-button>
          <el-dropdown size="mini" trigger="click" @command="handleMore($event, scope.row)">
            <el-button size="mini" type="text" icon="el-icon-more">更多</el-button>
            <el-dropdown-menu slot="dropdown">
              <el-dropdown-item command="impersonate" icon="el-icon-view" v-hasPermi="['dnsr1:user:profile:edit']">以该用户身份查看</el-dropdown-item>
              <el-dropdown-item command="records" icon="el-icon-s-operation">解析记录</el-dropdown-item>
              <el-dropdown-item command="password" icon="el-icon-key" v-hasPermi="['dnsr1:user:profile:resetPwd']">重置密码</el-dropdown-item>
              <el-dropdown-item command="role" icon="el-icon-user">分配角色</el-dropdown-item>
              <el-dropdown-item command="delete" icon="el-icon-delete" divided v-hasPermi="['dnsr1:user:profile:remove']">删除用户</el-dropdown-item>
            </el-dropdown-menu>
          </el-dropdown>
        </template>
      </el-table-column>
    </el-table>

    <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    <el-dialog title="实名认证信息" :visible.sync="realnameInfoOpen" width="560px" append-to-body>
      <div class="realname-info-dialog">
        <div v-for="item in realnameInfoRows(realnameInfoDetail)" :key="item.label" class="realname-info-row">
          <span class="realname-info-label">{{ item.label }}</span>
          <span class="realname-info-value">{{ item.value || '-' }}</span>
          <el-button size="mini" type="text" icon="el-icon-document-copy" :disabled="!item.value" @click="copyText(item.value)">复制</el-button>
        </div>
      </div>
    </el-dialog>

    <el-dialog title="编辑用户" :visible.sync="editOpen" width="640px" append-to-body>
      <el-form ref="editForm" :model="editForm" :rules="editRules" label-width="112px">
        <el-row :gutter="16">
          <el-col :span="12">
            <el-form-item label="用户ID" prop="userId">
              <el-input :value="formatDisplayId(editForm.userId)" disabled />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="用户名" prop="userName" required>
              <el-input v-model="editForm.userName" maxlength="20" placeholder="注册时填写的用户名" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="昵称" prop="nickName">
              <el-input v-model="editForm.nickName" placeholder="可不填，用于前台展示" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="邮箱" prop="email">
              <el-input v-model="editForm.email" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="实名认证" prop="realnameStatus">
              <el-select v-model="editForm.realnameStatus" style="width: 100%">
                <el-option v-for="item in realnameOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="账号状态" prop="accountStatus">
              <el-select v-model="editForm.accountStatus" style="width: 100%">
                <el-option v-for="item in statusOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="24">
            <el-form-item label="备注" prop="remark">
              <el-input v-model="editForm.remark" type="textarea" :rows="3" />
            </el-form-item>
          </el-col>
        </el-row>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitEdit">确 定</el-button>
        <el-button @click="editOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog :title="groupDialogTitle" :visible.sync="groupOpen" width="520px" append-to-body>
      <el-form ref="groupForm" :model="groupForm" :rules="groupRules" label-width="100px">
        <el-form-item :label="groupForm.userIds && groupForm.userIds.length > 1 ? '已选用户' : '用户ID'">
          <el-input :value="groupUserText" disabled />
        </el-form-item>
        <el-form-item label="用户组" prop="groupId">
          <el-select v-model="groupForm.groupId" filterable placeholder="请选择用户组" style="width: 100%">
            <el-option v-for="item in memberGroups" :key="item.id" :label="item.groupName" :value="item.id" />
          </el-select>
        </el-form-item>
        <el-form-item label="到期时间">
          <el-date-picker v-model="groupForm.expireTime" type="datetime" value-format="yyyy-MM-dd HH:mm:ss" style="width: 100%" />
        </el-form-item>
        <el-form-item label="备注">
          <el-input v-model="groupForm.remark" type="textarea" :rows="3" />
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitGroup">确 定</el-button>
        <el-button @click="groupOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog :title="pointsTitle" :visible.sync="pointsOpen" width="520px" append-to-body>
      <el-form ref="pointsForm" :model="pointsForm" :rules="pointsRules" label-width="100px">
        <el-form-item label="用户ID">
          <el-input :value="formatDisplayId(pointsForm.userId)" disabled />
        </el-form-item>
        <el-form-item label="积分" prop="points">
          <el-input-number v-model="pointsForm.points" :min="0.0001" :precision="4" :step="1" controls-position="right" style="width: 100%" />
        </el-form-item>
        <el-form-item label="原因（选填）" prop="reason">
          <el-input v-model="pointsForm.reason" type="textarea" :rows="3" placeholder="留空时系统记录为手动调整" />
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitPoints">确 定</el-button>
        <el-button @click="pointsOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="重置密码" :visible.sync="passwordOpen" width="480px" append-to-body>
      <el-form ref="passwordForm" :model="passwordForm" :rules="passwordRules" label-width="100px">
        <div aria-hidden="true" style="position:absolute;left:-9999px;top:-9999px;width:1px;height:1px;overflow:hidden;opacity:0;pointer-events:none;">
          <input type="text" name="dnsr1-user-profile-guard-user" autocomplete="username">
          <input type="password" name="dnsr1-user-profile-guard-password" autocomplete="current-password">
        </div>
        <el-form-item label="用户ID">
          <el-input :value="formatDisplayId(passwordForm.userId)" disabled />
        </el-form-item>
        <el-form-item label="新密码" prop="password">
          <el-input
            v-model="passwordForm.password"
            v-autofill="{ name: 'user-profile-reset-password', autocomplete: 'new-password' }"
            show-password
          />
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitPassword">确 定</el-button>
        <el-button @click="passwordOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="快捷新增用户" :visible.sync="quickOpen" width="560px" append-to-body>
      <el-form ref="quickForm" :model="quickForm" :rules="quickRules" label-width="100px">
        <div aria-hidden="true" style="position:absolute;left:-9999px;top:-9999px;width:1px;height:1px;overflow:hidden;opacity:0;pointer-events:none;">
          <input type="text" name="dnsr1-user-quick-create-guard-user" autocomplete="username">
          <input type="password" name="dnsr1-user-quick-create-guard-password" autocomplete="current-password">
        </div>
        <el-row :gutter="16">
          <el-col :span="12">
            <el-form-item label="用户名" prop="userName" required>
              <el-input
                v-model="quickForm.userName"
                maxlength="20"
                placeholder="注册/登录使用"
                v-autofill="{ name: 'quick-create-username', autocomplete: 'off' }"
              />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="昵称" prop="nickName">
              <el-input v-model="quickForm.nickName" maxlength="30" placeholder="可不填" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="初始密码" prop="password">
              <el-input
                v-model="quickForm.password"
                v-autofill="{ name: 'quick-create-password', autocomplete: 'new-password' }"
                show-password
                maxlength="20"
              />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="账号状态" prop="status">
              <el-select v-model="quickForm.status" style="width: 100%">
                <el-option v-for="item in statusOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="24">
            <el-form-item label="邮箱" prop="email">
              <el-input v-model="quickForm.email" maxlength="50" />
            </el-form-item>
          </el-col>
          <el-col :span="24">
            <el-form-item label="用户组">
              <el-select v-model="quickForm.groupId" clearable filterable placeholder="默认用户组" style="width: 100%">
                <el-option v-for="item in memberGroups" :key="item.id" :label="item.groupName" :value="item.id" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="24">
            <el-form-item label="备注">
              <el-input v-model="quickForm.remark" type="textarea" :rows="3" />
            </el-form-item>
          </el-col>
        </el-row>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitQuickCreate">确 定</el-button>
        <el-button @click="quickOpen = false">取 消</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import Dnsr1BatchActions from '../components/Dnsr1BatchActions'
import { listUserProfile, quickCreateUserProfile, updateUserProfile, delUserProfile, listMemberGroup, assignUserMember, resetUserPassword } from '@/api/dnsr1/userTenant'
import { adjustUserPoints } from '@/api/dnsr1/points'
import { normalStatusOptions, optionLabel, optionType } from '../components/options'
import { formatDisplayId, formatPoints, sanitizeLegacyText } from '@/utils/dnsr1Format'
import { impersonateUser } from '@/api/system/user'
import { startImpersonation } from '@/utils/impersonation'

export default {
  name: 'Dnsr1Profile',
  components: { Dnsr1BatchActions },
  data() {
    return {
      loading: true,
      showSearch: true,
      total: 0,
      userList: [],
      selectedUsers: [],
      selectedUserIds: [],
      memberGroups: [],
      realnameInfoOpen: false,
      realnameInfoDetail: {},
      statusOptions: normalStatusOptions,
      realnameOptions: [
        { label: '未实名', value: 0, type: 'info' },
        { label: '已实名', value: 1, type: 'success' },
        { label: '驳回', value: 2, type: 'danger' }
      ],
      queryParams: {
        pageNum: 1,
        pageSize: 10,
        userName: undefined,
        nickName: undefined,
        email: undefined,
        realnameStatus: undefined,
        accountStatus: undefined
      },
      editOpen: false,
      editForm: {},
      editRules: {
        userName: [
          { required: true, message: '用户名不能为空', trigger: 'blur' },
          { min: 2, max: 20, message: '用户名长度必须在2到20位之间', trigger: 'blur' }
        ],
        accountStatus: [{ required: true, message: '账号状态不能为空', trigger: 'change' }]
      },
      groupOpen: false,
      groupForm: {},
      groupRules: {
        groupId: [{ required: true, message: '用户组不能为空', trigger: 'change' }]
      },
      pointsOpen: false,
      pointsForm: {},
      pointsRules: {
        points: [{ required: true, message: '积分不能为空', trigger: 'blur' }]
      },
      passwordOpen: false,
      passwordForm: {},
      passwordRules: {
        password: [
          { required: true, message: '新密码不能为空', trigger: 'blur' },
          { min: 5, max: 20, message: '密码长度必须在5到20位之间', trigger: 'blur' }
        ]
      },
      quickOpen: false,
      quickForm: {},
      quickRules: {
        userName: [
          { required: true, message: '用户名不能为空', trigger: 'blur' },
          { min: 2, max: 20, message: '用户名长度必须在2到20位之间', trigger: 'blur' }
        ],
        password: [
          { required: true, message: '初始密码不能为空', trigger: 'blur' },
          { min: 5, max: 20, message: '密码长度必须在5到20位之间', trigger: 'blur' }
        ],
        status: [{ required: true, message: '账号状态不能为空', trigger: 'change' }],
        email: [{ type: 'email', message: '邮箱格式不正确', trigger: 'blur' }]
      }
    }
  },
  computed: {
    isMobileTable() {
      return this.$store.state.app.device === 'mobile' || (typeof window !== 'undefined' && window.innerWidth <= 768)
    },
    pointsTitle() {
      return this.pointsForm.direction === 1 ? '充值积分' : '扣除积分'
    },
    groupDialogTitle() {
      return this.groupForm.userIds && this.groupForm.userIds.length > 1 ? '批量设置用户组' : '设置用户组'
    },
    groupUserText() {
      const ids = this.groupForm.userIds || (this.groupForm.userId ? [this.groupForm.userId] : [])
      return ids.length > 1 ? '已选择 ' + ids.length + ' 个用户' : this.formatDisplayId(ids[0] || '')
    },
    userBatchActions() {
      const none = this.selectedUserIds.length === 0
      return [
        { command: 'group', label: '设置用户组', icon: 'el-icon-collection-tag', permission: 'dnsr1:member:user:assign', disabled: none },
        { command: 'enable', label: '账号状态：正常', icon: 'el-icon-circle-check', permission: 'dnsr1:user:profile:edit', disabled: none },
        { command: 'disable', label: '账号状态：停用', icon: 'el-icon-circle-close', permission: 'dnsr1:user:profile:edit', disabled: none },
        { command: 'delete', label: '删除用户', icon: 'el-icon-delete', permission: 'dnsr1:user:profile:remove', disabled: none, divided: true }
      ]
    }
  },
  created() {
    this.getList()
    this.loadMemberGroups()
  },
  methods: {
    optionLabel,
    optionType,
    formatDisplayId,
    formatPoints,
    getList() {
      this.loading = true
      listUserProfile(this.queryParams).then(response => {
        this.userList = response.rows || []
        this.total = response.total || 0
        this.selectedUsers = []
        this.selectedUserIds = []
      }).finally(() => {
        this.loading = false
      })
    },
    loadMemberGroups() {
      listMemberGroup({ pageNum: 1, pageSize: 200, status: '0' }).then(response => {
        this.memberGroups = response.rows || []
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
    handleSelectionChange(selection) {
      this.selectedUsers = selection
      this.selectedUserIds = selection.map(item => item.userId)
    },
    openRealnameInfo(row) {
      this.realnameInfoDetail = Object.assign({}, row || {})
      this.realnameInfoOpen = true
    },
    realnameInfoRows(row) {
      const detail = row || {}
      return [
        { label: '用户ID', value: this.formatDisplayId(detail.userId) },
        { label: '用户名', value: detail.userName },
        { label: '昵称', value: detail.nickName },
        { label: '邮箱', value: detail.email },
        { label: '实名状态', value: this.optionLabel(this.realnameOptions, detail.realnameStatus) },
        { label: '真实姓名', value: this.realnamePlainName(detail) },
        { label: '证件号码', value: this.realnamePlainIdcard(detail) },
        { label: '手机认证', value: Number(detail.phoneAuthStatus || 0) === 1 ? '已认证' : '未认证' },
        { label: '注册来源', value: detail.registerSource },
        { label: '更新时间', value: this.parseTime(detail.updateTime) },
        { label: '备注', value: sanitizeLegacyText(detail.remark) }
      ]
    },
    realnamePlainName(row) {
      return row ? (row.realNamePlain || row.realNameMasked || '') : ''
    },
    realnamePlainIdcard(row) {
      return row ? (row.idcardPlain || row.idcardMasked || '') : ''
    },
    hasRealnameCopy(row) {
      return Boolean(row && (this.realnamePlainName(row) || this.realnamePlainIdcard(row)))
    },
    copyRealnameInfo(row) {
      if (!row) return
      const lines = [
        '实名状态：' + this.optionLabel(this.realnameOptions, row.realnameStatus),
        '真实姓名：' + (this.realnamePlainName(row) || '-'),
        '证件号码：' + (this.realnamePlainIdcard(row) || '-')
      ]
      this.copyText(lines.join('\n'))
    },
    copyText(text) {
      const value = String(text || '')
      if (!value) return
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(value).then(() => {
          this.$modal.msgSuccess('已复制')
        }).catch(() => this.fallbackCopy(value))
        return
      }
      this.fallbackCopy(value)
    },
    fallbackCopy(text) {
      const input = document.createElement('textarea')
      input.value = text
      input.setAttribute('readonly', 'readonly')
      input.style.position = 'fixed'
      input.style.opacity = '0'
      document.body.appendChild(input)
      input.select()
      try {
        document.execCommand('copy')
        this.$modal.msgSuccess('已复制')
      } finally {
        document.body.removeChild(input)
      }
    },
    openQuickCreate() {
      this.quickForm = {
        userName: '',
        nickName: '',
        password: '123456',
        email: '',
        status: '0',
        groupId: undefined,
        remark: ''
      }
      this.quickOpen = true
      this.$nextTick(() => this.resetForm('quickForm'))
    },
    submitQuickCreate() {
      this.$refs.quickForm.validate(valid => {
        if (!valid) return
        quickCreateUserProfile(this.quickForm).then(() => {
          this.$modal.msgSuccess('新增用户成功')
          this.quickOpen = false
          this.getList()
        })
      })
    },
    openEdit(row) {
      this.editForm = {
        userId: row.userId,
        userName: row.userName,
        nickName: row.nickName,
        email: row.email,
        realnameStatus: row.realnameStatus,
        accountStatus: row.accountStatus || row.status || '0',
        userCategory: row.userCategory || 'USER',
        phoneAuthStatus: row.phoneAuthStatus || 0,
        parentUserId: row.parentUserId,
        remark: sanitizeLegacyText(row.remark)
      }
      this.editOpen = true
    },
    submitEdit() {
      this.$refs.editForm.validate(valid => {
        if (!valid) return
        updateUserProfile(this.editForm).then(() => {
          this.$modal.msgSuccess('保存成功')
          this.editOpen = false
          this.getList()
        })
      })
    },
    openGroup(row) {
      const userIds = row ? [row.userId] : this.selectedUserIds
      if (!userIds.length) {
        this.$modal.msgWarning('请先勾选用户')
        return
      }
      this.groupForm = {
        userId: userIds.length === 1 ? userIds[0] : undefined,
        userIds,
        groupId: row ? row.memberGroupId : undefined,
        expireTime: undefined,
        remark: ''
      }
      this.groupOpen = true
    },
    submitGroup() {
      this.$refs.groupForm.validate(valid => {
        if (!valid) return
        const userIds = this.groupForm.userIds || [this.groupForm.userId]
        Promise.all(userIds.map(userId => assignUserMember(Object.assign({}, this.groupForm, { userId })))).then(() => {
          this.$modal.msgSuccess('设置成功')
          this.groupOpen = false
          this.getList()
        })
      })
    },
    openPoints(row, direction) {
      this.pointsForm = {
        userId: row.userId,
        direction,
        points: undefined,
        reason: ''
      }
      this.pointsOpen = true
    },
    submitPoints() {
      this.$refs.pointsForm.validate(valid => {
        if (!valid) return
        adjustUserPoints(this.pointsForm).then(() => {
          this.$modal.msgSuccess('调整成功')
          this.pointsOpen = false
          this.getList()
        })
      })
    },
    openPassword(row) {
      this.passwordForm = {
        userId: row.userId,
        password: ''
      }
      this.passwordOpen = true
    },
    submitPassword() {
      this.$refs.passwordForm.validate(valid => {
        if (!valid) return
        resetUserPassword(this.passwordForm).then(() => {
          this.$modal.msgSuccess('重置成功')
          this.passwordOpen = false
        })
      })
    },
    handleMore(command, row) {
      if (command === 'impersonate') {
        this.handleImpersonate(row)
      } else if (command === 'records') {
        this.$router.push({ path: '/record-admin/record-list', query: { tab: 'active', userId: row.userId }})
      } else if (command === 'password') {
        this.openPassword(row)
      } else if (command === 'role') {
        this.$router.push({ path: '/system/user-auth/role/' + row.userId, query: { redirect: '/users/list' }})
      } else if (command === 'delete') {
        this.handleDelete(row)
      }
    },
    handleImpersonate(row) {
      const name = row.nickName || row.userName || ('用户 ' + row.userId)
      this.$modal.confirm('将以“' + name + '”自己的权限和数据范围进入后台。退出后可返回当前管理员页面，是否继续？').then(() => {
        return impersonateUser(row.userId)
      }).then(response => {
        startImpersonation(response)
        window.location.replace('/account/console')
      }).catch(() => {})
    },
    handleDelete(row) {
      const userIds = row ? [row.userId] : this.selectedUserIds
      if (!userIds.length) {
        this.$modal.msgWarning('请先勾选用户')
        return
      }
      const label = row ? '用户 ' + row.userName : '选中的 ' + userIds.length + ' 个用户'
      this.$modal.confirm('确认删除' + label + ' 吗？').then(() => {
        return Promise.all(userIds.map(userId => delUserProfile(userId)))
      }).then(() => {
        this.$modal.msgSuccess('删除成功')
        this.getList()
      }).catch(() => {})
    },
    handleBatchCommand(command) {
      if (command === 'group') {
        this.openGroup()
      } else if (command === 'enable' || command === 'disable') {
        this.batchUpdateStatus(command === 'enable' ? '0' : '1')
      } else if (command === 'delete') {
        this.handleDelete()
      }
    },
    batchUpdateStatus(status) {
      if (!this.selectedUsers.length) {
        this.$modal.msgWarning('请先勾选用户')
        return
      }
      const label = status === '0' ? '正常' : '停用'
      this.$modal.confirm('确认将选中的 ' + this.selectedUsers.length + ' 个用户状态改为“' + label + '”吗？').then(() => {
        return Promise.all(this.selectedUsers.map(row => {
          const payload = Object.assign({}, row, { status, accountStatus: status })
          return updateUserProfile(payload)
        }))
      }).then(() => {
        this.$modal.msgSuccess('账号状态已更新')
        this.getList()
      }).catch(() => {})
    }
  }
}
</script>

<style scoped>
.user-toolbar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
}

.user-list-page ::v-deep .el-table .cell {
  line-height: 22px;
}

.realname-actions {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  width: 100%;
}

.realname-status-link {
  display: inline-flex;
  align-items: center;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--brand-text);
  cursor: pointer;
}

.realname-info-dialog {
  display: grid;
  gap: 10px;
}

.realname-info-row {
  display: grid;
  grid-template-columns: 92px minmax(0, 1fr) 52px;
  align-items: center;
  gap: 10px;
  min-height: 34px;
  padding: 8px 10px;
  border: 1px solid #eef2f7;
  border-radius: var(--r-md);
  background: var(--control-surface);
}

.realname-info-label {
  color: var(--brand-muted);
}

.realname-info-value {
  overflow-wrap: anywhere;
  color: var(--brand-text);
}

@media (max-width: 640px) {
  .realname-info-row {
    grid-template-columns: 76px minmax(0, 1fr) 44px;
    gap: 6px;
  }
}
</style>
