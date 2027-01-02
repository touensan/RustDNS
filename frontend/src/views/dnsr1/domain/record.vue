<template>
  <div class="app-container record-page">
    <el-tabs v-model="activeTab" @tab-click="handleTabChange">
      <el-tab-pane label="解析列表" name="active" />
      <el-tab-pane label="删除记录" name="deleted" />
    </el-tabs>

    <el-form ref="queryForm" :model="queryParams" size="small" :inline="true" v-show="showSearch" label-width="88px">
      <el-form-item label="用户" prop="userName">
        <el-input v-model="queryParams.userName" clearable placeholder="请输入用户ID或用户名" style="width: 200px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="域名" prop="fqdn">
        <el-input v-model="queryParams.fqdn" clearable placeholder="请输入完整域名" style="width: 220px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="状态" prop="status">
        <el-select v-model="queryParams.status" clearable placeholder="请选择状态" style="width: 140px">
          <el-option v-for="item in recordStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item v-if="false" label="CDN检测" prop="riskDetectionEnabled">
        <el-select v-model="queryParams.riskDetectionEnabled" clearable placeholder="请选择" style="width: 140px">
          <el-option v-for="item in yesNoOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item v-if="false" label="AI检测" prop="reviewEnabled">
        <el-select v-model="queryParams.reviewEnabled" clearable placeholder="请选择" style="width: 140px">
          <el-option v-for="item in yesNoOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item>
        <el-button type="primary" icon="el-icon-search" size="mini" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" size="mini" @click="resetQuery">重置</el-button>
      </el-form-item>
    </el-form>

    <el-row :gutter="10" class="mb8">
      <el-col v-if="activeTab === 'active'" :span="1.5">
        <el-button type="primary" icon="el-icon-plus" size="small" @click="openAdd" v-hasPermi="['dnsr1:domain:record:add']">新增解析</el-button>
      </el-col>
      <el-col :span="1.5">
        <dnsr1-batch-actions
          :selected-count="selectedRecordIds.length"
          :actions="currentBatchActions"
          @command="handleBatchCommand"
        />
      </el-col>
      <el-col :span="1.5">
        <el-button icon="el-icon-refresh" size="small" @click="getList">刷新</el-button>
      </el-col>
      <el-col :span="1.5">
        <el-button icon="el-icon-download" size="small" @click="handleExport">导出</el-button>
      </el-col>
    </el-row>

    <el-table v-loading="loading" :data="recordList" @selection-change="handleSelectionChange">
      <el-table-column type="selection" width="48" align="center" />
      <el-table-column label="ID" align="center" prop="id" width="64" />
      <el-table-column label="用户" align="center" min-width="86" show-overflow-tooltip>
        <template slot-scope="scope">{{ recordUserText(scope.row) }}</template>
      </el-table-column>
      <el-table-column label="域名" align="center" prop="fqdn" min-width="190" show-overflow-tooltip>
        <template slot-scope="scope">
          <button v-if="scope.row.fqdn" type="button" class="domain-open-link" @click.stop="openDomain(scope.row.fqdn)">
            <span>{{ scope.row.fqdn }}</span>
            <i class="el-icon-top-right" />
          </button>
          <span v-else>-</span>
        </template>
      </el-table-column>
      <el-table-column label="类型" align="center" prop="recordType" width="76" />
      <el-table-column label="解析值" align="center" prop="recordValue" min-width="136" show-overflow-tooltip />
      <el-table-column label="状态" align="center" prop="status" width="106">
        <template slot-scope="scope">
          <el-tag :type="optionType(recordStatusOptions, scope.row.status)">{{ optionLabel(recordStatusOptions, scope.row.status) }}</el-tag>
          <el-button v-if="recordPauseReason(scope.row)" type="text" size="mini" class="cell-reason" @click="openPauseReason(scope.row)">原因</el-button>
        </template>
      </el-table-column>
      <el-table-column v-if="false" label="CDN检测" align="center" prop="riskDetectionEnabled" width="100">
        <template slot-scope="scope">
          <el-tag :type="optionType(yesNoOptions, scope.row.riskDetectionEnabled)">{{ optionLabel(yesNoOptions, scope.row.riskDetectionEnabled) }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column v-if="false" label="AI检测" align="center" prop="reviewEnabled" width="100">
        <template slot-scope="scope">
          <el-tag :type="optionType(yesNoOptions, scope.row.reviewEnabled)">{{ optionLabel(yesNoOptions, scope.row.reviewEnabled) }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column v-if="false" label="SSL" align="center" prop="sslStatus" width="110">
        <template slot-scope="scope">
          <el-tag :type="sslStatusType(scope.row)">{{ sslStatusText(scope.row) }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column label="同步" align="center" prop="syncStatus" width="100">
        <template slot-scope="scope">
          <div class="record-sync-cell">
            <el-tag :type="syncStatusType(scope.row.syncStatus)">{{ formatSyncStatus(scope.row.syncStatus) }}</el-tag>
            <el-button v-if="hasSyncError(scope.row)" type="text" size="mini" @click.stop="openSyncError(scope.row)">原因</el-button>
          </div>
        </template>
      </el-table-column>
      <el-table-column label="到期时间" align="center" prop="expireTime" width="106">
        <template slot-scope="scope"><span :title="parseTime(scope.row.expireTime)">{{ parseTime(scope.row.expireTime, '{y}-{m}-{d}') }}</span></template>
      </el-table-column>
      <el-table-column v-if="activeTab === 'deleted'" label="删除时间" align="center" prop="updateTime" width="170">
        <template slot-scope="scope">{{ parseTime(scope.row.updateTime) }}</template>
      </el-table-column>
      <el-table-column v-if="activeTab === 'active'" label="操作" fixed="right" align="center" class-name="small-padding fixed-width" width="190">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-edit" @click="openEdit(scope.row)" v-hasPermi="['dnsr1:domain:record:edit']">编辑</el-button>
          <el-button v-if="false && Number(scope.row.riskDetectionEnabled || 0) === 1" size="mini" type="text" icon="el-icon-lock" @click="openSsl(scope.row)" v-hasPermi="['dnsr1:domain:record:edit']">SSL</el-button>
          <el-button class="is-danger-link" size="mini" type="text" icon="el-icon-delete" @click="handleDelete(scope.row)" v-hasPermi="['dnsr1:domain:record:remove']">删除</el-button>
          <el-dropdown size="mini" trigger="click" @command="command => handleCommand(command, scope.row)">
            <el-button size="mini" type="text">更多<i class="el-icon-arrow-down el-icon--right" /></el-button>
            <el-dropdown-menu slot="dropdown">
              <el-dropdown-item v-if="scope.row.status !== 1" command="pause" icon="el-icon-video-pause">暂停解析</el-dropdown-item>
              <el-dropdown-item v-if="scope.row.status === 1" command="resume" icon="el-icon-video-play">恢复解析</el-dropdown-item>
              <el-dropdown-item command="soft-delete" icon="el-icon-folder-delete" divided v-hasPermi="['dnsr1:domain:record:remove']">软删除</el-dropdown-item>
              <el-dropdown-item v-if="false" command="manual-policy" icon="el-icon-tickets" v-hasPermi="['dnsr1:domain:record:pause']">人工策略</el-dropdown-item>
              <el-dropdown-item v-if="false" :command="Number(scope.row.riskDetectionEnabled || 0) === 1 ? 'cdn-off' : 'cdn-on'" icon="el-icon-connection">
                {{ Number(scope.row.riskDetectionEnabled || 0) === 1 ? '改为直接解析' : '开启CDN检测' }}
              </el-dropdown-item>
              <el-dropdown-item v-if="false" :command="Number(scope.row.reviewEnabled || 0) === 1 ? 'review-off' : 'review-on'" icon="el-icon-search">
                {{ Number(scope.row.reviewEnabled || 0) === 1 ? '关闭AI检测' : '开启AI检测' }}
              </el-dropdown-item>
            </el-dropdown-menu>
          </el-dropdown>
        </template>
      </el-table-column>
      <el-table-column v-if="activeTab === 'deleted'" label="操作" fixed="right" align="center" class-name="small-padding fixed-width" width="110">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-refresh-right" @click="handleDeletedSync(scope.row)" v-hasPermi="['dnsr1:domain:record:edit']">手动同步</el-button>
        </template>
      </el-table-column>
    </el-table>

    <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    <el-dialog :title="title" :visible.sync="open" width="760px" append-to-body>
      <el-form ref="form" :model="form" :rules="rules" label-width="104px">
        <el-row :gutter="16">
          <el-col :span="12">
            <el-form-item label="用户名" prop="userId">
              <el-popover
                v-model="userPickerVisible"
                placement="bottom-start"
                trigger="click"
                width="720"
                popper-class="record-user-picker-popper"
                @show="handleUserPickerShow"
              >
                <div class="record-user-picker">
                  <el-form :model="userPickerQuery" size="mini" :inline="true" label-width="58px" class="user-picker-query">
                    <el-form-item label="用户">
                      <el-input v-model="userPickerQuery.userName" clearable placeholder="请输入用户ID或用户名" style="width: 200px" @keyup.enter.native="handleUserPickerQuery" />
                    </el-form-item>
                    <el-form-item label="邮箱">
                      <el-input v-model="userPickerQuery.email" clearable placeholder="请输入邮箱" style="width: 170px" @keyup.enter.native="handleUserPickerQuery" />
                    </el-form-item>
                    <el-form-item label="状态">
                      <el-select v-model="userPickerQuery.accountStatus" clearable placeholder="全部" style="width: 96px">
                        <el-option label="正常" value="0" />
                        <el-option label="停用" value="1" />
                      </el-select>
                    </el-form-item>
                    <el-form-item>
                      <el-button type="primary" icon="el-icon-search" @click="handleUserPickerQuery">搜索</el-button>
                      <el-button icon="el-icon-refresh" @click="resetUserPickerQuery">重置</el-button>
                    </el-form-item>
                  </el-form>
                  <el-table
                    v-loading="userLoading"
                    :data="userPickerList"
                    size="mini"
                    height="260"
                    highlight-current-row
                    @row-click="selectUserFromPicker"
                  >
                    <el-table-column label="用户ID" prop="userId" width="86" align="center" />
                    <el-table-column label="用户名" prop="userName" min-width="130" show-overflow-tooltip />
                    <el-table-column label="邮箱" prop="email" min-width="180" show-overflow-tooltip />
                    <el-table-column label="会员组" prop="memberGroupName" min-width="120" show-overflow-tooltip />
                    <el-table-column label="状态" prop="accountStatus" width="72" align="center">
                      <template slot-scope="scope">
                        <el-tag size="mini" :type="userStatusType(scope.row.accountStatus)">{{ userStatusText(scope.row.accountStatus) }}</el-tag>
                      </template>
                    </el-table-column>
                    <el-table-column label="操作" width="72" align="center">
                      <template slot-scope="scope">
                        <el-button type="text" size="mini" @click.stop="selectUserFromPicker(scope.row)">选择</el-button>
                      </template>
                    </el-table-column>
                  </el-table>
                  <div class="user-picker-pagination">
                    <el-pagination
                      small
                      background
                      :current-page="userPickerQuery.pageNum"
                      :page-size="userPickerQuery.pageSize"
                      :page-sizes="[10, 20, 50]"
                      :total="userPickerTotal"
                      layout="total, sizes, prev, pager, next"
                      @size-change="handleUserPickerSizeChange"
                      @current-change="handleUserPickerCurrentChange"
                    />
                  </div>
                </div>
                <el-input
                  slot="reference"
                  :value="selectedUserName"
                  readonly
                  placeholder="默认 admin，点击选择用户名"
                  class="user-picker-input"
                >
                  <el-button slot="append" icon="el-icon-search">选择</el-button>
                </el-input>
              </el-popover>
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="主域名" prop="domainId">
              <el-select v-model="form.domainId" filterable placeholder="请选择域名" style="width: 100%" @change="handleDomainChange">
                <el-option v-for="item in domainOptions" :key="item.id" :label="item.domainName" :value="item.id" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="解析前缀" prop="hostRecord">
              <el-input v-model="form.hostRecord" placeholder="例如 blog、api、user01" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="解析类型" prop="recordType">
              <el-select v-model="form.recordType" filterable placeholder="请选择类型" style="width: 100%">
                <el-option v-for="item in recordTypes" :key="item.typeCode" :label="item.typeName || item.typeCode" :value="item.typeCode" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="24">
            <el-form-item label="解析值" prop="recordValue">
              <el-input v-model="form.recordValue" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="状态" prop="status">
              <el-select v-model="form.status" style="width: 100%">
                <el-option v-for="item in recordStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="解析有效期" prop="validityCycle">
              <el-radio-group v-model="form.validityCycle" size="small" @change="applyValidityCycle">
                <el-radio-button v-for="item in validityOptions" :key="item.value" :label="item.value">{{ item.label }}</el-radio-button>
              </el-radio-group>
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="到期日期" prop="expireTime">
              <el-date-picker v-model="form.expireTime" type="datetime" value-format="yyyy-MM-dd HH:mm:ss" placeholder="请选择到期时间" style="width: 100%" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="TTL" prop="ttl">
              <el-input-number v-model="form.ttl" :min="60" :step="60" controls-position="right" style="width: 100%" />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item v-if="false" label="CDN检测" prop="riskDetectionEnabled">
              <el-switch
                v-model="form.riskDetectionEnabled"
                :active-value="1"
                :inactive-value="0"
                active-text="接入CDN"
                inactive-text="直接解析"
              />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item v-if="false" label="AI检测" prop="reviewEnabled">
              <el-switch
                v-model="form.reviewEnabled"
                :active-value="1"
                :inactive-value="0"
                active-text="开启"
                inactive-text="关闭"
              />
            </el-form-item>
          </el-col>
          <el-col :span="24" v-if="form.status === 1">
            <el-form-item label="暂停原因" prop="pauseReason">
              <el-input v-model="form.pauseReason" type="textarea" :rows="3" />
            </el-form-item>
          </el-col>
          <el-col :span="24">
            <el-form-item label="备注" prop="remark">
              <el-input v-model="form.remark" type="textarea" :rows="3" />
            </el-form-item>
          </el-col>
        </el-row>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" :loading="formSubmitting" :disabled="formSubmitting" @click="submitForm">确 定</el-button>
        <el-button @click="open = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="暂停解析" :visible.sync="pauseOpen" width="520px" append-to-body>
      <el-form ref="pauseForm" :model="pauseForm" :rules="pauseRules" label-width="96px">
        <el-form-item label="暂停原因" prop="reason">
          <el-input v-model="pauseForm.reason" type="textarea" :rows="4" />
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitPause">确 定</el-button>
        <el-button @click="pauseOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog :title="isFeatureEnabled('riskControl') ? '暂停原因与证据' : '暂停原因'" :visible.sync="pauseReasonOpen" width="min(820px, calc(100vw - 24px))" append-to-body>
      <div v-if="!isFeatureEnabled('riskControl')" style="white-space: pre-line; overflow-wrap: anywhere">{{ pauseReasonDetail.pauseReason }}</div>
      <pause-evidence-panel v-else
        :fallback="pauseReasonDetail"
        :evidence="pauseEvidence"
        :loading="pauseEvidenceLoading"
        :error="pauseEvidenceError"
      />
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="pauseReasonOpen = false">关 闭</el-button>
      </div>
    </el-dialog>

    <manual-traffic-policy v-if="false && manualPolicyRow" :record="manualPolicyRow" @close="manualPolicyRow = null" />

    <el-dialog title="SSL证书配置" :visible.sync="sslOpen" width="560px" append-to-body>
      <el-form :model="sslForm" label-width="130px">
        <el-form-item label="完整域名"><el-input v-model="sslForm.fqdn" disabled /></el-form-item>
        <el-form-item label="匹配证书">
          <div v-loading="sslLoading" class="ssl-cert-box">
            <template v-if="!sslLoading">
              <el-alert v-if="!sslPreview.matched" :title="sslPreview.message || '暂无证书'" type="warning" :closable="false" show-icon />
              <div v-else class="ssl-cert-info">
                <div class="ssl-cert-name">{{ sslPreview.certificate && sslPreview.certificate.name }}</div>
                <div class="ssl-cert-meta">到期：{{ sslPreview.certificate && sslPreview.certificate.expireTime }}</div>
                <div class="ssl-cert-domains">{{ certDomainText }}</div>
              </div>
              <div v-if="isSslMatching" class="ssl-progress">
                <el-progress :percentage="sslProgressPercent" :stroke-width="8" status="warning" />
                <div class="ssl-progress-text">{{ sslPreview.sslMessage || '证书后台匹配中' }}</div>
              </div>
            </template>
          </div>
        </el-form-item>
        <el-form-item label="站点SSL证书">
          <el-switch v-model="sslForm.sslEnabled" :active-value="1" :inactive-value="0" />
        </el-form-item>
        <el-form-item label="强制HTTPS">
          <el-switch v-model="sslForm.forceHttps" :active-value="1" :inactive-value="0" :disabled="sslForm.sslEnabled !== 1" />
          <div class="ssl-form-tip">请关闭源服务器源站强制HTTPS开关</div>
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" :loading="sslSubmitting" :disabled="sslForm.sslEnabled === 1 && !sslPreview.matched" @click="submitSsl">确 定</el-button>
        <el-button @click="sslOpen = false">取 消</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { isFeatureEnabled } from '@/utils/featureFlags'
import Dnsr1BatchActions from '../components/Dnsr1BatchActions'
import ManualTrafficPolicy from './manual-traffic-policy'
import {
  listDomain,
  listRecordType,
  listAdminDnsRecord,
  listDeletedAdminDnsRecord,
  addAdminDnsRecord,
  updateAdminDnsRecord,
  pauseAdminDnsRecord,
  resumeAdminDnsRecord,
  updateAdminDnsRecordRisk,
  updateAdminDnsRecordReview,
  syncAdminDnsRecordState,
  syncDeletedAdminDnsRecord,
  previewAdminDnsRecordSsl,
  updateAdminDnsRecordSsl,
  delAdminDnsRecord,
  softDeleteAdminDnsRecord
} from '@/api/dnsr1/domain'
import { listUserSelect } from '@/api/dnsr1/userTenant'
import { getAdminPauseEvidence } from '@/api/dnsr1/risk'
import { optionLabel, optionType, recordStatusOptions, yesNoOptions } from '../components/options'
import { sanitizeLegacyText } from '@/utils/dnsr1Format'
import { parseTime } from '@/utils/ruoyi'
import { exportRowsToExcel, loadPagedRows } from '@/utils/dnsr1Excel'
import PauseEvidencePanel from '@/components/PauseEvidencePanel'

export default {
  name: 'Dnsr1DnsRecord',
  components: { Dnsr1BatchActions, PauseEvidencePanel, ManualTrafficPolicy },
  data() {
    return {
      activeTab: 'active',
      manualPolicyRow: null,
      loading: true,
      showSearch: true,
      total: 0,
      recordList: [],
      selectedRecords: [],
      selectedRecordIds: [],
      routeUserId: undefined,
      userOptions: [],
      selectedUser: null,
      userPickerVisible: false,
      userPickerList: [],
      userPickerTotal: 0,
      userPickerQuery: {
        pageNum: 1,
        pageSize: 10,
        userName: undefined,
        email: undefined,
        accountStatus: undefined
      },
      userLoading: false,
      domainOptions: [],
      recordTypes: [],
      validityOptions: [
        { label: '1个月', value: '1m', days: 30 },
        { label: '3个月', value: '3m', days: 90 },
        { label: '半年', value: '6m', days: 180 },
        { label: '1年', value: '1y', days: 365 }
      ],
      open: false,
      title: '',
      form: {},
      formSubmitting: false,
      pauseOpen: false,
      pauseForm: {},
      pauseReasonOpen: false,
      pauseReasonDetail: {},
      pauseEvidenceLoading: false,
      pauseEvidenceError: '',
      pauseEvidence: {},
      sslOpen: false,
      sslLoading: false,
      sslSubmitting: false,
      sslForm: {},
      sslPreview: {},
      recordStatusOptions,
      yesNoOptions,
      queryParams: {
        pageNum: 1,
        pageSize: 10,
        userName: undefined,
        fqdn: undefined,
        status: undefined,
        riskDetectionEnabled: undefined,
        reviewEnabled: undefined
      },
      rules: {
        userId: [{ required: true, message: '用户名不能为空', trigger: 'change' }],
        domainId: [{ required: true, message: '主域名不能为空', trigger: 'change' }],
        hostRecord: [{ required: true, message: '解析前缀不能为空', trigger: 'blur' }],
        recordType: [{ required: true, message: '解析类型不能为空', trigger: 'change' }],
        recordValue: [{ required: true, message: '解析值不能为空', trigger: 'blur' }]
      },
      pauseRules: {
        reason: [{ required: true, message: '暂停原因不能为空', trigger: 'blur' }]
      }
    }
  },
  computed: {
    certDomainText() {
      const domains = this.sslPreview.certificate && this.sslPreview.certificate.domains
      return Array.isArray(domains) ? domains.join(' / ') : ''
    },
    isSslMatching() {
      const status = this.sslPreview && this.sslPreview.sslStatus
      return status === 'QUEUED' || status === 'RUNNING'
    },
    sslProgressPercent() {
      const status = this.sslPreview && this.sslPreview.sslStatus
      return status === 'RUNNING' ? 66 : 35
    },
    currentBatchActions() {
      return this.activeTab === 'deleted' ? this.deletedBatchActions : this.recordBatchActions
    },
    recordBatchActions() {
      const none = this.selectedRecordIds.length === 0
      return [
        { command: 'sync-state', label: '同步解析状态', icon: 'el-icon-refresh-right', permission: 'dnsr1:domain:record:edit', disabled: none },
        { command: 'cdn-on', label: '开启CDN检测', icon: 'el-icon-connection', permission: 'dnsr1:domain:record:edit', disabled: none },
        { command: 'cdn-off', label: '改为直接解析', icon: 'el-icon-connection', permission: 'dnsr1:domain:record:edit', disabled: none },
        { command: 'review-on', label: '开启AI检测', icon: 'el-icon-search', permission: 'dnsr1:domain:record:edit', disabled: none },
        { command: 'review-off', label: '关闭AI检测', icon: 'el-icon-search', permission: 'dnsr1:domain:record:edit', disabled: none },
        { command: 'pause', label: '暂停解析', icon: 'el-icon-video-pause', permission: 'dnsr1:domain:record:pause', disabled: none },
        { command: 'resume', label: '恢复解析', icon: 'el-icon-video-play', permission: 'dnsr1:domain:record:pause', disabled: none },
        { command: 'soft-delete', label: '软删除', icon: 'el-icon-folder-delete', permission: 'dnsr1:domain:record:remove', disabled: none, divided: true },
        { command: 'delete', label: '删除解析', icon: 'el-icon-delete', permission: 'dnsr1:domain:record:remove', disabled: none }
      ].filter(item => !['manual-policy', 'review-on', 'review-off', 'cdn-on', 'cdn-off'].includes(item.command))
    },
    deletedBatchActions() {
      const none = this.selectedRecordIds.length === 0
      return [
        { command: 'sync-deleted', label: '同步删除状态', icon: 'el-icon-refresh-right', permission: 'dnsr1:domain:record:edit', disabled: none }
      ]
    },
    selectedUserName() {
      const userId = this.form && this.form.userId
      if (userId === undefined || userId === null || userId === '') return ''
      const user = (this.userOptions || []).find(item => String(item.userId) === String(userId)) || this.selectedUser
      return user && user.userName ? user.userName : ''
    }
  },
  created() {
    this.syncTabFromRoute()
    if (this.$route.query.userId) {
      this.routeUserId = this.$route.query.userId
      this.queryParams.userName = String(this.routeUserId)
    }
    this.loadOptions()
    if (this.routeUserId) {
      this.loadUserById(this.routeUserId)
    }
    this.getList()
  },
  watch: {
    '$route.query.tab'() {
      this.syncTabFromRoute()
      this.getList()
    }
  },
  methods: {
    isFeatureEnabled,
    optionLabel,
    optionType,
    parseTime,
    syncTabFromRoute() {
      // The menu adds ?tab=; a plain address still has to open its own list.
      const { query, path } = this.$route
      const deleted = query.tab ? query.tab === 'deleted' : path.includes('/deleted-records')
      this.activeTab = deleted ? 'deleted' : 'active'
    },
    sslStatusText(row) {
      if (Number(row.riskDetectionEnabled || 0) !== 1) return '未开启'
      const enabled = Number(row.sslEnabled || 0) === 1
      const status = row.sslStatus
      const enabledMap = { OFF: '未开启', QUEUED: '队列中', RUNNING: '应用中', MATCHED: '已预匹配', SYNCED: '已开启', FAILED: '失败', NO_CERT: '暂无证书' }
      const preloadMap = { QUEUED: '匹配中', RUNNING: '匹配中', MATCHED: '已预匹配', NO_CERT: '暂无证书', FAILED: '匹配失败' }
      return enabled ? (enabledMap[status] || status || '队列中') : (preloadMap[status] || '未开启')
    },
    sslStatusType(row) {
      if (Number(row.riskDetectionEnabled || 0) !== 1) return 'info'
      const status = row.sslStatus
      if (!status || status === 'OFF') return 'info'
      if (status === 'SYNCED' || status === 'MATCHED') return 'success'
      if (status === 'FAILED' || status === 'NO_CERT') return 'danger'
      if (status === 'QUEUED' || status === 'RUNNING') return 'warning'
      return 'warning'
    },
    loadOptions() {
      listDomain({ pageNum: 1, pageSize: 500, status: 0 }).then(response => {
        this.domainOptions = response.rows || []
      })
      listRecordType().then(response => {
        this.recordTypes = (response.data || []).filter(item => ['A', 'CNAME', 'AAAA'].indexOf(item.typeCode) > -1)
      })
    },
    loadUserById(userId) {
      return listUserSelect({ pageNum: 1, pageSize: 1, userId }).then(response => {
        const rows = response.rows || []
        this.mergeUserOptions(rows)
        if (rows.length && this.form && String(this.form.userId) === String(userId)) {
          this.selectedUser = rows[0]
        }
      })
    },
    loadDefaultAdminUser() {
      if (this.form.userId) return Promise.resolve()
      this.userLoading = true
      return listUserSelect({ pageNum: 1, pageSize: 10, userName: 'admin' }).then(response => {
        const rows = response.rows || []
        this.mergeUserOptions(rows)
        const admin = rows.find(item => item.userName === 'admin') || rows[0]
        if (admin) {
          this.selectUserFromPicker(admin, false)
        }
      }).finally(() => {
        this.userLoading = false
      })
    },
    mergeUserOptions(rows) {
      const merged = this.userOptions.slice()
      ;(rows || []).forEach(row => {
        if (!row || row.userId === undefined || row.userId === null) return
        const index = merged.findIndex(item => String(item.userId) === String(row.userId))
        if (index === -1) {
          merged.push(row)
        } else {
          merged.splice(index, 1, Object.assign({}, merged[index], row))
        }
      })
      this.userOptions = merged
    },
    handleUserPickerShow() {
      if (!this.userPickerList.length) {
        this.getUserPickerList()
      }
    },
    getUserPickerList() {
      const query = Object.assign({}, this.userPickerQuery)
      this.userLoading = true
      return listUserSelect(query).then(response => {
        const rows = response.rows || []
        this.userPickerList = rows
        this.userPickerTotal = response.total || 0
        this.mergeUserOptions(rows)
      }).finally(() => {
        this.userLoading = false
      })
    },
    handleUserPickerQuery() {
      this.userPickerQuery.pageNum = 1
      this.getUserPickerList()
    },
    resetUserPickerQuery() {
      this.userPickerQuery = {
        pageNum: 1,
        pageSize: 10,
        userName: undefined,
        email: undefined,
        accountStatus: undefined
      }
      this.getUserPickerList()
    },
    handleUserPickerSizeChange(size) {
      this.userPickerQuery.pageSize = size
      this.userPickerQuery.pageNum = 1
      this.getUserPickerList()
    },
    handleUserPickerCurrentChange(page) {
      this.userPickerQuery.pageNum = page
      this.getUserPickerList()
    },
    selectUserFromPicker(row, closePicker = true) {
      if (!row || row.userId === undefined || row.userId === null) return
      this.form.userId = Number(row.userId)
      this.selectedUser = row
      this.mergeUserOptions([row])
      if (closePicker) {
        this.userPickerVisible = false
      }
      this.$nextTick(() => {
        if (this.$refs.form) {
          this.$refs.form.validateField('userId')
        }
      })
    },
    userStatusText(status) {
      return String(status) === '1' ? '停用' : '正常'
    },
    userStatusType(status) {
      return String(status) === '1' ? 'danger' : 'success'
    },
    buildDomainOpenUrl(value) {
      const text = String(value || '').trim()
      if (!text || text.indexOf('*') > -1 || /\s/.test(text)) return ''
      if (/^https?:\/\//i.test(text)) return text
      return 'http://' + text
    },
    openDomain(value) {
      const url = this.buildDomainOpenUrl(value)
      if (!url) return
      const win = window.open(url, '_blank')
      if (win) {
        win.opener = null
      }
    },
    openPauseReason(row) {
      this.pauseReasonDetail = {
        fqdn: row && row.fqdn,
        pauseReason: this.recordPauseReason(row)
      }
      this.pauseEvidence = {}
      this.pauseEvidenceError = ''
      this.pauseReasonOpen = true
      if (!isFeatureEnabled('riskControl')) return
      if (!row || !row.id) return
      this.pauseEvidenceLoading = true
      getAdminPauseEvidence(row.id).then(response => {
        this.pauseEvidence = (response && response.data) || {}
      }).catch(error => {
        this.pauseEvidenceError = (error && error.msg) || '请稍后重试，暂停原因仍可正常查看。'
      }).finally(() => {
        this.pauseEvidenceLoading = false
      })
    },
    recordUserText(row) {
      if (row && row.userName) return row.userName
      if (row && row.userId !== undefined && row.userId !== null && row.userId !== '') return '用户ID:' + row.userId
      return '未匹配用户'
    },
    recordPauseReason(row) {
      if (!row) return ''
      const pauseReason = String(row.pauseReason || '').trim()
      if (pauseReason) return pauseReason
      if (this.activeTab !== 'deleted') return ''
      return this.legacyRemarkReason(row.remark)
    },
    legacyRemarkReason(remark) {
      const text = String(remark || '').trim()
      if (!text) return ''
      const cleaned = text
        .replace(/(^|；)legacy_dns_record_id=\d+/g, '')
        .replace(/；{2,}/g, '；')
        .replace(/^；|；$/g, '')
        .trim()
      return cleaned
    },
    getList() {
      this.loading = true
      const api = this.activeTab === 'deleted' ? listDeletedAdminDnsRecord : listAdminDnsRecord
      api(this.queryParams).then(response => {
        this.recordList = response.rows || []
        this.total = response.total || 0
        this.selectedRecords = []
        this.selectedRecordIds = []
        this.loading = false
      }).catch(() => {
        this.loading = false
      })
    },
    async handleExport() {
      const api = this.activeTab === 'deleted' ? listDeletedAdminDnsRecord : listAdminDnsRecord
      const rows = await loadPagedRows(api, this.queryParams)
      exportRowsToExcel({
        fileName: `${this.activeTab === 'deleted' ? '删除解析列表' : '解析列表'}_${this.parseTime(new Date(), '{y}{m}{d}{h}{i}{s}')}.xlsx`,
        sheetName: this.activeTab === 'deleted' ? '删除解析' : '解析列表',
        columns: [
          { label: '解析ID', value: row => row.id },
          { label: '用户', value: row => this.recordUserText(row) },
          { label: '域名', value: row => row.fqdn || '' },
          { label: '解析类型', value: row => row.recordType || '' },
          { label: '解析值', value: row => row.recordValue || '' },
          { label: '状态', value: row => this.optionLabel(this.recordStatusOptions, row.status) },
          // { label: 'CDN检测', value: row => this.optionLabel(this.yesNoOptions, row.riskDetectionEnabled) },
          // { label: 'AI检测', value: row => this.optionLabel(this.yesNoOptions, row.reviewEnabled) },
          { label: 'SSL', value: row => this.sslStatusText(row) },
          { label: '同步', value: row => this.formatSyncStatus(row.syncStatus) },
          { label: '暂停原因', value: row => this.recordPauseReason(row) },
          { label: '到期时间', value: row => this.parseTime(row.expireTime) },
          { label: '删除时间', value: row => this.parseTime(row.updateTime) }
        ],
        rows
      })
      this.$modal.msgSuccess('解析列表已导出')
    },
    handleTabChange() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.resetForm('queryForm')
      if (this.$route.query.userId) {
        this.routeUserId = this.$route.query.userId
        this.queryParams.userName = String(this.routeUserId)
      }
      this.handleQuery()
    },
    handleSelectionChange(selection) {
      this.selectedRecords = selection
      this.selectedRecordIds = selection.map(item => item.id)
    },
    resetFormData() {
      this.selectedUser = null
      this.form = {
        userId: this.routeUserId ? Number(this.routeUserId) : undefined,
        domainId: undefined,
        hostRecord: '',
        recordType: 'A',
        recordValue: '',
        ttl: 600,
        status: 0,
        riskDetectionEnabled: 1,
        reviewEnabled: 1,
        validityCycle: '1m',
        expireTime: undefined,
        pauseReason: '',
        remark: ''
      }
      this.applyValidityCycle()
      this.resetForm('form')
    },
    openAdd() {
      this.resetFormData()
      this.title = '新增解析'
      this.open = true
      if (this.form.userId) {
        this.loadUserById(this.form.userId)
      } else {
        this.loadDefaultAdminUser()
      }
    },
    openEdit(row) {
      this.resetFormData()
      this.form = Object.assign({}, row)
      this.mergeUserOptions([{ userId: row.userId, userName: row.userName }])
      this.form.validityCycle = this.detectValidityCycle(row.expireTime)
      this.form.remark = sanitizeLegacyText(this.form.remark)
      this.title = '编辑解析'
      this.open = true
    },
    handleDomainChange(domainId) {
      const domain = (this.domainOptions || []).find(item => String(item.id) === String(domainId))
      if (!domain) return
      this.form.riskDetectionEnabled = Number(domain.riskDetectionEnabled || 0) === 1 ? 1 : 0
      this.form.reviewEnabled = Number(domain.reviewEnabled || 0) === 1 ? 1 : 0
    },
    applyValidityCycle() {
      const option = this.validityOptions.find(item => item.value === this.form.validityCycle) || this.validityOptions[0]
      if (!option) return
      const date = new Date()
      date.setDate(date.getDate() + option.days)
      const pad = number => String(number).padStart(2, '0')
      this.form.expireTime = date.getFullYear() + '-' + pad(date.getMonth() + 1) + '-' + pad(date.getDate()) + ' ' +
        pad(date.getHours()) + ':' + pad(date.getMinutes()) + ':' + pad(date.getSeconds())
    },
    detectValidityCycle(expireTime) {
      if (!expireTime) return undefined
      const expire = new Date(String(expireTime).replace(/-/g, '/')).getTime()
      if (!Number.isFinite(expire)) return undefined
      const days = Math.round((expire - Date.now()) / 86400000)
      const option = this.validityOptions.reduce((best, item) => {
        if (!best) return item
        return Math.abs(item.days - days) < Math.abs(best.days - days) ? item : best
      }, null)
      return option ? option.value : undefined
    },
    submitForm() {
      if (this.formSubmitting) return
      this.$refs.form.validate(valid => {
        if (!valid) return
        const action = this.form.id ? updateAdminDnsRecord : addAdminDnsRecord
        const payload = Object.assign({}, this.form)
        delete payload.riskDetectionEnabled
        delete payload.reviewEnabled
        delete payload.validityCycle
        this.formSubmitting = true
        action(payload).then(() => {
          this.$modal.msgSuccess('保存成功，外部同步已加入队列')
          this.open = false
          this.getList()
        }).finally(() => {
          this.formSubmitting = false
        })
      })
    },
    openSsl(row) {
      if (Number(row.riskDetectionEnabled || 0) !== 1) {
        this.$modal.msgWarning('开启CDN检测后才能配置SSL')
        return
      }
      this.sslForm = {
        id: row.id,
        fqdn: row.fqdn,
        sslEnabled: Number(row.sslEnabled || 0),
        forceHttps: Number(row.forceHttps || 0)
      }
      this.sslPreview = {}
      this.sslOpen = true
      this.sslLoading = true
      previewAdminDnsRecordSsl(row.id).then(response => {
        this.sslPreview = response.data || {}
      }).finally(() => {
        this.sslLoading = false
      })
    },
    submitSsl() {
      if (this.sslForm.sslEnabled === 1 && !this.sslPreview.matched) {
        this.$modal.msgWarning(this.sslPreview.message || '暂无证书')
        return
      }
      this.sslSubmitting = true
      updateAdminDnsRecordSsl(this.sslForm.id, {
        sslEnabled: this.sslForm.sslEnabled,
        forceHttps: this.sslForm.forceHttps
      }).then(() => {
        this.$modal.msgSuccess('SSL配置已加入队列')
        this.sslOpen = false
        this.getList()
      }).finally(() => {
        this.sslSubmitting = false
      })
    },
    handleDelete(row) {
      const ids = row ? [row.id] : this.selectedRecordIds
      if (!ids.length) {
        this.$modal.msgWarning('请先勾选解析记录')
        return
      }
      const label = row ? '该解析记录' : '选中的 ' + ids.length + ' 条解析记录'
      this.$modal.confirm('确认删除' + label + '吗？删除会先进入删除队列，确认上游CDN和DNS清理成功后才进入删除列表。').then(() => {
        return Promise.all(ids.map(id => delAdminDnsRecord(id)))
      }).then(() => {
        this.$modal.msgSuccess('已加入删除队列，请关注同步状态')
        this.getList()
      }).catch(() => {})
    },
    handleDeletedSync(row) {
      if (!row || !row.id) return
      this.$modal.confirm('确认重新同步该删除记录吗？系统会检查上游聚合DNS，发现同名域名或解析会继续删除。').then(() => {
        return syncDeletedAdminDnsRecord(row.id)
      }).then(() => {
        this.$modal.msgSuccess('已加入上游清理队列')
        this.getList()
      }).catch(() => {})
    },
    handleSoftDelete(row) {
      if (!row || !row.id) return
      this.$modal.confirm('确认手动软删该解析吗？这只会把本地记录放入删除列表；上游残留需要在删除列表继续手动同步。').then(() => {
        return softDeleteAdminDnsRecord(row.id)
      }).then(() => {
        this.$modal.msgSuccess('已手动软删除')
        this.getList()
      }).catch(() => {})
    },
    handleCommand(command, row) {
      if (['manual-policy', 'review-on', 'review-off', 'cdn-on', 'cdn-off'].includes(command)) return
      if (command === 'pause') {
        this.pauseForm = { id: row.id, reason: row.pauseReason || '' }
        this.pauseOpen = true
      } else if (command === 'manual-policy') {
        this.manualPolicyRow = row
      } else if (command === 'resume') {
        this.$prompt('可以填写备注，方便以后核对。留空可直接恢复。', '恢复解析', {
          inputType: 'textarea',
          inputPlaceholder: '例如：已核实这是某小程序的售后入口',
          inputValidator: value => (value || '').trim().length <= 500 || '业务用途备注最多500字',
          confirmButtonText: '确认恢复',
          cancelButtonText: '取消'
        }).then(({ value }) => resumeAdminDnsRecord(row.id, { businessRemark: (value || '').trim() })).then(() => {
          this.$modal.msgSuccess('已恢复，同步已加入队列')
          this.getList()
        }).catch(() => {})
      } else if (command === 'cdn-on' || command === 'cdn-off') {
        const enabled = command === 'cdn-on' ? 1 : 0
        updateAdminDnsRecordRisk(row.id, { riskDetectionEnabled: enabled }).then(() => {
          this.$modal.msgSuccess(enabled ? '已开启CDN检测，同步已加入队列' : '已关闭CDN检测，同步已加入队列')
          this.getList()
        })
      } else if (command === 'review-on' || command === 'review-off') {
        const enabled = command === 'review-on' ? 1 : 0
        updateAdminDnsRecordReview(row.id, { reviewEnabled: enabled }).then(() => {
          this.$modal.msgSuccess(enabled ? '已开启AI检测' : '已关闭AI检测')
          this.getList()
        })
      } else if (command === 'soft-delete') {
        this.handleSoftDelete(row)
      }
    },
    handleBatchCommand(command) {
      if (['manual-policy', 'review-on', 'review-off', 'cdn-on', 'cdn-off'].includes(command)) return
      if (this.activeTab === 'deleted') {
        if (command === 'sync-deleted') {
          this.runRecordBatch('同步删除状态', id => syncDeletedAdminDnsRecord(id), '已批量加入上游清理队列')
        }
        return
      }
      if (command === 'pause') {
        this.openBatchPause()
      } else if (command === 'resume') {
        this.runRecordBatch('恢复解析', id => resumeAdminDnsRecord(id))
      } else if (command === 'cdn-on' || command === 'cdn-off') {
        const enabled = command === 'cdn-on' ? 1 : 0
        this.runRecordBatch(enabled ? '开启CDN检测' : '关闭CDN检测', id => updateAdminDnsRecordRisk(id, { riskDetectionEnabled: enabled }))
      } else if (command === 'review-on' || command === 'review-off') {
        const enabled = command === 'review-on' ? 1 : 0
        this.runRecordBatch(enabled ? '开启AI检测' : '关闭AI检测', id => updateAdminDnsRecordReview(id, { reviewEnabled: enabled }), 'AI检测已批量更新')
      } else if (command === 'sync-state') {
        this.runRecordBatch('同步解析状态', id => syncAdminDnsRecordState(id))
      } else if (command === 'soft-delete') {
        this.runRecordBatch('软删除', id => softDeleteAdminDnsRecord(id), '已批量软删除')
      } else if (command === 'delete') {
        this.handleDelete()
      }
    },
    openBatchPause() {
      if (!this.selectedRecordIds.length) {
        this.$modal.msgWarning('请先勾选解析记录')
        return
      }
      this.pauseForm = { ids: this.selectedRecordIds.slice(), reason: '' }
      this.pauseOpen = true
    },
    runRecordBatch(label, handler, doneMessage) {
      if (!this.selectedRecordIds.length) {
        this.$modal.msgWarning('请先勾选解析记录')
        return
      }
      this.$modal.confirm('确认对选中的 ' + this.selectedRecordIds.length + ' 条解析记录执行“' + label + '”吗？').then(() => {
        return Promise.all(this.selectedRecordIds.map(id => handler(id)))
      }).then(() => {
        this.$modal.msgSuccess(doneMessage || (label + '完成，同步已加入队列'))
        this.getList()
      }).catch(() => {})
    },
    submitPause() {
      this.$refs.pauseForm.validate(valid => {
        if (!valid) return
        const ids = this.pauseForm.ids || [this.pauseForm.id]
        Promise.all(ids.map(id => pauseAdminDnsRecord(id, { reason: this.pauseForm.reason }))).then(() => {
          this.$modal.msgSuccess('已暂停，同步已加入队列')
          this.pauseOpen = false
          this.getList()
        })
      })
    },
    formatSyncStatus(status) {
      const map = {
        LOCAL_ONLY: '本地',
        PENDING: '待同步',
        QUEUED: '队列中',
        RUNNING: '同步中',
        SYNCED: '已完成',
        FAILED: '失败',
        SKIPPED: '未启用'
      }
      return map[status] || status || '-'
    },
    syncStatusType(status) {
      const map = {
        LOCAL_ONLY: 'info',
        PENDING: 'warning',
        QUEUED: 'warning',
        RUNNING: '',
        SYNCED: 'success',
        FAILED: 'danger',
        SKIPPED: 'info'
      }
      return map[status] || 'info'
    },
    hasSyncError(row) {
      return String(row && row.syncStatus) === 'FAILED' && !!(row && row.syncError)
    },
    openSyncError(row) {
      this.$alert(row.syncError || '暂无同步错误详情', 'DNS同步失败', {
        confirmButtonText: '知道了',
        customClass: 'dnsr1-message-box',
        dangerouslyUseHTMLString: false
      })
    }
  }
}
</script>

<style scoped>
.record-page ::v-deep .el-tabs__nav-wrap::after {
  height: 1px;
}

.record-sync-cell {
  min-width: 0;
  display: flex;
  align-items: center;
}

.record-page ::v-deep .cell-reason.el-button--text {
  margin-left: 8px;
}

.ssl-cert-box {
  min-height: 64px;
}

.ssl-cert-info {
  line-height: 1.7;
}

.ssl-cert-name {
  font-weight: 600;
  color: var(--brand-text);
}

.ssl-cert-meta {
  color: var(--brand-muted);
  font-size: 13px;
}

.ssl-cert-domains {
  color: var(--brand-muted);
  font-size: 12px;
  word-break: break-all;
}

.ssl-progress {
  margin-top: 10px;
}

.ssl-progress-text {
  margin-top: 6px;
  color: var(--brand-muted);
  font-size: 12px;
}

.ssl-form-tip {
  margin-top: 6px;
  color: #e6a23c;
  font-size: 12px;
  line-height: 1.5;
}

.user-picker-input ::v-deep .el-input__inner {
  cursor: pointer;
}

.domain-open-link {
  max-width: 100%;
  padding: 0;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  border: 0;
  background: transparent;
  color: var(--brand-text);
  font: inherit;
  line-height: 1.4;
  cursor: pointer;
  vertical-align: middle;
}

.domain-open-link span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.domain-open-link i {
  flex: 0 0 auto;
  font-size: 13px;
}

.pause-reason-dialog {
  line-height: 1.7;
}

.pause-reason-domain {
  margin-bottom: 10px;
  color: var(--brand-text);
  font-weight: 600;
  word-break: break-all;
}

.pause-reason-body {
  max-height: 60vh;
  overflow: auto;
  padding: 12px 14px;
  border: 1px solid var(--console-line);
  border-radius: var(--r-md);
  background: var(--control-surface);
  color: var(--brand-text);
  white-space: pre-wrap;
  word-break: break-word;
}
</style>

<style>
.record-user-picker-popper {
  max-width: calc(100vw - 24px);
}

.record-user-picker .user-picker-query {
  margin-bottom: 8px;
}

.record-user-picker .user-picker-query .el-form-item {
  margin-right: 8px;
  margin-bottom: 8px;
}

.record-user-picker .user-picker-pagination {
  display: flex;
  justify-content: flex-end;
  padding-top: 10px;
}

@media (max-width: 768px) {
  .record-user-picker-popper {
    width: calc(100vw - 24px) !important;
    left: 12px !important;
  }

  .record-user-picker .user-picker-query .el-form-item {
    display: block;
    margin-right: 0;
  }

  .record-user-picker .user-picker-query .el-form-item__content {
    width: calc(100% - 58px);
  }

  .record-user-picker .user-picker-query .el-input,
  .record-user-picker .user-picker-query .el-select {
    width: 100% !important;
  }

  .record-user-picker .user-picker-pagination {
    justify-content: flex-start;
    overflow-x: auto;
  }
}
</style>
