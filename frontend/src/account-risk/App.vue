<template>
  <div class="account-risk-shell" v-loading="booting">
    <header class="page-header">
      <div class="heading"><span class="brand-mark"><i class="el-icon-lock" /></span><div><p class="eyebrow">白云 · 安全管理</p><h1>账号风控</h1><p class="subtitle">把风险线索、关联依据和处理记录放在一起复核。</p></div></div>
      <div class="header-actions"><el-button icon="el-icon-back" @click="backToUsers">返回用户管理</el-button><el-button icon="el-icon-refresh" :disabled="busy" @click="refreshCurrent">刷新</el-button></div>
    </header>

    <el-alert v-if="pageError" class="page-alert" :title="pageError" type="error" :closable="false" show-icon />
    <main v-if="authorized" class="main-content">
      <div class="mode-strip"><span class="status-dot" :class="policy.mode === 'ENFORCE' ? 'enforce' : ''" /><strong>{{ policy.mode === 'ENFORCE' ? '执行模式' : policy.mode === 'OBSERVE' ? '观察模式' : '策略状态待确认' }}</strong><span>{{ policy.mode === 'ENFORCE' ? '自动动作以服务端策略、证据与保护范围为准。' : '风险线索需要结合证据复核，未知网络来源不代表安全。' }}</span><el-button v-if="can('policy')" type="text" @click="changeTab('policy')">查看策略 <i class="el-icon-arrow-right" /></el-button></div>

      <el-tabs v-model="tab" class="main-tabs" @tab-click="tabChanged">
        <el-tab-pane label="账号列表" name="accounts" />
        <el-tab-pane label="待处置" name="pending" />
        <el-tab-pane label="策略与覆盖" name="policy" />
        <el-tab-pane v-if="can('network')" label="可信网络情报" name="networks" />
      </el-tabs>

      <section v-if="tab === 'accounts' || tab === 'pending'" class="content-card">
        <div class="section-heading"><div><h2>{{ tab === 'pending' ? '等待管理员复核的账号' : '账号风险总览' }}</h2><p>{{ tab === 'pending' ? '逐个查看依据，再决定纠正、观察或采取限制。' : '新账号默认信任。历史与关联仅提高检查和复核优先级；暂停仍须当前解析的具体违规证据。' }}</p></div><el-button v-if="can('control')" icon="el-icon-refresh-right" :disabled="busy" @click="openRecalculate(null)">重新评估</el-button></div>
        <el-form :inline="true" :model="query" class="filters" @submit.native.prevent="search">
          <el-form-item label="账号"><el-input v-model.trim="query.userName" placeholder="用户名或用户ID" clearable @keyup.enter.native="search" /></el-form-item>
          <el-form-item label="风险级别"><el-select v-model="query.level" placeholder="全部级别" clearable><el-option v-for="item in levels" :key="item.value" :label="item.label" :value="item.value" /></el-select></el-form-item>
          <el-form-item label="人工账号限制"><el-select v-model="query.restriction" placeholder="全部状态" clearable><el-option v-for="item in restrictions" :key="item.value" :label="item.label" :value="item.value" /></el-select></el-form-item>
          <el-form-item label="排序"><el-select v-model="sort" @change="search"><el-option label="优先级从高到低" value="priority:desc" /><el-option label="风险分从高到低" value="score:desc" /><el-option label="风险分从低到高" value="score:asc" /><el-option label="最近更新优先" value="updatedAt:desc" /></el-select></el-form-item>
          <el-form-item><el-button type="primary" icon="el-icon-search" @click="search">查询</el-button><el-button @click="resetFilters">重置</el-button></el-form-item>
        </el-form>
        <el-table v-loading="loading" :data="rows" row-key="userId" class="account-table">
          <el-table-column label="账号" min-width="170"><template slot-scope="scope"><button class="account-link" @click="openDetail(scope.row)">{{ clean(scope.row.userName) || '用户 ' + scope.row.userId }}</button><div class="muted">ID {{ scope.row.userId }} <el-tag v-if="scope.row.protectedAccount" size="mini" type="info">受保护账号</el-tag></div></template></el-table-column>
          <el-table-column label="风险级别" min-width="145"><template slot-scope="scope"><el-tag :type="levelType(scope.row.level)" effect="light">{{ levelLabel(scope.row.level) }}</el-tag><span class="score">{{ scoreText(scope.row.score) }}</span></template></el-table-column>
          <el-table-column label="历史参考记录" min-width="120"><template slot-scope="scope">{{ numberOrDash(scope.row.confirmedCount) }}</template></el-table-column>
          <el-table-column label="检测优先级" min-width="125"><template slot-scope="scope">{{ priorityText(scope.row.priority) }}</template></el-table-column>
          <el-table-column label="人工账号限制" min-width="115"><template slot-scope="scope"><el-tag :type="restrictionType(scope.row.restriction)" size="small">{{ restrictionLabel(scope.row.restriction) }}</el-tag></template></el-table-column>
          <el-table-column label="最近更新" min-width="170"><template slot-scope="scope">{{ timeText(scope.row.updatedAt) }}</template></el-table-column>
          <el-table-column label="操作" width="105"><template slot-scope="scope"><el-button type="text" icon="el-icon-view" @click="openDetail(scope.row)">查看依据</el-button></template></el-table-column>
          <template slot="empty"><div class="empty-state"><i class="el-icon-circle-check" /><p>{{ tab === 'pending' ? '当前筛选下没有待处置账号' : '当前筛选下没有账号记录' }}</p><span>更换筛选条件后重试。</span></div></template>
        </el-table>
        <div class="pagination-row"><span>共 {{ total }} 个账号</span><el-pagination background layout="prev, pager, next, sizes" :total="total" :current-page.sync="query.pageNum" :page-size.sync="query.pageSize" :page-sizes="[10, 20, 50]" @current-change="loadList" @size-change="search" /></div>
      </section>

      <section v-else-if="tab === 'policy'" class="policy-grid" v-loading="policyLoading">
        <div class="content-card"><div class="section-heading"><div><h2>处理策略</h2><p>执行模式变化需要管理员确认，并保留原因。</p></div></div>
          <el-form label-position="top" class="policy-form"><el-form-item label="运行模式"><el-radio-group v-model="policyDraft.mode" :disabled="!can('policy') || busy"><el-radio-button label="OBSERVE">观察与复核</el-radio-button><el-radio-button label="ENFORCE">按策略执行</el-radio-button></el-radio-group></el-form-item><el-form-item label="账号处置方式"><el-alert title="历史只作检查参考；当前违规证据决定处置，封账号由管理员确认。" type="info" :closable="false" show-icon /><p class="field-note">账号历史和关联只提高检查与复核优先级，不单独暂停解析或限制普通用户操作。内容检测继续按当前页面的具体违规证据处理；403、404和通用错误页不能单独作为暂停依据。管理员改级、恢复及关闭检测优先，停用账号须人工确认。</p></el-form-item><el-form-item v-if="can('policy')" label="变更原因"><el-input v-model.trim="policyReason" type="textarea" :rows="3" maxlength="500" show-word-limit placeholder="说明为什么调整策略" /></el-form-item><el-button v-if="can('policy')" type="primary" :disabled="busy || !hasVersion(policy.version)" @click="submitPolicy">保存策略</el-button></el-form>
        </div>
        <div class="content-card"><div class="section-heading"><div><h2>信号覆盖</h2><p>没有覆盖的数据只标记未知，不推断住宅网络或安全。</p></div></div><coverage-view :coverage="policy.coverage" :clean="clean" /><div class="weights" v-if="weightRows.length"><h3>当前评分权重</h3><div v-for="item in weightRows" :key="item.key" class="key-value"><span>{{ item.label }}</span><strong>{{ item.value }}</strong></div></div></div>
      </section>

      <section v-else-if="tab === 'networks'" class="content-card">
        <div class="section-heading"><div><h2>可信网络情报</h2><p>仅登记有来源、有效期的机房 / VPN / 代理网段。命中网络情报本身不等同违规。</p></div><el-button type="primary" icon="el-icon-plus" :disabled="busy" @click="openNetwork">登记情报</el-button></div>
        <el-alert title="用户原始 IP 与身份信息不会在此展示。未登记或过期的网络来源保持未知。" type="info" :closable="false" show-icon />
        <el-table v-loading="networksLoading" :data="networks" class="network-table"><el-table-column prop="id" label="编号" width="90" /><el-table-column label="类型" width="130"><template slot-scope="scope">{{ networkType(scope.row.kind || scope.row.type) }}</template></el-table-column><el-table-column label="可信来源" min-width="240"><template slot-scope="scope">{{ clean(scope.row.source) || '未提供来源' }}</template></el-table-column><el-table-column label="有效期" min-width="180"><template slot-scope="scope">{{ timeText(scope.row.expiresAt) }}</template></el-table-column><el-table-column label="状态" width="100"><template slot-scope="scope"><el-tag :type="Number(scope.row.enabled) === 0 || isExpired(scope.row.expiresAt) ? 'info' : 'success'">{{ Number(scope.row.enabled) === 0 ? '已禁用' : isExpired(scope.row.expiresAt) ? '已过期' : '有效' }}</el-tag></template></el-table-column><el-table-column label="操作" width="100"><template slot-scope="scope"><el-button type="text" :disabled="busy || Number(scope.row.enabled) === 0" @click="removeNetworkEntry(scope.row)">移除</el-button></template></el-table-column><template slot="empty"><div class="empty-state"><p>尚未登记可信网络情报</p><span>未知网络来源不会按安全网络处理。</span></div></template></el-table>
      </section>
    </main>

    <el-drawer :visible.sync="detailOpen" :with-header="false" size="min(1080px, 100vw)" :before-close="beforeDetailClose" custom-class="risk-drawer" append-to-body>
      <div class="detail-shell" v-loading="detailLoading"><header class="detail-header"><div><p class="eyebrow">账号风险详情</p><h2>{{ clean(profile.userName) || '用户 ' + selectedId }}</h2><p class="muted">用户ID {{ selectedId }} · 最近评估 {{ timeText(profile.updatedAt) }}</p></div><el-button circle icon="el-icon-close" aria-label="关闭详情" :disabled="busy" @click="detailOpen = false" /></header>
        <el-alert v-if="detailError" :title="detailError" type="error" :closable="false" show-icon />
        <template v-if="detailReady"><div class="detail-metrics"><div><span>风险级别</span><strong><el-tag :type="levelType(profile.level)">{{ levelLabel(profile.level) }}</el-tag> {{ scoreText(profile.score) }}</strong></div><div><span>历史参考记录</span><strong>{{ numberOrDash(profile.confirmedCount) }}</strong></div><div><span>检测优先级</span><strong>{{ priorityText(profile.priority) }}</strong></div><div><span>人工账号限制</span><strong>{{ restrictionLabel(profile.restriction) }}</strong></div></div>
          <el-alert v-if="profile.protectedAccount" title="受保护账号：此页面不允许对该账号施加限制或停用。" type="info" :closable="false" show-icon />
          <div class="detail-actions"><el-button v-if="can('control')" :disabled="busy" icon="el-icon-refresh-right" @click="openRecalculate(selectedId)">重新评估</el-button><el-button v-if="can('control')" :disabled="!canChangeAccount || profile.restriction === 'BLOCK'" icon="el-icon-edit-outline" @click="openControl">修改风控级别</el-button><el-dropdown v-if="can('action')" trigger="click" :disabled="!canChangeAccount" @command="openAction"><el-button :disabled="!canChangeAccount">执行账号动作 <i class="el-icon-arrow-down" /></el-button><el-dropdown-menu slot="dropdown"><el-dropdown-item command="PAUSE_RECORDS">暂停该账号解析</el-dropdown-item><el-dropdown-item command="BAN_ACCOUNT">停用账号</el-dropdown-item><el-dropdown-item command="RELEASE_CONTROL" divided>解除风控限制</el-dropdown-item></el-dropdown-menu></el-dropdown><el-button type="text" @click="openRecords">查看该账号解析 <i class="el-icon-arrow-right" /></el-button></div>
          <el-tabs v-model="detailTab"><el-tab-pane label="原因与证据" name="reasons"><section class="detail-section"><h3>本次评估依据</h3><p class="muted">分值仅用于优先检查，不能单独证明当前解析违规；历史参考和待核验线索均不能替代本次内容证据。</p><div v-if="reasonRows.length" class="reason-list"><article v-for="(item, index) in reasonRows" :key="index" class="reason-item"><div class="reason-top"><strong>{{ clean(item.title || item.label || reasonKind(item.kind)) }}</strong><el-tag size="mini" :type="item.kind === 'OWN_CONFIRMED' ? 'danger' : 'info'">{{ item.kind === 'OWN_CONFIRMED' ? '历史参考 · 非本次违规证据' : item.strength === 'UNVERIFIED' ? '未核验 · 不加分' : '待结合证据复核' }}</el-tag><span v-if="item.points !== undefined" class="contribution">{{ Number(item.points) > 0 ? '+' : '' }}{{ numberOrDash(item.points) }} 分</span></div><p>{{ clean(item.reason || item.description || item.detail || item.message || item.text) || '暂无补充说明' }}</p><div class="evidence-refs" v-if="item.taskId || item.recordId || item.snapshotId">{{ item.taskId ? '任务 #' + item.taskId + ' ' : '' }}{{ item.recordId ? '解析 #' + item.recordId + ' ' : '' }}{{ item.snapshotId ? '留存快照 #' + item.snapshotId : '' }}</div></article></div><el-empty v-else description="暂无可展示的评估依据" :image-size="80" /><div v-if="assessmentTags.length" class="tag-row"><el-tag v-for="(tag, index) in assessmentTags" :key="index" type="info" size="small">{{ clean(tag) }}</el-tag></div></section><section class="detail-section"><h3>关联解析</h3><el-table :data="detail.records || []" size="mini"><el-table-column prop="id" label="解析ID" width="90" /><el-table-column prop="fqdn" label="域名" min-width="200" show-overflow-tooltip /><el-table-column label="解析状态" width="110"><template slot-scope="scope">{{ recordStatus(scope.row.status) }}</template></el-table-column><el-table-column label="风险状态" min-width="110"><template slot-scope="scope">{{ clean(scope.row.riskStatus) || '待确认' }}</template></el-table-column><el-table-column v-if="canEvidence" label="证据" width="100"><template slot-scope="scope"><el-button type="text" @click="showEvidence(scope.row.id)">留存证据</el-button></template></el-table-column></el-table></section></el-tab-pane>
            <el-tab-pane label="关联账号" name="associations"><el-alert title="以下仅展示同租户关联线索。共享 IP、机房或代理出口不能单独证明是同一人；恢复参与评分也不代表确认违规。" type="info" :closable="false" show-icon /><div v-if="associations.length" class="association-list"><article v-for="item in associations" :key="item.id" class="association-card"><div class="reason-top"><strong>关联账号 #{{ item.sourceUserId || '待确认' }}</strong><el-tag size="mini" :type="item.excluded ? 'info' : item.trusted ? 'warning' : 'info'">{{ item.excluded ? '已排除' : item.trusted ? '有可信来源' : '未验证线索' }}</el-tag><el-tag size="mini" type="info">{{ associationStrength(item.strength) }}</el-tag></div><p>{{ clean(item.reason) || '关联依据待补充' }}</p><div class="association-meta"><span>{{ associationKind(item.kind) }}</span><span>共享账号数 {{ numberOrDash(item.sharedCount) }}</span><span>贡献 {{ numberOrDash(item.points) }} 分</span></div><el-button v-if="can('control')" type="text" :disabled="busy || !hasVersion(profile.version) || !item.id" @click="openAssociation(item)">{{ item.excluded ? '恢复参与评分' : '排除误关联' }}</el-button></article></div><el-empty v-else description="暂无同租户关联线索" :image-size="80" /></el-tab-pane>
            <el-tab-pane label="处理记录" name="audit"><el-timeline v-if="auditRows.length" class="audit-timeline"><el-timeline-item v-for="(item,index) in auditRows" :key="item.id || index" :timestamp="timeText(item.createdAt || item.createTime)"><strong>{{ actionLabel(item.action || item.type) }}</strong><p>{{ clean(item.reason || item.message || item.result) || '未提供处理说明' }}</p><span class="muted">{{ clean(item.operatorName || item.operator || item.createBy || '管理员操作') }} · {{ clean(item.status || item.actionStatus) || '已记录' }}</span></el-timeline-item></el-timeline><el-empty v-else description="暂无人工处理记录" :image-size="80" /></el-tab-pane>
            <el-tab-pane label="来源覆盖" name="coverage"><coverage-view :coverage="detail.coverage || policy.coverage" :clean="clean" /></el-tab-pane></el-tabs>
        </template>
      </div>
    </el-drawer>

    <evidence-dialog :visible="evidenceOpen" :record-id="evidenceRecordId" :clean="clean" @close="evidenceOpen=false" />

    <el-dialog :title="operationTitle" :visible.sync="operationOpen" width="560px" append-to-body :close-on-click-modal="false" :close-on-press-escape="!busy" :show-close="!busy" custom-class="risk-dialog">
      <el-alert :title="operationDescription" type="warning" :closable="false" show-icon />
      <el-form label-position="top" class="operation-form"><template v-if="operation.kind === 'control'"><el-form-item label="风控限制"><el-select v-model="operation.restriction"><el-option v-for="item in controlRestrictions" :key="item.value" :label="item.label" :value="item.value" /></el-select></el-form-item><el-form-item label="风控级别（管理员优先）"><el-select v-model="operation.manualLevel" clearable placeholder="使用自动评估级别"><el-option v-for="item in levels" :key="item.value" :label="item.label" :value="item.value" /></el-select></el-form-item><p class="field-note">管理员设定的级别立即生效；留空到期时间将一直有效，清空级别后恢复自动评估。</p><el-form-item label="限制到期时间（可选）"><el-date-picker v-model="operation.expiresAt" type="datetime" placeholder="留空按服务端策略处理" /></el-form-item></template><el-form-item label="处理原因（必填）"><el-input v-model.trim="operation.reason" type="textarea" :rows="4" maxlength="500" show-word-limit placeholder="写明证据、判断及本次操作原因，至少5个字" /></el-form-item></el-form>
      <div slot="footer"><el-button :disabled="busy" @click="operationOpen=false">取消</el-button><el-button type="primary" :loading="busy" @click="submitOperation">确认提交</el-button></div>
    </el-dialog>

    <el-dialog title="登记可信网络情报" :visible.sync="networkOpen" width="560px" append-to-body :close-on-click-modal="false" :close-on-press-escape="!busy" :show-close="!busy" custom-class="risk-dialog"><el-form label-position="top"><el-form-item label="类型"><el-select v-model="networkDraft.kind"><el-option label="机房网络" value="HOSTING" /><el-option label="VPN 网络" value="VPN" /><el-option label="代理网络" value="PROXY" /></el-select></el-form-item><el-form-item label="网段（CIDR）"><el-input v-model.trim="networkDraft.cidr" placeholder="填写已核验的网络前缀" autocomplete="off" /><p class="field-note">仅用于受控情报登记，不展示个人用户原始 IP。</p></el-form-item><el-form-item label="可信来源（必填）"><el-input v-model.trim="networkDraft.source" placeholder="可核验的来源地址或受控登记出处" maxlength="160" /></el-form-item><el-form-item label="到期时间（必填）"><el-date-picker v-model="networkDraft.expiresAt" type="datetime" placeholder="选择有效期" /></el-form-item><el-form-item label="登记原因（必填）"><el-input v-model.trim="networkDraft.reason" type="textarea" :rows="3" maxlength="500" show-word-limit /></el-form-item></el-form><div slot="footer"><el-button :disabled="busy" @click="networkOpen=false">取消</el-button><el-button type="primary" :loading="busy" @click="submitNetwork">确认登记</el-button></div></el-dialog>

    <el-dialog title="处理结果" :visible.sync="resultOpen" width="560px" append-to-body custom-class="risk-dialog"><el-alert :title="result.message" :type="result.ok ? 'success' : 'error'" :closable="false" show-icon /><p class="field-note">{{ result.ok ? '以服务端返回的执行状态为准；待同步不代表外部解析已经改变。' : '未确认成功的写入不会自动重试，请先刷新核对当前状态。' }}</p><div v-if="result.status" class="key-value"><span>执行状态</span><strong>{{ clean(result.status) }}</strong></div><div v-for="(item,index) in result.items" :key="index" class="result-item"><span>{{ item.recordId ? '解析 #' + item.recordId : '结果 ' + (index+1) }}</span><strong>{{ item.paused === false ? '暂停未完成' : item.paused === true ? '已暂停 · 同步状态 ' + clean(item.syncStatus || '待确认') : clean(item.status || item.actionStatus || item.result) || '已提交' }}</strong><p v-if="item.message || item.error">{{ clean(item.message || item.error) }}</p></div><div slot="footer"><el-button type="primary" @click="resultOpen=false">知道了</el-button></div></el-dialog>
  </div>
</template>

<script>
import * as api from './api'
import EvidenceDialog from './EvidenceDialog'

const LEVELS = [
  { value: 'NORMAL', label: '正常', type: 'success' }, { value: 'WATCH', label: '关注', type: 'info' },
  { value: 'SUSPECT', label: '可疑', type: 'warning' }, { value: 'HIGH', label: '高风险', type: 'danger' },
  { value: 'CRITICAL', label: '极高风险', type: 'danger' }
]
const RESTRICTIONS = [{ value: 'NONE', label: '无限制' }, { value: 'REVIEW', label: '需要复核' }, { value: 'BLOCK', label: '已限制' }]
const CoverageView = {
  props: { coverage: { default: null }, clean: { type: Function, required: true } },
  computed: {
    rows() {
      const value = this.coverage
      if (!value) return []
      if (Array.isArray(value)) return value.map(x => typeof x === 'string' ? { label: '覆盖说明', text: x } : { label: x.label || x.name || x.kind || '数据来源', text: x.summary || x.status || x.message || '待确认' })
      if (typeof value === 'string') return [{ label: '覆盖说明', text: value }]
      const names = { clientIpTrust: '客户端IP可信度', clientIpMessage: '客户端IP覆盖边界', browser: '浏览器标识', realname: '实名关联', history: '历史违规口径', summary: '覆盖说明', status: '当前状态', network: '网络情报', networks: '网络情报', hosting: '机房来源', vpn: 'VPN 来源', proxy: '代理来源', ipCoverage: '网络覆盖', networkIntelligence: '网络情报', confirmedHistory: '历史确认记录', associations: '关联信号', lastUpdatedAt: '最近更新', note: '说明', limitations: '覆盖边界', source: '数据来源', trustedNetworkCount: '可信情报条数', activeNetworkCount: '有效情报条数' }
      const rows = Object.keys(names).filter(k => value[k] !== undefined && value[k] !== null).map(k => {
        const v = value[k]
        const text = typeof v === 'object' ? (v.summary || v.message || v.status || v.note || '需进一步核验') : typeof v === 'boolean' ? (v ? '已覆盖' : '尚未覆盖') : String(v)
        return { label: names[k], text: text === 'UNVERIFIED' ? '未完成可信来源校验' : text }
      })
      if (value.ipIntelligence && typeof value.ipIntelligence === 'object') {
        const intel = value.ipIntelligence
        rows.push({ label: 'IP 情报服务', text: intel.configured === true ? ('已配置：' + (typeof intel.provider === 'string' ? intel.provider : '受控服务')) : '尚未配置可用情报服务；网络来源保持未知' })
      }
      if (Array.isArray(value.networkObservations)) {
        value.networkObservations.slice(0, 30).forEach((item, index) => {
          const kind = { HOSTING: '机房', VPN: 'VPN', PROXY: '代理' }[item.networkKind || item.kind] || '未知类型'
          const source = typeof item.source === 'string' ? item.source : '来源未提供'
          rows.push({ label: '网络观察 ' + (index + 1), text: kind + ' · ' + ((item.trusted === true || item.trusted === 1) ? '可信来源' : '未核验，不计入确认违规') + ' · ' + source + (item.expiresAt ? ' · 有效期至 ' + String(item.expiresAt) : '') })
        })
      }
      return rows
    }
  },
  render(h) {
    const children = this.rows.map((row, index) => h('div', { key: index, class: 'coverage-row' }, [h('span', row.label), h('strong', this.clean(row.text))]))
    if (!this.rows.length) children.push(h('el-empty', { props: { description: '覆盖信息暂不可用', imageSize: 70 } }))
    children.push(h('p', { class: 'field-note' }, '共享网络只作为关联线索；没有可信情报时保持未知，不按住宅网络或安全网络处理。'))
    return h('div', { class: 'coverage-view' }, children)
  }
}

export default {
  name: 'Dnsr1AccountRisk', components: { CoverageView, EvidenceDialog },
  data() {
    return {
      booting: true, authorized: false, permissions: [], pageError: '', tab: 'accounts', loading: false,
      rows: [], total: 0, levels: LEVELS, restrictions: RESTRICTIONS, controlRestrictions: RESTRICTIONS.filter(item => item.value !== 'BLOCK'), sort: 'priority:desc',
      query: { pageNum: 1, pageSize: 20, userName: '', level: '', restriction: '' }, listSequence: 0,
      policy: {}, policyDraft: { mode: 'OBSERVE' }, policyReason: '', policyLoading: false,
      networks: [], networksLoading: false, networkOpen: false, networkDraft: {},
      evidenceOpen: false, evidenceRecordId: '', detailOpen: false, detailLoading: false, detailReady: false, detailError: '', selectedId: '', detail: {}, detailTab: 'reasons', detailSequence: 0,
      busy: false, operationOpen: false, operation: {}, resultOpen: false, result: { ok: false, message: '', items: [] }
    }
  },
  computed: {
    canEvidence() { return this.permissions.includes('*:*:*') || this.permissions.includes('dnsr1:risk:evidence:list') },
    profile() { return this.detail.profile || {} },
    associations() { return Array.isArray(this.detail.associations) ? this.detail.associations : [] },
    auditRows() { return Array.isArray(this.detail.audit) ? this.detail.audit : [] },
    assessmentTags() { const tags = (this.detail.assessment || {}).tags; return Array.isArray(tags) ? tags : [] },
    reasonRows() {
      const assessment = this.detail.assessment || {}
      const list = assessment.reasons || assessment.signals || []
      if (typeof list === 'string') return [{ text: list }]
      return Array.isArray(list) ? list.map(x => typeof x === 'string' ? { text: x } : x || {}) : []
    },
    canChangeAccount() { return !this.busy && this.detailReady && !this.profile.protectedAccount && this.hasVersion(this.profile.version) },
    weightRows() {
      const weights = this.policy.weights || {}
      const labels = { recentDays: '近期历史窗口（天）', weakPointsCap: '弱关联合计上限', networkPointsCap: '网络情报合计上限', sharedFanoutZeroAt: '共享账号达到此数不加分', propagationHops: '最多关联跳数', unknownSharedCountPoints: '共享数量未知时分值', autoHoldOwnRecentCount: '本人近期确认次数条件', autoHoldVerifiedRealnameSourceRecentCount: '实名关联近期确认次数条件' }
      const rows = Object.keys(labels).filter(k => typeof weights[k] === 'number').map(k => ({ key: k, label: labels[k], value: weights[k] }))
      const thresholds = weights.levelThresholds || {}
      LEVELS.forEach(item => { if (typeof thresholds[item.value] === 'number') rows.push({ key: 'level-' + item.value, label: item.label + '分数门槛', value: thresholds[item.value] }) })
      return rows
    },
    operationTitle() { return { control: '修改风控级别与限制', association: this.operation.excluded ? '恢复关联参与评分' : '排除误关联', recalculate: '重新评估账号', action: this.actionLabel(this.operation.action) }[this.operation.kind] || '管理员操作' },
    operationDescription() {
      if (this.operation.kind === 'control') return '将更新账号风控限制和人工级别。此操作不自动恢复已经暂停的解析。'
      if (this.operation.kind === 'association') return this.operation.excluded ? '恢复该线索参与评分，不代表已确认是同一人或确认违规。' : '排除该关联对评分的影响，原始证据和处理记录仍保留。'
      if (this.operation.kind === 'recalculate') return '将重新评估全部适用账号及其关联关系，避免只更新一侧产生过期评分。实际动作以服务端模式和保护范围为准。'
      return { PAUSE_RECORDS: '将请求暂停此账号的解析。请核对账号与证据；外部同步结果以服务端返回为准。', BAN_ACCOUNT: '将停用此账号并影响其登录和使用。请核实证据、租户和账号范围。', RELEASE_CONTROL: '解除风控限制不代表撤销历史风险记录，也不自动恢复所有已暂停解析。' }[this.operation.action] || '请核实目标与原因后提交。'
    }
  },
  async created() {
    try {
      const identity = await api.getPermissions()
      this.permissions = Array.isArray(identity.permissions) ? identity.permissions : []
      this.authorized = this.can('list') || this.can('query')
      if (!this.authorized) { this.pageError = '当前账号没有查看账号风控的权限。'; return }
      const params = new URLSearchParams(window.location.search)
      if (params.get('view') === 'pending') this.tab = 'pending'
      await Promise.all([this.loadList(), this.loadPolicy()])
      const userId = params.get('userId')
      if (/^[1-9]\d{0,18}$/.test(userId || '')) this.openDetail({ userId })
    } catch (error) { this.pageError = this.errorText(error) } finally { this.booting = false }
  },
  methods: {
    can(operation) { return this.permissions.includes('*:*:*') || this.permissions.includes('dnsr1:account-risk:' + operation) },
    clean(value) {
      return String(value === undefined || value === null ? '' : value)
        .replace(/\b(?:\d{1,3}\.){3}\d{1,3}(?:\/\d{1,2})?\b/g, '[网络地址已隐藏]')
        .replace(/(?:\b[\da-f]{1,4}:){7}[\da-f]{1,4}(?:\/\d{1,3})?\b|(?:[\da-f]{0,4}:){1,7}:[\da-f:]{0,39}(?:\/\d{1,3})?/gi, '[网络地址已隐藏]')
        .replace(/[\w.+-]+@[\w.-]+\.[a-z]{2,}/gi, '[联系方式已隐藏]')
        .replace(/\b\d{11,18}[xX]?\b/g, '[个人信息已隐藏]')
        .replace(/(?:Bearer\s+|(?:token|cookie|password|secret|api[_-]?key)\s*[:=]\s*)[^\s,;]+/gi, '[敏感信息已隐藏]')
    },
    errorText(error) { return this.clean(error && error.message ? error.message : '操作未完成，请刷新后重试。') },
    hasVersion(value) { return value !== undefined && value !== null && value !== '' },
    levelLabel(value) { return (LEVELS.find(x => x.value === value) || {}).label || '未评估' },
    levelType(value) { return (LEVELS.find(x => x.value === value) || {}).type || 'info' },
    restrictionLabel(value) { return (RESTRICTIONS.find(x => x.value === value) || {}).label || '待确认' },
    restrictionType(value) { return value === 'BLOCK' ? 'danger' : value === 'REVIEW' ? 'warning' : 'info' },
    numberOrDash(value) { return value !== null && value !== undefined && value !== '' && Number.isFinite(Number(value)) ? Number(value) : '—' },
    scoreText(value) { const n = this.numberOrDash(value); return n === '—' ? '未评分' : n + ' 分' },
    priorityText(value) { const names = { CRITICAL: '最高', HIGH: '高', MEDIUM: '中', NORMAL: '常规', LOW: '低' }; return names[value] || this.clean(value) || '待确认' },
    timeText(value) { if (!value) return '—'; const d = new Date(value); return Number.isNaN(d.getTime()) ? this.clean(value) : d.toLocaleString('zh-CN', { hour12: false }) },
    recordStatus(value) { return { 0: '正常', 1: '已暂停', 2: '已过期' }[value] || '待确认' },
    networkType(value) { return { HOSTING: '机房网络', VPN: 'VPN 网络', PROXY: '代理网络' }[value] || '未知来源' },
    reasonKind(value) { return { OWN_CONFIRMED: '历史风险参考记录', REALNAME: '已验证实名关联', BROWSER: '浏览器标识关联', IP: '网络关联线索', NETWORK_HOSTING: '机房网络情报', NETWORK_VPN: 'VPN 网络情报', NETWORK_PROXY: '代理网络情报', NETWORK_CAP: '网络线索分数上限', WEAK_CAP: '弱关联分数上限', SCORE_CAP: '总评分上限', MANUAL_OVERRIDE: '人工级别纠正', PROTECTED_ACCOUNT: '受保护账号' }[value] || this.clean(value) || '风险线索' },
    associationKind(value) { return { REALNAME: '已验证实名关联', BROWSER: '浏览器标识线索', IP: '网络关联', SAME_IP: '同网络线索', SHARED_IP: '共享网络线索', DEVICE: '设备线索', EMAIL: '资料关联', NETWORK: '网络关联' }[value] || this.clean(value) || '关联线索' },
    associationStrength(value) { return { STRONG: '强关联线索', MEDIUM: '一般关联线索', WEAK: '弱关联线索', UNVERIFIED: '未验证关联', UNKNOWN: '强度待确认' }[value] || '关联强度待确认' },
    actionLabel(value) { return { PAUSE_RECORDS: '暂停账号解析', BAN_ACCOUNT: '停用账号', RELEASE_CONTROL: '解除风控限制', CONTROL: '调整风控限制', EXCLUDED: '排除误关联', ACTIVE: '恢复关联参与评分', RECALCULATE: '重新评估', POLICY: '调整策略' }[value] || this.clean(value) || '管理操作' },
    isExpired(value) { return !value || Number.isNaN(new Date(value).getTime()) || new Date(value).getTime() <= Date.now() },
    showEvidence(recordId) { this.evidenceRecordId = recordId; this.evidenceOpen = true },
    backToUsers() { window.location.assign('/users/list') },
    openRecords() { window.location.assign('/record-admin/record-list?tab=active&userId=' + encodeURIComponent(this.selectedId)) },
    async loadList() {
      const seq = ++this.listSequence; this.loading = true; this.pageError = ''
      const parts = this.sort.split(':')
      try { const response = await api.listAccounts(Object.assign({}, this.query, { pendingOnly: this.tab === 'pending' ? 1 : undefined, sortBy: parts[0], sortDirection: parts[1] })); if (seq !== this.listSequence) return; this.rows = response.rows || []; this.total = Number(response.total || 0) } catch (error) { if (seq === this.listSequence) { this.rows = []; this.total = 0; this.pageError = this.errorText(error) } } finally { if (seq === this.listSequence) this.loading = false }
    },
    search() { this.query.pageNum = 1; this.loadList() },
    resetFilters() { this.query = { pageNum: 1, pageSize: 20, userName: '', level: '', restriction: '' }; this.sort = 'priority:desc'; this.loadList() },
    changeTab(value) { this.tab = value; this.tabChanged() },
    tabChanged() { if (this.tab === 'policy') this.loadPolicy(); else if (this.tab === 'networks') this.loadNetworks(); else this.search() },
    refreshCurrent() { this.tabChanged(); if (this.detailOpen && this.selectedId) this.loadDetail(this.selectedId) },
    async loadPolicy() { this.policyLoading = true; try { const response = await api.getPolicy(); this.policy = response.data || {}; this.policyDraft = { mode: this.policy.mode || 'OBSERVE' } } catch (error) { this.pageError = this.errorText(error) } finally { this.policyLoading = false } },
    async loadNetworks() { this.networksLoading = true; try { const response = await api.listNetworks({ pageNum: 1, pageSize: 100 }); this.networks = response.rows || (Array.isArray(response.data) ? response.data : []) } catch (error) { this.pageError = this.errorText(error) } finally { this.networksLoading = false } },
    openDetail(row) { if (this.busy) return; this.selectedId = row.userId; this.detailTab = 'reasons'; this.detailOpen = true; this.loadDetail(row.userId) },
    async loadDetail(userId) { const seq = ++this.detailSequence; this.detailLoading = true; this.detailReady = false; this.detailError = ''; this.detail = {}; try { const response = await api.getAccount(userId); if (seq !== this.detailSequence) return; this.detail = response.data || {}; this.detailReady = !!this.detail.profile } catch (error) { if (seq === this.detailSequence) this.detailError = this.errorText(error) } finally { if (seq === this.detailSequence) this.detailLoading = false } },
    beforeDetailClose(done) { if (!this.busy) done() },
    openControl() { if (!this.canChangeAccount || this.profile.restriction === 'BLOCK') return; const control = this.detail.control || {}; this.operation = { kind: 'control', userId: this.selectedId, restriction: this.profile.restriction || 'NONE', manualLevel: control.manualLevel || '', reason: '', expiresAt: control.expiresAt ? new Date(control.expiresAt) : '', expectedVersion: this.profile.version }; this.operationOpen = true },
    openAction(action) { if (!this.canChangeAccount) return; this.operation = { kind: 'action', userId: this.selectedId, action, reason: '', expectedVersion: this.profile.version, requestId: api.requestId() }; this.operationOpen = true },
    openAssociation(item) { this.operation = { kind: 'association', userId: this.selectedId, associationId: item.id, excluded: !!item.excluded, reason: '', expectedVersion: this.profile.version }; this.operationOpen = true },
    openRecalculate() { this.operation = { kind: 'recalculate', reason: '' }; this.operationOpen = true },
    validReason(reason) { if (String(reason || '').trim().length < 5) { this.$message.warning('请填写至少5个字的处理原因。'); return false } return true },
    async confirm(text) { try { await this.$confirm(text, '管理员确认', { confirmButtonText: '确认执行', cancelButtonText: '取消', type: 'warning', closeOnClickModal: false }); return true } catch (_) { return false } },
    showResult(response, fallback) { const data = response.data || {}; const status = data.status || data.actionStatus || ''; const partial = data.success === false || Number(data.failedCount || 0) > 0 || /FAILED|PARTIAL|ERROR/i.test(status); this.result = { ok: !partial, message: partial ? '部分操作未完成，请核对下方执行结果。' : this.clean(data.message || (response.msg && response.msg !== '操作成功' ? response.msg : fallback)), status, items: Array.isArray(data.results) ? data.results : Array.isArray(data.records) ? data.records : [] }; this.resultOpen = true },
    showFailure(error) { this.result = { ok: false, message: this.errorText(error), status: '', items: [] }; this.resultOpen = true },
    async submitOperation() {
      if (this.busy || !this.validReason(this.operation.reason)) return
      const op = Object.assign({}, this.operation)
      if (op.kind !== 'recalculate' && (!this.hasVersion(op.expectedVersion) || String(op.userId) !== String(this.selectedId) || op.expectedVersion !== this.profile.version)) { this.$message.warning('详情已变化，请关闭弹窗并重新打开操作。'); return }
      if (op.expiresAt && this.isExpired(op.expiresAt)) { this.$message.warning('到期时间必须晚于当前时间。'); return }
      if (!await this.confirm(this.operationTitle + '：' + (op.userId ? '用户 #' + op.userId + '。' : '全部适用账号。') + this.operationDescription)) return
      this.busy = true
      try {
        let response
        if (op.kind === 'control') response = await api.setControl(op.userId, { restriction: op.restriction, manualLevel: op.manualLevel || undefined, reason: op.reason, expiresAt: op.expiresAt ? new Date(op.expiresAt).toISOString() : undefined, expectedVersion: op.expectedVersion })
        else if (op.kind === 'association') response = await api.reviewAssociation(op.userId, op.associationId, { status: op.excluded ? 'ACTIVE' : 'EXCLUDED', reason: op.reason, expectedVersion: op.expectedVersion })
        else if (op.kind === 'action') response = await api.runAction(op.userId, { action: op.action, reason: op.reason, expectedVersion: op.expectedVersion, requestId: op.requestId })
        else response = await api.recalculate({ reason: op.reason })
        this.operationOpen = false; this.showResult(response, '请求已处理，请查看当前状态。'); await this.loadList(); if (this.detailOpen && this.selectedId) await this.loadDetail(this.selectedId)
      } catch (error) { this.showFailure(error) } finally { this.busy = false }
    },
    async submitPolicy() {
      if (this.busy || !this.hasVersion(this.policy.version) || !this.validReason(this.policyReason)) return
      const payload = { mode: this.policyDraft.mode, autoBan: false, expectedVersion: this.policy.version, reason: this.policyReason }
      const effect = '账号级别仅影响检查与复核优先级，不凭历史自动暂停或限制解析操作。内容处置必须依据当前违规证据；人工账号限制与封禁仍由管理员明确确认。'
      if (!await this.confirm('将切换为' + (payload.mode === 'ENFORCE' ? '执行模式' : '观察模式') + '。' + effect + '是否保存？')) return
      this.busy = true; try { const response = await api.savePolicy(payload); this.showResult(response, '策略已更新。'); this.policyReason = ''; await this.loadPolicy() } catch (error) { this.showFailure(error) } finally { this.busy = false }
    },
    openNetwork() { this.networkDraft = { kind: 'HOSTING', cidr: '', source: '', expiresAt: '', reason: '' }; this.networkOpen = true },
    async submitNetwork() {
      if (this.busy || !this.validReason(this.networkDraft.reason)) return
      const draft = Object.assign({}, this.networkDraft)
      if (!draft.cidr.includes('/') || !draft.source || draft.source.length < 3 || draft.source.length > 160 || this.isExpired(draft.expiresAt)) { this.$message.warning('请填写有效 CIDR、可信来源及未来到期时间。'); return }
      if (!await this.confirm('确认将此网段登记为' + this.networkType(draft.kind) + '？网络来源只作为风险线索，不单独确认违规。')) return
      this.busy = true; try { const response = await api.addNetwork(Object.assign({}, draft, { expiresAt: new Date(draft.expiresAt).toISOString() })); this.networkOpen = false; this.networkDraft = {}; this.showResult(response, '网络情报已登记。'); await this.loadNetworks(); await this.loadPolicy() } catch (error) { this.showFailure(error) } finally { this.busy = false }
    },
    async removeNetworkEntry(row) {
      if (this.busy) return
      let reason
      try { const answer = await this.$prompt('移除后该情报不再参与有效网络判断，原处理记录仍保留。请填写原因。', '移除网络情报 #' + row.id, { inputType: 'textarea', inputValidator: value => String(value || '').trim().length >= 5 || '请填写至少5个字的原因', confirmButtonText: '确认移除', cancelButtonText: '取消', closeOnClickModal: false }); reason = answer.value.trim() } catch (_) { return }
      this.busy = true; try { const response = await api.removeNetwork(row.id, { reason, expectedVersion: row.version }); this.showResult(response, '网络情报已移除。'); await this.loadNetworks(); await this.loadPolicy() } catch (error) { this.showFailure(error) } finally { this.busy = false }
    }
  }
}
</script>

<style>
*{box-sizing:border-box}body{margin:0;background:#f6f7f8;color:#23314b;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI","PingFang SC","Microsoft YaHei",sans-serif}.account-risk-shell{max-width:1520px;margin:auto;padding:34px 36px 60px}.page-header,.heading,.header-actions,.section-heading,.detail-header,.reason-top,.association-meta,.pagination-row,.mode-strip{display:flex;align-items:center}.page-header,.section-heading,.detail-header,.pagination-row{justify-content:space-between;gap:20px}.page-header{margin-bottom:26px}.heading{gap:18px}.brand-mark{width:54px;height:54px;border-radius:16px;background:#fff6c4;color:#45494f;display:flex;align-items:center;justify-content:center;font-size:27px}.eyebrow{margin:0 0 6px;color:#7b8aa4;font-size:12px;font-weight:600;letter-spacing:1px}h1{margin:0;font-size:29px;letter-spacing:.5px}h2{margin:0;font-size:19px}h3{font-size:15px;margin:0 0 14px}.subtitle,.section-heading p{margin:9px 0 0;color:#77869e;font-size:13px;line-height:1.6}.header-actions{flex-wrap:wrap;gap:8px}.header-actions .el-button+.el-button{margin-left:0}.mode-strip{gap:10px;flex-wrap:wrap;padding:15px 19px;background:#fff;border:1px solid #e6e8eb;border-radius:12px;font-size:13px;color:#77869e}.mode-strip strong{color:#334560}.mode-strip .el-button{margin-left:auto}.status-dot{width:8px;height:8px;background:#8293ab;border-radius:50%;box-shadow:0 0 0 4px #eef2f7}.status-dot.enforce{background:#45494f;box-shadow:0 0 0 4px #fff6c4}.main-tabs{margin-top:18px}.main-tabs>.el-tabs__header{margin-bottom:18px}.content-card{background:#fff;border:1px solid #e4eaf3;border-radius:14px;padding:24px;box-shadow:0 8px 24px rgba(41, 45, 51,.025)}.section-heading{margin-bottom:22px}.filters{padding:18px 18px 0;margin-bottom:20px;background:#f6f7f8;border-radius:10px}.filters .el-form-item{margin-bottom:16px;margin-right:16px}.filters .el-input,.filters .el-select{width:175px}.account-table th,.network-table th{background:#f6f7f8!important;color:#6d7b91;font-weight:500}.account-table .el-table__row td{padding-top:17px;padding-bottom:17px}.account-link{padding:0;border:0;background:none;font:inherit;font-weight:600;color:#45494f;cursor:pointer;text-align:left}.muted{font-size:12px;color:#8995a7;line-height:1.7;margin-top:5px}.score{display:inline-block;margin-left:9px;font-weight:600;color:#53647c}.pagination-row{margin-top:22px;color:#8b98a9;font-size:12px;flex-wrap:wrap}.empty-state{padding:32px 12px;line-height:1.6;color:#9aa7b9}.empty-state i{font-size:28px;color:#b7c8df}.empty-state p{margin:8px 0}.empty-state span{font-size:12px}.page-alert{margin-bottom:18px}.policy-grid{display:grid;grid-template-columns:1fr 1fr;gap:20px}.policy-form{max-width:480px}.field-note{font-size:12px;color:#8995a7;line-height:1.7;margin:9px 0}.coverage-row,.key-value{padding:14px 0;border-bottom:1px solid #edf1f7;display:flex;justify-content:space-between;gap:20px;line-height:1.7;font-size:13px}.coverage-row>span,.key-value>span{color:#8692a5;flex-shrink:0}.coverage-row strong{font-weight:500;text-align:right;overflow-wrap:anywhere}.weights{margin-top:30px}.network-table{margin-top:18px}.risk-drawer{max-width:100vw}.risk-drawer .el-drawer__body{overflow:auto}.detail-shell{padding:27px 30px 50px;min-height:100%}.detail-header{align-items:flex-start;margin-bottom:25px}.detail-metrics{display:grid;grid-template-columns:repeat(4,1fr);gap:14px;padding:20px;background:#f6f7f8;border-radius:12px;margin-bottom:18px}.detail-metrics>div{min-width:0}.detail-metrics span:not(.el-tag){display:block;color:#8291a6;font-size:12px}.detail-metrics strong{display:block;margin-top:10px;color:#324760;font-size:18px;white-space:normal}.detail-metrics .el-tag{font-size:12px}.detail-actions{display:flex;gap:9px;flex-wrap:wrap;margin:20px 0}.detail-actions .el-button+.el-button{margin-left:0}.detail-section{padding:12px 0 24px}.reason-list{display:grid;gap:12px;margin-top:18px}.reason-item,.association-card{padding:17px;border:1px solid #e6e8eb;border-radius:10px}.reason-top{gap:9px;flex-wrap:wrap}.reason-top strong{font-size:14px}.reason-item p,.association-card p{margin:12px 0 0;color:#6a7990;font-size:13px;line-height:1.8;overflow-wrap:anywhere;white-space:pre-wrap}.contribution{margin-left:auto;color:#be7a20;font-size:12px;font-weight:600}.evidence-refs{font-size:12px;color:#8795a8;margin-top:10px}.tag-row{display:flex;flex-wrap:wrap;gap:7px;margin-top:15px}.association-list{display:grid;gap:13px;margin-top:18px}.association-meta{gap:18px;flex-wrap:wrap;font-size:12px;color:#8c99aa;margin:14px 0 4px}.audit-timeline{padding:20px 4px 0 10px}.audit-timeline p{font-size:13px;line-height:1.7;white-space:pre-wrap;overflow-wrap:anywhere;color:#68788f}.operation-form{margin-top:22px}.risk-dialog{max-width:calc(100vw - 28px)}.risk-dialog .el-select,.risk-dialog .el-date-editor{width:100%}.risk-dialog .el-dialog__body{padding-top:18px}.risk-dialog .el-alert{line-height:1.7}.result-item{margin-top:15px;border-top:1px solid #edf1f7;padding-top:14px;font-size:13px}.result-item strong{float:right}.result-item p{clear:both;color:#7f8ea2;line-height:1.6}.el-message-box{max-width:calc(100vw - 28px)}
@media(max-width:900px){.account-risk-shell{padding:24px 20px 40px}.policy-grid{grid-template-columns:1fr}.page-header{align-items:flex-start}.heading{gap:12px}.brand-mark{width:45px;height:45px;flex-shrink:0}.subtitle{max-width:300px}.content-card{padding:20px}.filters .el-form-item{margin-right:12px}.detail-metrics{grid-template-columns:repeat(2,1fr)}}
@media(max-width:600px){.account-risk-shell{padding:20px 12px 36px}.page-header{display:block;margin-bottom:18px}.header-actions{margin-top:18px}.heading h1{font-size:25px}.brand-mark{width:44px;height:44px;border-radius:13px}.subtitle{font-size:12px}.mode-strip{padding:14px;align-items:flex-start;font-size:12px}.mode-strip>span:not(.status-dot){width:100%;margin-left:18px}.mode-strip .el-button{margin-left:18px;padding:0}.mode-strip .status-dot{margin-top:5px}.content-card{padding:16px 12px;border-radius:12px}.section-heading{align-items:flex-start;gap:12px;flex-wrap:wrap}.section-heading h2{font-size:17px}.filters{padding:14px 12px 0}.filters .el-form-item{display:block;margin-right:0}.filters .el-form-item__label{width:75px;text-align:left}.filters .el-form-item__content{width:calc(100% - 75px)}.filters .el-form-item:last-child .el-form-item__content{width:100%}.filters .el-input,.filters .el-select{width:100%}.pagination-row{gap:13px}.pagination-row .el-pagination{padding:0;max-width:100%;overflow:auto}.pagination-row .el-pagination__sizes{display:none}.detail-shell{padding:22px 16px 36px}.detail-header h2{font-size:20px}.detail-metrics{gap:18px;padding:16px}.detail-metrics strong{font-size:16px}.detail-actions{gap:8px}.detail-actions>.el-button,.detail-actions>.el-dropdown{flex:1 1 calc(50% - 8px);min-width:0}.detail-actions>.el-dropdown>.el-button{width:100%}.detail-actions .el-button{padding:10px 8px}.detail-shell .el-tabs__item{padding:0 14px}.reason-item,.association-card{padding:14px}.reason-top{gap:7px}.coverage-row{display:block}.coverage-row strong{display:block;text-align:left;margin-top:7px}.el-dialog__body{padding-left:18px;padding-right:18px}.el-dialog__footer{padding:12px 18px 20px}}
</style>
