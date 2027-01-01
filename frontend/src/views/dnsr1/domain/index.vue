<template>
  <div>
    <dnsr1-crud-page
      ref="crudPage"
      page-name="域名"
      :api="api"
      :query-fields="queryFields"
      :columns="columns"
      :form-fields="formFields"
      :defaults="defaults"
      :permissions="permissions"
      :toolbar-actions="toolbarActions"
      :batch-actions="batchActions"
    />

    <el-dialog title="从 DNS 服务商导入" :visible.sync="aggregateDialogOpen" width="820px" append-to-body>
      <el-form :inline="true" size="small">
        <el-form-item label="服务商">
          <el-select v-model="aggregateQuery.provider" :disabled="aggregateSyncLoading" @change="handleAggregateQuery">
            <el-option v-for="item in providers" :key="item.value" :label="item.label" :value="item.value" />
          </el-select>
        </el-form-item>
        <el-form-item><el-input v-model.trim="aggregateQuery.kw" clearable prefix-icon="el-icon-search" placeholder="筛选本页域名" /></el-form-item>
        <el-button size="small" :loading="aggregateLoading" icon="el-icon-refresh" @click="loadAggregateDomains">刷新</el-button>
      </el-form>
      <p v-if="aggregateQuery.provider==='cf'">Cloudflare 不支持暂停记录。到期需立即停用的业务请使用其他服务商。</p>
      <el-table v-loading="aggregateLoading" :data="filteredAggregateDomains" height="340" @selection-change="aggregateSelection = $event">
        <el-table-column type="selection" width="50" />
        <el-table-column prop="name" label="域名" min-width="180" />
        <el-table-column label="供应商" min-width="155"><template slot-scope="{row}">{{ (providers.find(p => p.value === aggregateQuery.provider) || {}).label }}</template></el-table-column>
        <el-table-column v-if="aggregateQuery.provider.startsWith('php:')" label="供应商记录" width="130">
          <template slot-scope="{row}"><el-button type="text" icon="el-icon-view" @click="inspect(row, 'records', 0)">查看解析</el-button></template>
        </el-table-column>
        <el-table-column v-if="['tx','cf'].includes(aggregateQuery.provider)" label="SSL 证书" width="124">
          <template slot-scope="{row}"><el-button type="text" icon="el-icon-lock" @click="showCerts(row, 0)">查看证书</el-button></template>
        </el-table-column>
      </el-table>
      <div slot="footer" class="import-footer">
        <el-button size="small" :disabled="aggregateLoading || aggregateSyncLoading || aggregateQuery.pageNum === 1" @click="aggregateQuery.pageNum--; loadAggregateDomains()">上一页</el-button>
        第 {{ aggregateQuery.pageNum }} 页
        <el-button size="small" :disabled="aggregateLoading || aggregateSyncLoading || aggregateDomains.length < 20" @click="aggregateQuery.pageNum++; loadAggregateDomains()">下一页</el-button>
        <el-button type="primary" icon="el-icon-download" :disabled="aggregateLoading || !aggregateSelection.length" :loading="aggregateSyncLoading" @click="handleSyncAggregateDomains">导入所选（{{ aggregateSelection.length }}）</el-button>
      </div>
    </el-dialog>
    <el-dialog :title="'SSL 证书 · ' + certZone.name" :visible.sync="certOpen" width="740px" append-to-body>
      <el-table v-loading="certLoading" :data="certs">
        <el-table-column prop="domain" label="主域名" min-width="150" />
        <el-table-column prop="issuer" label="颁发机构" />
        <el-table-column prop="status" label="状态" />
        <el-table-column prop="expires" label="到期时间" min-width="150" />
      </el-table>
      <div v-if="certZone.id && certZone.id.startsWith('rd:tx:')" slot="footer">
        <el-button :disabled="certLoading || !certOffset" @click="showCerts(certZone,certOffset-20)">上一页</el-button>
        <el-button :disabled="certLoading || certs.length<20" @click="showCerts(certZone,certOffset+20)">下一页</el-button>
      </div>
    </el-dialog>

    <el-dialog :title="'供应商记录 · ' + inspected.name" :visible.sync="inspectOpen" width="850px" append-to-body>
      <el-radio-group v-model="inspectOp" size="small" :disabled="inspectBusy" @change="inspect(inspected, $event, 0)">
        <el-radio-button label="records">解析记录</el-radio-button>
        <el-radio-button label="lines">解析线路</el-radio-button>
        <el-radio-button label="ttl">最小 TTL</el-radio-button>
        <el-radio-button label="logs">操作日志</el-radio-button>
      </el-radio-group>
      <div v-loading="inspectBusy" style="min-height:120px;margin-top:16px">
        <el-table v-if="inspectOp === 'records'" :data="(inspectData || {}).list || []" max-height="380">
          <el-table-column prop="host" label="主机" />
          <el-table-column prop="type" label="类型" width="80" />
          <el-table-column prop="value" label="记录值" min-width="180" />
          <el-table-column prop="line" label="线路" />
          <el-table-column prop="ttl" label="TTL" />
        </el-table>
        <div v-else-if="inspectOp === 'ttl' && inspectData != null">{{ inspectData }} 秒</div>
        <pre v-else-if="inspectData" style="white-space:pre-wrap;overflow-wrap:anywhere;max-height:360px;overflow:auto">{{ JSON.stringify(inspectData, null, 2) }}</pre>
        <p v-else-if="!inspectBusy">服务商未返回数据，部分接口可能不支持此功能。</p>
      </div>
      <div v-if="['records','logs'].includes(inspectOp)" slot="footer">
        <el-button :disabled="inspectBusy || !inspectPage" @click="inspect(inspected,inspectOp,inspectPage-1)">上一页</el-button>
        <el-button :disabled="inspectBusy || !inspectData || (inspectPage+1)*20 >= (inspectData.total || 0)" @click="inspect(inspected,inspectOp,inspectPage+1)">下一页</el-button>
      </div>
    </el-dialog>
    <el-dialog :title="batchDialogTitle" :visible.sync="batchDialogOpen" width="820px" append-to-body>
      <el-alert
        :title="'已选择 ' + batchForm.ids.length + ' 个域名；按左侧菜单分别设置，只会更新菜单中勾选的字段。'"
        type="info"
        show-icon
        :closable="false"
        class="mb16"
      />
      <div class="batch-apply-bar">
        <el-switch
          v-model="batchApplyAll"
          active-text="合并应用已勾选菜单"
          inactive-text="逐个菜单应用"
        />
        <span class="batch-apply-tip">{{ batchApplyAll ? '底部确认会一次提交所有菜单里的勾选字段' : '每个菜单右上角单独点“应用本菜单”' }}</span>
      </div>
      <div class="batch-editor-layout">
        <el-menu class="batch-editor-menu" :default-active="activeBatchMenu" @select="activeBatchMenu = $event">
          <el-menu-item v-for="item in batchMenus" :key="item.key" :index="item.key">
            <i :class="item.icon" />
            <span>{{ item.label }}</span>
            <el-tag v-if="countBatchMenuFields(item.key)" size="mini" type="primary">{{ countBatchMenuFields(item.key) }}</el-tag>
          </el-menu-item>
        </el-menu>
        <div class="batch-editor-panel">
          <div class="batch-panel-head">
            <div>
              <div class="batch-panel-title">{{ activeBatchMenuConfig.label }}</div>
              <div class="batch-panel-desc">{{ activeBatchMenuConfig.desc }}</div>
            </div>
            <el-button
              type="primary"
              plain
              size="mini"
              icon="el-icon-check"
              :disabled="batchApplyAll || !countBatchMenuFields(activeBatchMenu)"
              :loading="batchLoading"
              @click="submitBatchMenu(activeBatchMenu)"
            >应用本菜单</el-button>
          </div>
          <el-checkbox-group v-model="batchForm.fields" class="batch-field-row">
            <el-checkbox v-for="field in activeBatchMenuConfig.fields" :key="field" :label="field">
              {{ batchFieldLabel(field) }}
            </el-checkbox>
          </el-checkbox-group>
          <el-form :model="batchForm" label-width="120px" class="batch-setting-form">
            <el-row v-show="activeBatchMenu === 'filing'" :gutter="16">
              <el-col :xs="24" :sm="12">
                <el-form-item label="备案类型">
                  <el-select v-model="batchForm.filingType" :disabled="!batchFieldEnabled('filingType')" style="width:100%">
                    <el-option v-for="item in filingTypeOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
              <el-col :xs="24" :sm="12">
                <el-form-item label="微信状态">
                  <el-select v-model="batchForm.wxStatus" :disabled="!batchFieldEnabled('wxStatus')" style="width:100%">
                    <el-option v-for="item in blockStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
              <el-col :xs="24" :sm="12">
                <el-form-item label="微信权重">
                  <el-select v-model="batchForm.wxWeight" clearable :disabled="!batchFieldEnabled('wxWeight')" style="width:100%">
                    <el-option v-for="item in wxWeightOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
              <el-col :xs="24" :sm="12">
                <el-form-item label="QQ状态">
                  <el-select v-model="batchForm.qqStatus" :disabled="!batchFieldEnabled('qqStatus')" style="width:100%">
                    <el-option v-for="item in blockStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
            </el-row>
            <el-row v-show="activeBatchMenu === 'status'" :gutter="16">
              <el-col :xs="24" :sm="12"><el-form-item label="要求实名"><el-switch v-model="batchForm.requireRealName" :disabled="!batchFieldEnabled('requireRealName')" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
              <el-col :xs="24" :sm="12"><el-form-item label="共享解析权限"><el-switch v-model="batchForm.shared" :disabled="!batchFieldEnabled('shared')" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
              <el-col :xs="24" :sm="12">
                <el-form-item label="域名展示与新建">
                  <el-select v-model="batchForm.hiddenStatus" :disabled="!batchFieldEnabled('hiddenStatus')" style="width:100%">
                    <el-option v-for="item in hiddenStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
              <el-col :xs="24" :sm="12">
                <el-form-item label="启用状态">
                  <el-select v-model="batchForm.status" :disabled="!batchFieldEnabled('status')" style="width:100%">
                    <el-option v-for="item in domainStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
            </el-row>
            <el-row v-show="activeBatchMenu === 'risk'" :gutter="16">
              <el-col v-if="domainFieldEnabled('riskDetectionEnabled')" :xs="24" :sm="12"><el-form-item label="CDN检测"><el-switch v-model="batchForm.riskDetectionEnabled" :disabled="!batchFieldEnabled('riskDetectionEnabled')" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
              <el-col v-if="domainFieldEnabled('reviewEnabled')" :xs="24" :sm="12"><el-form-item label="AI大模型检查"><el-switch v-model="batchForm.reviewEnabled" :disabled="!batchFieldEnabled('reviewEnabled')" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
            </el-row>
            <el-row v-show="activeBatchMenu === 'price'" :gutter="16">
              <el-col :xs="24" :sm="12">
                <el-form-item label="价格模式">
                  <el-select v-model="batchForm.priceMode" :disabled="!batchFieldEnabled('priceMode')" style="width:100%" @change="applyTemplateToBatch">
                    <el-option v-for="item in priceModeOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
              <el-col :xs="24" :sm="12">
                <el-form-item label="折扣模板">
                  <el-select v-model="batchForm.discountTemplateId" :disabled="!batchFieldEnabled('discountTemplateId')" style="width:100%" @change="handleBatchTemplateSelection">
                    <el-option v-for="item in discountTemplateOptions" :key="item.value" :label="item.label" :value="item.value" />
                  </el-select>
                </el-form-item>
              </el-col>
              <el-col :xs="24" :sm="6"><el-form-item label="月付价格"><el-input-number v-model="batchForm.monthlyPoints" :disabled="!batchFieldEnabled('monthlyPoints')" :min="0" :precision="0" controls-position="right" style="width:100%" @change="applyTemplateToBatch" /></el-form-item></el-col>
              <el-col :xs="24" :sm="6"><el-form-item label="季付价格"><el-input-number v-model="batchForm.quarterlyPoints" :disabled="!batchFieldEnabled('quarterlyPoints')" :min="0" :precision="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
              <el-col :xs="24" :sm="6"><el-form-item label="半年付价格"><el-input-number v-model="batchForm.semiannualPoints" :disabled="!batchFieldEnabled('semiannualPoints')" :min="0" :precision="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
              <el-col :xs="24" :sm="6"><el-form-item label="年付价格"><el-input-number v-model="batchForm.yearlyPoints" :disabled="!batchFieldEnabled('yearlyPoints')" :min="0" :precision="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
            </el-row>
          </el-form>
        </div>
      </div>
      <div slot="footer" class="dialog-footer">
        <el-button v-if="batchApplyAll" type="primary" :loading="batchLoading" @click="submitBatchSetting">应用全部已勾选菜单</el-button>
        <el-button v-else type="primary" plain :loading="batchLoading" @click="submitBatchMenu(activeBatchMenu)">应用当前菜单</el-button>
        <el-button @click="batchDialogOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="新增域名模板" :visible.sync="templateOpen" width="760px" append-to-body>
      <el-alert
        title="模板只影响之后新增的域名；已存在域名可在编辑页单独改月付、季付、半年付、年付价格。"
        type="info"
        show-icon
        :closable="false"
        class="mb16"
      />
      <el-form :model="templateForm" label-width="140px">
        <el-row :gutter="16">
          <el-col :xs="24" :sm="12">
            <el-form-item label="备案类型">
              <el-select v-model="templateForm.filingType" style="width:100%">
                <el-option v-for="item in filingTypeOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :sm="12">
            <el-form-item label="要求实名"><el-switch v-model="templateForm.requireRealName" :active-value="1" :inactive-value="0" /></el-form-item>
          </el-col>
          <el-col v-if="domainFieldEnabled('riskDetectionEnabled')" :xs="24" :sm="12"><el-form-item label="默认CDN检测"><el-switch v-model="templateForm.riskDetectionEnabled" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
          <el-col v-if="domainFieldEnabled('reviewEnabled')" :xs="24" :sm="12"><el-form-item label="AI大模型检查"><el-switch v-model="templateForm.reviewEnabled" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
          <el-col :xs="24" :sm="12"><el-form-item label="共享解析权限"><el-switch v-model="templateForm.shared" :active-value="1" :inactive-value="0" /></el-form-item></el-col>
          <el-col :xs="24" :sm="12">
            <el-form-item label="域名展示与新建">
              <el-select v-model="templateForm.hiddenStatus" style="width:100%">
                <el-option v-for="item in hiddenStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :sm="12">
            <el-form-item label="启用状态">
              <el-select v-model="templateForm.status" style="width:100%">
                <el-option v-for="item in domainStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :sm="12">
            <el-form-item label="微信状态">
              <el-select v-model="templateForm.wxStatus" style="width:100%">
                <el-option v-for="item in blockStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :sm="12">
            <el-form-item label="QQ状态">
              <el-select v-model="templateForm.qqStatus" style="width:100%">
                <el-option v-for="item in blockStatusOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :sm="12">
            <el-form-item label="价格模式">
              <el-select v-model="templateForm.priceMode" style="width:100%" @change="applyTemplateToDefaultsForm">
                <el-option v-for="item in priceModeOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :sm="12">
            <el-form-item label="默认折扣模板">
              <el-select v-model="templateForm.discountTemplateId" style="width:100%" @change="handleTemplateSelection(templateForm)">
                <el-option v-for="item in discountTemplateOptions" :key="item.value" :label="item.label" :value="item.value" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :sm="12"><el-form-item label="月付价格"><el-input-number v-model="templateForm.monthlyPoints" :min="0" :precision="0" controls-position="right" style="width:100%" @change="applyTemplateToDefaultsForm" /></el-form-item></el-col>
          <el-col :xs="24" :sm="12"><el-form-item label="季付价格"><el-input-number v-model="templateForm.quarterlyPoints" :min="0" :precision="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :sm="12"><el-form-item label="半年付价格"><el-input-number v-model="templateForm.semiannualPoints" :min="0" :precision="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :sm="12"><el-form-item label="年付价格"><el-input-number v-model="templateForm.yearlyPoints" :min="0" :precision="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
        </el-row>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" icon="el-icon-check" :loading="templateSaving" @click="saveDomainTemplate">保存模板</el-button>
        <el-button @click="templateOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="折扣模板" :visible.sync="discountTemplateOpen" width="880px" append-to-body>
      <el-form :model="discountTemplateForm" label-width="110px" class="discount-template-form">
        <el-row :gutter="16">
          <el-col :xs="24" :sm="12"><el-form-item label="模板名称"><el-input v-model="discountTemplateForm.templateName" placeholder="例如 春节活动" /></el-form-item></el-col>
          <el-col :xs="24" :sm="12"><el-form-item label="活动名称"><el-input v-model="discountTemplateForm.activityName" placeholder="例如 2026春节" /></el-form-item></el-col>
          <el-col :xs="24" :sm="6"><el-form-item label="月付折扣"><el-input-number v-model="discountTemplateForm.monthlyRate" :min="0.01" :max="1" :step="0.01" :precision="2" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :sm="6"><el-form-item label="季付折扣"><el-input-number v-model="discountTemplateForm.quarterlyRate" :min="0.01" :max="1" :step="0.01" :precision="2" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :sm="6"><el-form-item label="半年付折扣"><el-input-number v-model="discountTemplateForm.semiannualRate" :min="0.01" :max="1" :step="0.01" :precision="2" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :sm="6"><el-form-item label="年付折扣"><el-input-number v-model="discountTemplateForm.yearlyRate" :min="0.01" :max="1" :step="0.01" :precision="2" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :sm="8"><el-form-item label="状态"><el-select v-model="discountTemplateForm.status" style="width:100%"><el-option label="启用" value="0" /><el-option label="停用" value="1" /></el-select></el-form-item></el-col>
          <el-col :xs="24" :sm="8"><el-form-item label="排序"><el-input-number v-model="discountTemplateForm.sortOrder" :min="0" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :sm="8" class="template-form-actions">
            <el-button type="primary" icon="el-icon-check" :loading="discountTemplateSaving" @click="saveDiscountTemplate">保存模板</el-button>
            <el-button @click="resetDiscountTemplateForm">清空</el-button>
          </el-col>
          <el-col :span="24"><el-form-item label="备注"><el-input v-model="discountTemplateForm.remark" type="textarea" :rows="2" /></el-form-item></el-col>
        </el-row>
      </el-form>
      <el-table v-loading="discountTemplateLoading" :data="discountTemplates" size="small">
        <el-table-column prop="templateName" label="模板名称" min-width="140" />
        <el-table-column prop="activityName" label="活动" min-width="120" />
        <el-table-column label="月付" width="90" align="center"><template slot-scope="scope">{{ percentText(scope.row.monthlyRate) }}</template></el-table-column>
        <el-table-column label="季付" width="90" align="center"><template slot-scope="scope">{{ percentText(scope.row.quarterlyRate) }}</template></el-table-column>
        <el-table-column label="半年付" width="90" align="center"><template slot-scope="scope">{{ percentText(scope.row.semiannualRate) }}</template></el-table-column>
        <el-table-column label="年付" width="90" align="center"><template slot-scope="scope">{{ percentText(scope.row.yearlyRate) }}</template></el-table-column>
        <el-table-column prop="status" label="状态" width="90" align="center">
          <template slot-scope="scope"><el-tag :type="scope.row.status === '0' ? 'success' : 'info'">{{ scope.row.status === '0' ? '启用' : '停用' }}</el-tag></template>
        </el-table-column>
        <el-table-column prop="sortOrder" label="排序" width="80" align="center" />
        <el-table-column label="操作" width="150" align="center">
          <template slot-scope="scope">
            <el-button type="text" size="mini" icon="el-icon-edit" @click="editDiscountTemplate(scope.row)">编辑</el-button>
            <el-button class="is-danger-link" type="text" size="mini" icon="el-icon-delete" @click="removeDiscountTemplate(scope.row)">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div slot="footer" class="dialog-footer">
        <el-button @click="discountTemplateOpen = false">关 闭</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { dnsAccounts, pluginCatalog, pluginAction } from '@/api/dnsr1/systemConfig'
import { isFeatureEnabled } from '@/utils/featureFlags'
import Dnsr1CrudPage from '../components/Dnsr1CrudPage'
import { blockStatusOptions, domainStatusOptions, filingTypeOptions as defaultFilingTypeOptions, hiddenStatusOptions, yesNoOptions } from '../components/options'
import {
  listDomain,
  addDomain,
  updateDomain,
  batchUpdateDomain,
  delDomain,
  listDiscountTemplate,
  addDiscountTemplate,
  updateDiscountTemplate,
  delDiscountTemplate,
  listDomainTag,
  listProviderCertificates,
  fetchAggregateDomainList,
  syncAggregateDomainList
} from '@/api/dnsr1/domain'
import { listMemberGroup } from '@/api/dnsr1/userTenant'
import { getSystemConfig, saveSystemConfig } from '@/api/dnsr1/systemConfig'

const PRICE_MODE_OPTIONS = [
  { label: '自定义周期价格', value: 'CUSTOM' },
  { label: '按折扣模板自动算', value: 'TEMPLATE' }
]

const WX_WEIGHT_OPTIONS = [
  { label: '未设置', value: '' },
  { label: '权 9', value: '9' },
  { label: '权 8', value: '8' },
  { label: '权 7', value: '7' },
  { label: '权 6', value: '6' },
  { label: '权 5', value: '5' },
  { label: '权 4', value: '4' },
  { label: '权 3', value: '3' },
  { label: '权 2', value: '2' },
  { label: '权 1', value: '1' },
  { label: '权 0', value: '0' },
  { label: '权 -0', value: '-0' },
  { label: '权 -1', value: '-1' },
  { label: '权 -2', value: '-2' },
  { label: '权 -3', value: '-3' },
  { label: '权 -4', value: '-4' },
  { label: '权 -5', value: '-5' },
  { label: '权 -6', value: '-6' },
  { label: '权 -7', value: '-7' },
  { label: '权 -8', value: '-8' },
  { label: '权 -9', value: '-9' }
]

const BATCH_FIELD_LABELS = {
  filingType: '备案类型',
  wxStatus: '微信状态',
  wxWeight: '微信权重',
  qqStatus: 'QQ状态',
  requireRealName: '实名状态',
  shared: '共享解析权限',
  hiddenStatus: '域名展示与新建',
  status: '启用状态',
  riskDetectionEnabled: 'CDN检测',
  reviewEnabled: 'AI大模型检查',
  priceMode: '价格模式',
  discountTemplateId: '折扣模板',
  monthlyPoints: '月付价格',
  quarterlyPoints: '季付价格',
  semiannualPoints: '半年付价格',
  yearlyPoints: '年付价格'
}

const BATCH_MENUS = [
  {
    key: 'filing',
    label: '备案与访问',
    icon: 'el-icon-price-tag',
    desc: '设置备案类型，以及微信/QQ 拦截状态。',
    fields: ['filingType', 'wxStatus', 'wxWeight', 'qqStatus']
  },
  {
    key: 'status',
    label: '状态开关',
    icon: 'el-icon-switch-button',
    desc: '隐藏后所有用户都不能在域名目录中看到或新建解析；已有解析继续有效。共享权限另控制新建与编辑。',
    fields: ['requireRealName', 'shared', 'hiddenStatus', 'status']
  },
  {
    key: 'risk',
    label: '检测设置',
    icon: 'el-icon-view',
    desc: '设置已开放的检测选项。',
    fields: ['riskDetectionEnabled', 'reviewEnabled']
  },
  {
    key: 'price',
    label: '价格折扣',
    icon: 'el-icon-money',
    desc: '设置价格模式、折扣模板，以及月付/季付/年付价格。',
    fields: ['priceMode', 'discountTemplateId', 'monthlyPoints', 'quarterlyPoints', 'semiannualPoints', 'yearlyPoints']
  }
]

const DEFAULT_BATCH_FORM = {
  ids: [],
  fields: [],
  filingType: 0,
  requireRealName: 0,
  riskDetectionEnabled: 1,
  reviewEnabled: 0,
  shared: 1,
  hiddenStatus: 0,
  status: 0,
  wxStatus: 0,
  wxWeight: '',
  qqStatus: 0,
  priceMode: 'CUSTOM',
  discountTemplateId: 0,
  monthlyPoints: undefined,
  quarterlyPoints: undefined,
  semiannualPoints: undefined,
  yearlyPoints: undefined
}

const DEFAULT_DISCOUNT_TEMPLATE = {
  templateName: '',
  activityName: '',
  monthlyRate: 1,
  quarterlyRate: 0.95,
  semiannualRate: 0.9,
  yearlyRate: 0.85,
  status: '0',
  sortOrder: 0,
  tenantId: 0,
  remark: ''
}

const DEFAULT_TEMPLATE = {
  providerType: 0,
  filingType: 0,
  groupId: 0,
  hiddenStatus: 0,
  requireRealName: 0,
  riskDetectionEnabled: 1,
  reviewEnabled: 0,
  shared: 1,
  wxStatus: 0,
  wxWeight: '',
  qqStatus: 0,
  status: 0,
  sortOrder: 0,
  tenantId: 0,
  priceMode: 'CUSTOM',
  discountTemplateId: 0,
  monthlyPoints: 0,
  quarterlyPoints: undefined,
  semiannualPoints: undefined,
  yearlyPoints: undefined,
  discountEnabled: 1,
  discountRate: 0.9
}

export default {
  name: 'Dnsr1Domain',
  components: { Dnsr1CrudPage },
  data() {
    const groupOptions = [{ label: '全部会员组', value: 0 }]
    const filingTypeOptions = defaultFilingTypeOptions.slice()
    const discountTemplateOptions = [{ label: '不使用模板', value: 0 }]
    return {
      groupOptions,
      filingTypeOptions,
      discountTemplateOptions,
      api: { list: listDomain, add: data => addDomain(this.domainPayload(data)),
        update: data => updateDomain(this.domainPayload(data)), remove: delDomain },
      permissions: { add: 'dnsr1:domain:add', edit: 'dnsr1:domain:edit', remove: 'dnsr1:domain:remove' },
      aggregateDialogOpen: false,
      aggregateLoading: false,
      aggregateSyncLoading: false,
      aggregateDomains: [],
      aggregateSelection: [],
      inspectOpen: false, inspectBusy: false, inspected: {}, inspectData: null, inspectPage: 0, inspectOp: 'records',
      requestNo: 0, certOpen: false, certZone: {}, certs: [], certLoading: false, certOffset: 0, certNo: 0,
      providers: [],
      aggregateQuery: {
        pageNum: 1,
        pageSize: 20,
        kw: '',
        provider: ''
      },
      blockStatusOptions,
      wxWeightOptions: WX_WEIGHT_OPTIONS,
      hiddenStatusOptions,
      domainStatusOptions,
      yesNoOptions,
      priceModeOptions: PRICE_MODE_OPTIONS,
      batchMenus: BATCH_MENUS.map(menu => ({
        ...menu,
        fields: menu.fields.filter(field => this.domainFieldEnabled(field))
      })).filter(menu => menu.fields.length),
      activeBatchMenu: 'filing',
      batchApplyAll: false,
      batchDialogOpen: false,
      batchLoading: false,
      batchContext: null,
      batchForm: Object.assign({}, DEFAULT_BATCH_FORM),
      discountTemplateOpen: false,
      discountTemplateLoading: false,
      discountTemplateSaving: false,
      discountTemplates: [],
      discountTemplateForm: Object.assign({}, DEFAULT_DISCOUNT_TEMPLATE),
      templateOpen: false,
      templateSaving: false,
      templateForm: Object.assign({}, DEFAULT_TEMPLATE),
      defaults: Object.assign({}, DEFAULT_TEMPLATE),
      queryFields: [
        { prop: 'domainName', label: '域名' },
        { prop: 'groupId', advanced: true, label: '域名会员组', type: 'select', options: groupOptions },
        { prop: 'filingType', advanced: true, label: '备案类型', type: 'select', options: filingTypeOptions },
        { prop: 'hiddenStatus', advanced: true, label: '展示与新建', type: 'select', options: hiddenStatusOptions },
        { prop: 'status', label: '状态', type: 'select', options: domainStatusOptions }
      ],
      columns: [
        { prop: 'domainName', label: '域名', minWidth: 170 },
        { prop: 'groupName', label: '可用会员组', width: 130 },
        { prop: 'filingType', label: '备案类型', type: 'tag', options: filingTypeOptions, minWidth: 130 },
        { prop: 'filingNumber', advanced: true, label: '备案号', minWidth: 150 },
        { prop: 'requireRealName', label: '需实名', type: 'tag', options: yesNoOptions, width: 90 },
        { prop: 'riskDetectionEnabled', label: '默认CDN', type: 'tag', options: yesNoOptions, width: 100 },
        { prop: 'reviewEnabled', label: 'AI检查', type: 'tag', options: yesNoOptions, width: 90 },
        { prop: 'hiddenStatus', label: '展示与新建', type: 'tag', options: hiddenStatusOptions, width: 100 },
        { prop: 'wxStatus', advanced: true, label: '微信状态', type: 'tag', options: blockStatusOptions, width: 100 },
        { prop: 'wxWeight', advanced: true, label: '微信权重', width: 90 },
        { prop: 'qqStatus', advanced: true, label: 'QQ状态', type: 'tag', options: blockStatusOptions, width: 100 },
        { prop: 'status', label: '状态', type: 'tag', options: domainStatusOptions, width: 90 },
        { prop: 'sortOrder', advanced: true, label: '排序', width: 80 }
      ].filter(item => this.domainFieldEnabled(item.prop)),
      formFields: [
        { prop: 'domainName', label: '域名', required: true },
        { prop: 'aggregateDomainId', label: '上游域名 ID' },
        { prop: 'groupId', label: '域名会员组', type: 'select', options: groupOptions },
        { prop: 'filingType', label: '备案类型', type: 'select', options: filingTypeOptions },
        { prop: 'filingNumber', label: '备案号' },
        { prop: 'priceMode', label: '价格模式', type: 'select', options: PRICE_MODE_OPTIONS, change: form => this.applyTemplateToForm(form) },
        { prop: 'discountTemplateId', label: '折扣模板', type: 'select', options: discountTemplateOptions, change: form => this.handleTemplateSelection(form) },
        { prop: 'monthlyPoints', label: '月付价格', type: 'number', precision: 0, change: form => this.applyTemplateToForm(form) },
        { prop: 'quarterlyPoints', label: '季付价格', type: 'number', precision: 0 },
        { prop: 'semiannualPoints', label: '半年付价格', type: 'number', precision: 0 },
        { prop: 'yearlyPoints', label: '年付价格', type: 'number', precision: 0 },
        { prop: 'requireRealName', label: '要求实名', type: 'switch' },
        { prop: 'riskDetectionEnabled', label: '默认CDN检测', type: 'switch' },
        { prop: 'hiddenStatus', label: '域名展示与新建', type: 'select', options: hiddenStatusOptions, tip: '隐藏后所有用户都看不到该域名，也不能新建解析；已有解析继续有效，仍可续费。共享权限开启时已有解析仍可编辑。' },
        { prop: 'reviewEnabled', label: '使用AI大模型检查', type: 'switch' },
        { prop: 'shared', label: '共享解析权限', type: 'switch', tip: '开启后用户可以创建和编辑解析；关闭后已有解析仍可续费，但用户不能新建、编辑或恢复解析。' },
        { prop: 'status', label: '状态', type: 'select', options: domainStatusOptions },
        { prop: 'wxStatus', advanced: true, label: '微信状态', type: 'select', options: blockStatusOptions },
        { prop: 'wxWeight', advanced: true, label: '微信权重', type: 'select', options: WX_WEIGHT_OPTIONS },
        { prop: 'qqStatus', advanced: true, label: 'QQ状态', type: 'select', options: blockStatusOptions },
        { prop: 'sortOrder', advanced: true, label: '排序', type: 'number', min: 0 },
        { prop: 'remark', advanced: true, label: '备注', type: 'textarea', span: 24 }
      ].filter(item => this.domainFieldEnabled(item.prop))
    }
  },
  computed: {
    filteredAggregateDomains() { return this.aggregateDomains.filter(row => row.name.includes(this.aggregateQuery.kw.toLowerCase())) },
    batchDialogTitle() {
      return '批量编辑 / 批量设置'
    },
    activeBatchMenuConfig() {
      return this.batchMenus.find(item => item.key === this.activeBatchMenu) || this.batchMenus[0]
    },
    batchActions() {
      return [
        { command: 'batch-settings', label: '批量编辑', icon: 'el-icon-edit', permission: 'dnsr1:domain:edit', handler: (ids, rows, ctx) => this.openBatchSettings(ids, ctx) },
        { command: 'batch-filing', label: '设置备案类型', icon: 'el-icon-document-checked', permission: 'dnsr1:domain:edit', handler: (ids, rows, ctx) => this.openBatchDialog('filingType', ids, ctx) },
        { command: 'batch-realname', label: '设置实名状态', icon: 'el-icon-user-solid', permission: 'dnsr1:domain:edit', handler: (ids, rows, ctx) => this.openBatchDialog('requireRealName', ids, ctx) },
        { command: 'batch-hidden', label: '设置列表显示', icon: 'el-icon-view', permission: 'dnsr1:domain:edit', handler: (ids, rows, ctx) => this.openBatchDialog('hiddenStatus', ids, ctx) },
        { command: 'batch-status', label: '设置启用状态', icon: 'el-icon-switch-button', permission: 'dnsr1:domain:edit', handler: (ids, rows, ctx) => this.openBatchDialog('status', ids, ctx) },
        { command: 'delete', label: '删除选中', icon: 'el-icon-delete', permission: 'dnsr1:domain:remove', divided: true }
      ]
    },
    toolbarActions() {
      return [
        {
          label: '折扣模板',
          icon: 'el-icon-price-tag',
          type: 'default',
          permission: 'dnsr1:domain:edit',
          loading: this.discountTemplateLoading || this.discountTemplateSaving,
          handler: this.openDiscountTemplateDialog
        },
        {
          label: '新增域名模板',
          icon: 'el-icon-setting',
          type: 'default',
          permission: 'dnsr1:system:config:edit',
          loading: this.templateSaving,
          handler: this.openTemplateDialog
        },
        {
          label: '从 DNS 服务商导入',
          icon: 'el-icon-download',
          type: 'default',
          permission: 'dnsr1:domain:add',
          loading: this.aggregateLoading || this.aggregateSyncLoading,
          handler: this.openAggregateDomains
        }
      ]
    }
  },
  created() {
    const provider = this.$route.query.importFrom
    if (typeof provider === 'string' && /^(php:[a-z0-9]+(-[a-f0-9]{32})?|dnsmgr|cf|tx|ali)$/i.test(provider) && this.$auth.hasPermi('dnsr1:domain:add')) {
      this.aggregateQuery.provider = provider
      this.openAggregateDomains()
    }
    this.loadOptions()
    this.loadDiscountTemplates()
    this.loadDomainTemplate()
  },
  methods: {
    domainFieldEnabled(field) {
      const key = field.replace(/^domainTemplate[.]/, '')
      if (key === 'riskDetectionEnabled') return isFeatureEnabled('proCdnSaas', this.$store)
      if (key === 'reviewEnabled' || key === 'aiCheckEnabled') return isFeatureEnabled('localAiDetection', this.$store)
      return true
    },
    domainPayload(data) {
      const payload = { ...data }
      Object.keys(payload).forEach(key => {
        if (!this.domainFieldEnabled(key)) delete payload[key]
      })
      return payload
    },
    async openAggregateDomains() {
      const { data } = await pluginCatalog()
      this.providers = dnsAccounts(data)
      if (!this.providers.length) {
        this.$message.info('请先添加 DNS 供应商')
        return this.$router.push('/dns-config/accounts')
      }
      if (!this.providers.some(p => p.value === this.aggregateQuery.provider)) this.aggregateQuery.provider = this.providers[0].value
      this.aggregateDialogOpen = true
      this.handleAggregateQuery()
    },
    async inspect(row, action, page) {
      this.inspected = row
      this.inspectOpen = this.inspectBusy = true
      this.inspectPage = page
      this.inspectOp = action
      this.inspectData = null
      try {
        this.inspectData = (await pluginAction({ family: 'dns', account: row.id.split(':')[1], provider: row.id.split(':')[1].split('-')[0], zone: row.id, action, page })).data
      } finally { this.inspectBusy = false }
    },
    async showCerts(row, offset) {
      const n = ++this.certNo
      this.certOpen = this.certLoading = true
      this.certZone = row
      this.certs = []
      this.certOffset = offset
      try {
        const res = await listProviderCertificates({ id: row.id, offset })
        if (n === this.certNo) this.certs = res.data || []
      } finally { if (n === this.certNo) this.certLoading = false }
    },
    handleAggregateQuery() {
      this.aggregateQuery.pageNum = 1
      this.loadAggregateDomains()
    },
    pageParams() {
      const { provider, pageNum, pageSize } = this.aggregateQuery
      return { provider, offset: (pageNum - 1) * pageSize, limit: pageSize }
    },
    async loadAggregateDomains() {
      const n = ++this.requestNo
      this.aggregateDomains = []
      this.aggregateSelection = []
      this.aggregateQuery.kw = ''
      this.aggregateLoading = true
      try {
        const res = await fetchAggregateDomainList(this.pageParams())
        if (n === this.requestNo) this.aggregateDomains = res.data || []
      } finally { if (n === this.requestNo) this.aggregateLoading = false }
    },
    async handleSyncAggregateDomains() {
      if (!this.aggregateSelection.length || this.aggregateSyncLoading || this.aggregateLoading) return
      const ids = this.aggregateSelection.map(row => row.id)
      const params = { ...this.pageParams(), ids }
      try { await this.$confirm('导入所选 ' + ids.length + ' 个域名？已有域名将保留套餐和价格。来源冲突时整批取消。') } catch { return }
      this.aggregateSyncLoading = true
      try {
        const response = await syncAggregateDomainList(params)
        this.$modal.msgSuccess('已同步 ' + response.data + ' 个域名')
        this.aggregateDialogOpen = false
        if (this.$refs.crudPage) this.$refs.crudPage.getList()
      } finally { this.aggregateSyncLoading = false }
    },
    openBatchDialog(field, ids, ctx) {
      this.openBatchSettings(ids, ctx, [field])
    },
    openBatchSettings(ids, ctx, fields) {
      this.batchContext = ctx
      this.batchForm = Object.assign({}, DEFAULT_BATCH_FORM, {
        ids: ids || [],
        fields: fields || []
      })
      this.activeBatchMenu = this.menuKeyByField((fields || [])[0])
      this.batchApplyAll = false
      this.batchDialogOpen = true
    },
    menuKeyByField(field) {
      const menu = this.batchMenus.find(item => item.fields.includes(field))
      return menu ? menu.key : 'filing'
    },
    batchFieldEnabled(field) {
      return this.batchForm.fields.includes(field)
    },
    batchFieldLabel(field) {
      return BATCH_FIELD_LABELS[field] || field
    },
    countBatchMenuFields(menuKey) {
      const menu = this.batchMenus.find(item => item.key === menuKey)
      if (!menu) return 0
      return menu.fields.filter(field => this.batchForm.fields.includes(field)).length
    },
    submitBatchMenu(menuKey) {
      const menu = this.batchMenus.find(item => item.key === menuKey)
      const fields = menu ? menu.fields.filter(field => this.batchForm.fields.includes(field)) : []
      if (!fields.length) {
        this.$modal.msgWarning('请先勾选“' + (menu ? menu.label : '当前菜单') + '”里的字段')
        return
      }
      this.submitBatchFields(fields)
    },
    submitBatchSetting() {
      if (!this.batchForm.fields.length) {
        this.$modal.msgWarning('请先勾选要批量设置的字段')
        return
      }
      this.submitBatchFields(this.batchForm.fields)
    },
    submitBatchFields(fields) {
      fields = fields.filter(field => this.domainFieldEnabled(field))
      if (!fields.length) return
      const payload = { ids: this.batchForm.ids, fields }
      fields.forEach(field => {
        payload[field] = this.batchForm[field]
      })
      this.batchLoading = true
      batchUpdateDomain(payload).then(response => {
        const data = response.data || {}
        this.$modal.msgSuccess('批量设置完成，已更新 ' + (data.updated || 0) + ' 个域名')
        this.batchDialogOpen = false
        if (this.batchContext && this.batchContext.refresh) {
          this.batchContext.refresh()
        } else if (this.$refs.crudPage) {
          this.$refs.crudPage.getList()
        }
      }).finally(() => {
        this.batchLoading = false
      })
    },
    openDiscountTemplateDialog() {
      this.discountTemplateOpen = true
      this.loadDiscountTemplates()
    },
    loadDiscountTemplates() {
      this.discountTemplateLoading = true
      return listDiscountTemplate({ pageNum: 1, pageSize: 200 }).then(response => {
        this.discountTemplates = response.rows || response.data || []
        this.discountTemplateOptions.splice(1, this.discountTemplateOptions.length - 1, ...this.discountTemplates.filter(item => item.status === '0').map(item => ({
          label: item.templateName + (item.activityName ? ' / ' + item.activityName : ''),
          value: item.id
        })))
      }).finally(() => {
        this.discountTemplateLoading = false
      })
    },
    resetDiscountTemplateForm() {
      this.discountTemplateForm = Object.assign({}, DEFAULT_DISCOUNT_TEMPLATE)
    },
    editDiscountTemplate(row) {
      this.discountTemplateForm = Object.assign({}, DEFAULT_DISCOUNT_TEMPLATE, row)
    },
    saveDiscountTemplate() {
      if (!this.discountTemplateForm.templateName) {
        this.$modal.msgWarning('请填写模板名称')
        return
      }
      this.discountTemplateSaving = true
      const action = this.discountTemplateForm.id ? updateDiscountTemplate : addDiscountTemplate
      action(this.discountTemplateForm).then(() => {
        this.$modal.msgSuccess('折扣模板已保存')
        this.resetDiscountTemplateForm()
        this.loadDiscountTemplates()
      }).finally(() => {
        this.discountTemplateSaving = false
      })
    },
    removeDiscountTemplate(row) {
      this.$modal.confirm('确认删除折扣模板“' + row.templateName + '”吗？已应用的域名不会自动改价。').then(() => {
        return delDiscountTemplate(row.id)
      }).then(() => {
        this.$modal.msgSuccess('删除成功')
        this.loadDiscountTemplates()
      }).catch(() => {})
    },
    percentText(value) {
      const number = Number(value)
      if (!Number.isFinite(number)) return '-'
      return Math.round(number * 100) + '%'
    },
    findDiscountTemplate(id) {
      return this.discountTemplates.find(item => String(item.id) === String(id))
    },
    handleTemplateSelection(form) {
      if (!form) return
      if (Number(form.discountTemplateId || 0) > 0) {
        this.$set(form, 'priceMode', 'TEMPLATE')
      }
      this.applyTemplateToForm(form)
    },
    applyTemplateToForm(form) {
      if (!form || form.priceMode !== 'TEMPLATE') return
      const template = this.findDiscountTemplate(form.discountTemplateId)
      const monthly = Number(form.monthlyPoints || 0)
      if (!template || monthly <= 0) return
      this.$set(form, 'quarterlyPoints', this.cyclePrice(monthly, 3, template.quarterlyRate))
      this.$set(form, 'semiannualPoints', this.cyclePrice(monthly, 6, template.semiannualRate))
      this.$set(form, 'yearlyPoints', this.cyclePrice(monthly, 12, template.yearlyRate))
    },
    handleBatchTemplateSelection() {
      if (Number(this.batchForm.discountTemplateId || 0) > 0) {
        this.batchForm.priceMode = 'TEMPLATE'
        if (!this.batchForm.fields.includes('priceMode')) this.batchForm.fields.push('priceMode')
      }
      this.applyTemplateToBatch()
    },
    applyTemplateToBatch() {
      if (this.batchForm.priceMode !== 'TEMPLATE') return
      const template = this.findDiscountTemplate(this.batchForm.discountTemplateId)
      const monthly = Number(this.batchForm.monthlyPoints || 0)
      if (!template || monthly <= 0) return
      this.batchForm.quarterlyPoints = this.cyclePrice(monthly, 3, template.quarterlyRate)
      this.batchForm.semiannualPoints = this.cyclePrice(monthly, 6, template.semiannualRate)
      this.batchForm.yearlyPoints = this.cyclePrice(monthly, 12, template.yearlyRate)
      if (!this.batchForm.fields.includes('quarterlyPoints')) this.batchForm.fields.push('quarterlyPoints')
      if (!this.batchForm.fields.includes('semiannualPoints')) this.batchForm.fields.push('semiannualPoints')
      if (!this.batchForm.fields.includes('yearlyPoints')) this.batchForm.fields.push('yearlyPoints')
    },
    applyTemplateToDefaultsForm() {
      this.applyTemplateToForm(this.templateForm)
    },
    cyclePrice(monthly, months, rate) {
      const discount = Number(rate || 1)
      return Math.max(0, Math.round(Number(monthly || 0) * months * discount))
    },
    openTemplateDialog() {
      this.templateOpen = true
    },
    loadDomainTemplate() {
      getSystemConfig().then(response => {
        const data = response.data || {}
        this.templateForm = Object.assign({}, DEFAULT_TEMPLATE, {
          filingType: this.numberValue(data['domainTemplate.filingType'], DEFAULT_TEMPLATE.filingType),
          requireRealName: this.numberValue(data['domainTemplate.requireRealName'], DEFAULT_TEMPLATE.requireRealName),
          riskDetectionEnabled: this.numberValue(data['domainTemplate.riskDetectionEnabled'], DEFAULT_TEMPLATE.riskDetectionEnabled),
          reviewEnabled: this.numberValue(data['domainTemplate.aiCheckEnabled'], DEFAULT_TEMPLATE.reviewEnabled),
          hiddenStatus: this.numberValue(data['domainTemplate.hiddenStatus'], DEFAULT_TEMPLATE.hiddenStatus),
          shared: this.numberValue(data['domainTemplate.shared'], DEFAULT_TEMPLATE.shared),
          wxStatus: this.numberValue(data['domainTemplate.wxStatus'], DEFAULT_TEMPLATE.wxStatus),
          qqStatus: this.numberValue(data['domainTemplate.qqStatus'], DEFAULT_TEMPLATE.qqStatus),
          status: this.numberValue(data['domainTemplate.status'], DEFAULT_TEMPLATE.status),
          priceMode: data['domainTemplate.priceMode'] || DEFAULT_TEMPLATE.priceMode,
          discountTemplateId: this.numberValue(data['domainTemplate.discountTemplateId'], DEFAULT_TEMPLATE.discountTemplateId),
          monthlyPoints: this.numberValue(data['domainTemplate.monthlyPoints'], DEFAULT_TEMPLATE.monthlyPoints),
          quarterlyPoints: this.optionalNumber(data['domainTemplate.quarterlyPoints']),
          semiannualPoints: this.optionalNumber(data['domainTemplate.semiannualPoints']),
          yearlyPoints: this.optionalNumber(data['domainTemplate.yearlyPoints']),
          discountEnabled: this.numberValue(data['domainTemplate.discountEnabled'], DEFAULT_TEMPLATE.discountEnabled),
          discountRate: this.numberValue(data['domainTemplate.discountRate'], DEFAULT_TEMPLATE.discountRate)
        })
        this.applyTemplateToDefaults()
      })
    },
    applyTemplateToDefaults() {
      this.defaults = Object.assign({}, DEFAULT_TEMPLATE, this.templateForm, {
        providerType: 0,
        groupId: this.defaultMemberGroupId(),
        sortOrder: 0,
        tenantId: 0
      })
    },
    defaultMemberGroupId() {
      const option = (this.groupOptions || []).find(item => item.value && item.label === '默认会员组') ||
        (this.groupOptions || []).find(item => item.value)
      return option ? option.value : 0
    },
    saveDomainTemplate() {
      const payload = {
        'domainTemplate.filingType': String(this.templateForm.filingType),
        'domainTemplate.requireRealName': String(this.templateForm.requireRealName),
        'domainTemplate.riskDetectionEnabled': String(this.templateForm.riskDetectionEnabled),
        'domainTemplate.aiCheckEnabled': String(this.templateForm.reviewEnabled),
        'domainTemplate.hiddenStatus': String(this.templateForm.hiddenStatus),
        'domainTemplate.shared': String(this.templateForm.shared),
        'domainTemplate.wxStatus': String(this.templateForm.wxStatus),
        'domainTemplate.qqStatus': String(this.templateForm.qqStatus),
        'domainTemplate.status': String(this.templateForm.status),
        'domainTemplate.priceMode': this.templateForm.priceMode || 'CUSTOM',
        'domainTemplate.discountTemplateId': String(this.templateForm.discountTemplateId || 0),
        'domainTemplate.monthlyPoints': String(this.templateForm.monthlyPoints || 0),
        'domainTemplate.quarterlyPoints': this.templateForm.quarterlyPoints === undefined || this.templateForm.quarterlyPoints === null ? '' : String(this.templateForm.quarterlyPoints),
        'domainTemplate.semiannualPoints': this.templateForm.semiannualPoints === undefined || this.templateForm.semiannualPoints === null ? '' : String(this.templateForm.semiannualPoints),
        'domainTemplate.yearlyPoints': this.templateForm.yearlyPoints === undefined || this.templateForm.yearlyPoints === null ? '' : String(this.templateForm.yearlyPoints),
        'domainTemplate.discountEnabled': String(this.templateForm.discountEnabled),
        'domainTemplate.discountRate': String(this.templateForm.discountRate || 1)
      }
      this.templateSaving = true
      saveSystemConfig(this.domainPayload(payload)).then(() => {
        this.applyTemplateToDefaults()
        this.templateOpen = false
        this.$modal.msgSuccess('新增域名模板已保存')
      }).finally(() => {
        this.templateSaving = false
      })
    },
    numberValue(value, fallback) {
      const number = Number(value)
      return Number.isFinite(number) ? number : fallback
    },
    optionalNumber(value) {
      if (value === undefined || value === null || value === '') return undefined
      const number = Number(value)
      return Number.isFinite(number) ? number : undefined
    },
    loadOptions() {
      listMemberGroup({ pageNum: 1, pageSize: 200, status: '0' }).then(response => {
        const groups = response.rows || []
        this.groupOptions.splice(1, this.groupOptions.length - 1, ...groups.map(item => ({
          label: item.groupName,
          value: item.id
        })))
        const defaultGroup = groups.find(item => item.defaultFlag === 1 || item.groupCode === 'DEFAULT') || groups[0]
        if (defaultGroup && Number(this.defaults.groupId || 0) === 0) {
          this.defaults.groupId = defaultGroup.id
        }
      })
      listDomainTag({ pageNum: 1, pageSize: 200, status: '0', tagType: 'FILING_TYPE' }).then(response => {
        const rows = (response.rows || []).map(item => ({
          label: item.tagName,
          value: Number(item.tagCode),
          type: item.tagCode === '1' ? 'info' : 'success'
        })).filter(item => Number.isFinite(item.value))
        if (rows.length) {
          this.filingTypeOptions.splice(0, this.filingTypeOptions.length, ...rows)
        }
      })
    }
  }
}
</script>

<style scoped>
.import-footer { display:flex; flex-wrap:wrap; gap:10px; align-items:center; justify-content:flex-end; }
.aggregate-query {
  margin-bottom: 12px;
}
.mb16 {
  margin-bottom: 16px;
}
.batch-apply-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
  padding: 10px 12px;
  background: var(--control-surface);
  border: 1px solid var(--console-line);
  border-radius: var(--r-md);
}
.batch-apply-tip {
  color: var(--brand-muted);
  font-size: 12px;
}
.batch-editor-layout {
  display: grid;
  grid-template-columns: 170px minmax(0, 1fr);
  gap: 16px;
}
.batch-editor-menu {
  min-height: 360px;
  border: 1px solid var(--console-line);
  border-radius: var(--r-md);
}
.batch-editor-menu ::v-deep .el-menu-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}
.batch-editor-panel {
  min-height: 360px;
  padding: 16px;
  border: 1px solid var(--console-line);
  border-radius: var(--r-md);
}
.batch-panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 16px;
}
.batch-panel-title {
  color: var(--brand-text);
  font-size: 16px;
  font-weight: 600;
}
.batch-panel-desc {
  margin-top: 4px;
  color: var(--brand-muted);
  font-size: 12px;
}
.batch-field-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 18px;
  margin-bottom: 16px;
}
.batch-setting-form,
.discount-template-form {
  padding-top: 4px;
}
.template-form-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 40px;
}
.selection-tip {
  float: left;
  line-height: 36px;
  color: var(--brand-muted);
}
@media (max-width: 768px) {
  .batch-apply-bar,
  .batch-panel-head {
    align-items: flex-start;
    flex-direction: column;
  }
  .batch-editor-layout {
    grid-template-columns: 1fr;
  }
  .batch-editor-menu {
    min-height: auto;
  }
}
</style>
