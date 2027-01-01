<template>
  <div class="app-container saas-page">
    <el-card shadow="never">
      <div slot="header" class="card-header">
        <div>
          <strong>白云 SaaS 主站</strong>
          <div class="subtitle">商业站点、共享上游能力、资产清单和调用记录均按站点隔离。</div>
        </div>
        <el-button icon="el-icon-refresh" :loading="loading" @click="loadAll">刷新</el-button>
      </div>
      <el-tabs v-model="activeTab">
        <el-tab-pane label="SaaS 站点" name="sites">
          <el-table :data="sites" v-loading="loading" border>
            <el-table-column prop="siteCode" label="站点标识" min-width="150" />
            <el-table-column prop="siteName" label="站点名称" min-width="150" />
            <el-table-column prop="siteUrl" label="站点地址" min-width="180" show-overflow-tooltip />
            <el-table-column label="能力" min-width="230">
              <template slot-scope="scope">
                <el-tag size="mini" :type="scope.row.realnameEnabled ? 'success' : 'info'">实名</el-tag>
                <el-tag size="mini" :type="scope.row.riskEnabled ? 'success' : 'info'">违规检测</el-tag>
                <el-tag size="mini" :type="scope.row.cdnflyEnabled ? 'success' : 'info'">CDNFly</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="lastSeenTime" label="最后连接" width="165" />
            <el-table-column prop="inventorySyncTime" label="资产同步" width="165" />
            <el-table-column label="状态" width="90">
              <template slot-scope="scope"><el-tag :type="scope.row.status === '0' ? 'success' : 'danger'">{{ scope.row.status === '0' ? '正常' : '停用' }}</el-tag></template>
            </el-table-column>
            <el-table-column label="操作" width="170" fixed="right">
              <template slot-scope="scope">
                <el-button type="text" @click="openSite(scope.row)">配置/资产</el-button>
                <el-button type="text" @click="showSiteLogs(scope.row)">日志</el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>
        <el-tab-pane label="SaaS 日志" name="logs">
          <div class="toolbar">
            <el-select v-model="logQuery.siteId" clearable placeholder="全部站点" @change="loadLogs">
              <el-option v-for="site in sites" :key="site.id" :label="site.siteName || site.siteCode" :value="site.id" />
            </el-select>
            <el-select v-model="logQuery.serviceType" clearable placeholder="全部能力" @change="loadLogs">
              <el-option label="实名认证" value="REALNAME" />
              <el-option label="违规检测" value="RISK" />
              <el-option label="CDNFly" value="CDNFLY" />
              <el-option label="资产同步" value="INVENTORY" />
            </el-select>
          </div>
          <el-table :data="logs" v-loading="loadingLogs" border>
            <el-table-column prop="createTime" label="时间" width="165" />
            <el-table-column prop="siteName" label="站点" min-width="130" />
            <el-table-column prop="serviceType" label="能力" width="110" />
            <el-table-column prop="actionName" label="动作" min-width="180" show-overflow-tooltip />
            <el-table-column label="结果" width="90"><template slot-scope="scope"><el-tag :type="scope.row.success ? 'success' : 'danger'">{{ scope.row.success ? '成功' : '失败' }}</el-tag></template></el-table-column>
            <el-table-column prop="latencyMs" label="耗时(ms)" width="100" />
            <el-table-column prop="message" label="说明" min-width="220" show-overflow-tooltip />
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>

    <el-drawer title="SaaS 站点配置与资产" :visible.sync="drawer" size="min(760px, 94%)">
      <div class="drawer-body" v-if="current">
        <el-form :model="current" label-width="120px">
          <el-form-item label="站点名称"><el-input v-model="current.siteName" /></el-form-item>
          <el-form-item label="站点地址"><el-input v-model="current.siteUrl" /></el-form-item>
          <el-form-item label="实名认证"><el-switch v-model="current.realnameEnabled" :active-value="1" :inactive-value="0" /></el-form-item>
          <el-form-item label="违规检测"><el-switch v-model="current.riskEnabled" :active-value="1" :inactive-value="0" /></el-form-item>
          <el-form-item label="CDNFly"><el-switch v-model="current.cdnflyEnabled" :active-value="1" :inactive-value="0" /></el-form-item>
          <el-form-item label="CDNFly站点ID"><el-input v-model="current.allowedCdnflySiteIds" placeholder="多个 ID 用英文逗号分隔" /></el-form-item>
          <el-form-item label="站点状态"><el-switch v-model="current.status" active-value="0" inactive-value="1" active-text="正常" inactive-text="停用" /></el-form-item>
          <el-form-item><el-button type="primary" :loading="saving" @click="saveSite">保存</el-button></el-form-item>
        </el-form>
        <div class="asset-title">最近一次资产清单</div>
        <pre class="asset-json">{{ formattedInventory }}</pre>
        <div class="asset-title">代运营操作</div>
        <el-form :inline="true" :model="command">
          <el-form-item label="记录ID"><el-input-number v-model="command.targetId" :min="1" /></el-form-item>
          <el-form-item><el-select v-model="command.commandType"><el-option label="暂停解析" value="RECORD_PAUSE" /><el-option label="恢复解析" value="RECORD_RESUME" /></el-select></el-form-item>
          <el-form-item><el-input v-model="command.reason" placeholder="操作原因" /></el-form-item>
          <el-form-item><el-button type="warning" :loading="commanding" @click="sendCommand">下发指令</el-button></el-form-item>
        </el-form>
        <el-table :data="commands" size="mini" border>
          <el-table-column prop="createTime" label="时间" width="155" />
          <el-table-column prop="commandType" label="指令" width="130" />
          <el-table-column prop="targetId" label="记录ID" width="90" />
          <el-table-column prop="status" label="状态" width="100" />
          <el-table-column prop="resultMessage" label="结果" min-width="180" />
        </el-table>
      </div>
    </el-drawer>
  </div>
</template>

<script>
import { listSaasSites, getSaasSite, updateSaasSite, listSaasLogs, createSaasCommand, listSaasCommands } from '@/api/dnsr1/saas'

export default {
  name: 'Dnsr1Saas',
  data() {
    return { activeTab: 'sites', sites: [], logs: [], commands: [], loading: false, loadingLogs: false, drawer: false, saving: false, commanding: false, current: null, command: { commandType: 'RECORD_PAUSE', targetId: 1, reason: '' }, logQuery: { siteId: undefined, serviceType: undefined } }
  },
  computed: {
    formattedInventory() {
      if (!this.current || !this.current.inventoryJson) return '尚未同步资产清单'
      try { return JSON.stringify(JSON.parse(this.current.inventoryJson), null, 2) } catch (e) { return this.current.inventoryJson }
    }
  },
  created() { this.loadAll() },
  methods: {
    loadAll() { this.loading = true; this.loadLogs(); return listSaasSites().then(r => { this.sites = r.data || [] }).finally(() => { this.loading = false }) },
    loadLogs() { this.loadingLogs = true; return listSaasLogs(this.logQuery).then(r => { this.logs = r.data || [] }).finally(() => { this.loadingLogs = false }) },
    openSite(row) { Promise.all([getSaasSite(row.id), listSaasCommands(row.id)]).then(([site, commands]) => { this.current = site.data; this.commands = commands.data || []; this.drawer = true }) },
    showSiteLogs(row) { this.logQuery.siteId = row.id; this.activeTab = 'logs'; this.loadLogs() },
    saveSite() { this.saving = true; updateSaasSite(this.current.id, this.current).then(() => { this.$modal.msgSuccess('保存成功'); this.drawer = false; this.loadAll() }).finally(() => { this.saving = false }) },
    sendCommand() { this.commanding = true; createSaasCommand(this.current.id, this.command).then(() => { this.$modal.msgSuccess('指令已下发，客户站将在一分钟内执行'); return listSaasCommands(this.current.id) }).then(r => { this.commands = r.data || [] }).finally(() => { this.commanding = false }) }
  }
}
</script>

<style scoped>
.card-header{display:flex;align-items:center;justify-content:space-between}.subtitle{margin-top:6px;color:#8492a6;font-size:13px}.toolbar{display:flex;gap:10px;margin-bottom:14px}.drawer-body{padding:0 22px 28px}.asset-title{font-weight:600;margin:20px 0 10px}.asset-json{max-height:420px;overflow:auto;padding:14px;background:#f6f8fa;border-radius: var(--r-md);white-space:pre-wrap;word-break:break-all}.el-tag+.el-tag{margin-left:5px}@media(max-width:768px){.card-header{align-items:flex-start}.toolbar{flex-direction:column}.toolbar .el-select{width:100%}}
</style>
