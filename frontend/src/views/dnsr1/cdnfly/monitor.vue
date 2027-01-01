<template>
  <div class="app-container resolve-monitor">
    <div class="toolbar-panel">
      <el-form size="small" :inline="true" label-width="76px">
        <el-form-item label="统计范围">
          <el-radio-group v-model="queryParams.scope" size="small" @change="handleScopeChange">
            <el-radio-button label="distributed">分发解析</el-radio-button>
            <el-radio-button label="all">全部解析</el-radio-button>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="域名">
          <el-select
            v-model="queryParams.host"
            filterable
            clearable
            placeholder="全部域名"
            style="width: 260px"
            :loading="siteLoading"
            @change="handleQuery"
          >
            <el-option
              v-for="item in siteList"
              :key="item.rowId || item.domain || item.id"
              :label="primaryHost(item.domain)"
              :value="primaryHost(item.domain)"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="搜索">
          <el-input
            v-model="queryParams.keyword"
            clearable
            placeholder="域名/上游ID/URL/来源/IP"
            style="width: 260px"
            @keyup.enter.native="handleQuery"
            @clear="handleQuery"
          />
        </el-form-item>
        <el-form-item label="统计时间">
          <el-button-group class="quick-range">
            <el-button :type="quickRange === 'today' ? 'primary' : ''" @click="setQuickRange('today')">今日</el-button>
            <el-button :type="quickRange === 'yesterday' ? 'primary' : ''" @click="setQuickRange('yesterday')">昨日</el-button>
            <el-button :type="quickRange === '7d' ? 'primary' : ''" @click="setQuickRange('7d')">近7天</el-button>
            <el-button :type="quickRange === '30d' ? 'primary' : ''" @click="setQuickRange('30d')">近30天</el-button>
          </el-button-group>
          <el-date-picker
            v-model="dateRange"
            type="datetimerange"
            value-format="yyyy-MM-dd HH:mm:ss"
            range-separator="至"
            start-placeholder="开始时间"
            end-placeholder="结束时间"
            :picker-options="rangePickerOptions"
            style="width: 360px"
            @change="handleDateChange"
          />
        </el-form-item>
        <el-form-item>
          <el-button type="primary" icon="el-icon-search" @click="handleQuery">搜索</el-button>
          <el-button icon="el-icon-refresh" @click="refreshAll">刷新</el-button>
          <el-button type="success" icon="el-icon-download" :loading="syncing" @click="syncLatest">手动同步最新数据</el-button>
        </el-form-item>
      </el-form>
      <div class="range-note">
        <el-tag size="mini" type="info">最多近30天</el-tag>
        <span>{{ summaryRange }}</span>
        <span v-if="syncing" class="sync-text">正在提交同步任务</span>
        <span v-else-if="syncMessage" class="sync-text">{{ syncMessage }}</span>
        <el-popover placement="bottom" width="620" trigger="click" @show="getSyncQueue">
          <el-table :data="syncQueue.jobs || []" size="mini" height="260" empty-text="暂无同步任务">
            <el-table-column label="任务ID" prop="id" width="150" show-overflow-tooltip />
            <el-table-column label="状态" width="90">
              <template slot-scope="scope">
                <el-tag size="mini" :type="syncStatusType(scope.row.status)">{{ syncStatusText(scope.row.status) }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column label="对象" min-width="150" show-overflow-tooltip>
              <template slot-scope="scope">{{ syncJobTarget(scope.row) }}</template>
            </el-table-column>
            <el-table-column label="结果" min-width="190" show-overflow-tooltip>
              <template slot-scope="scope">{{ scope.row.message || '-' }}</template>
            </el-table-column>
            <el-table-column label="入队时间" prop="queuedAt" width="145" show-overflow-tooltip />
          </el-table>
          <el-button slot="reference" size="mini" plain icon="el-icon-s-operation">
            同步队列 {{ syncQueue.active || 0 }}/{{ (syncQueue.jobs || []).length }}
          </el-button>
        </el-popover>
      </div>
      <div class="freshness-bar">
        <el-tag size="mini" :type="freshnessTagType">{{ freshness.label || '正在读取数据状态' }}</el-tag>
        <span v-if="freshness.lastLogTime">最新访问日志：{{ freshness.lastLogTime }}</span>
        <span v-if="freshness.lastIngestTime">最近入库：{{ freshness.lastIngestTime }}</span>
        <span v-if="freshness.delaySeconds !== undefined && freshness.lastLogTime">采集延迟：{{ formatDuration(freshness.delaySeconds) }}</span>
        <span v-if="queryParams.host">当前域名：{{ queryParams.host }}</span>
      </div>
      <div class="metric-definition">
        页面访问为排除静态资源、接口和爬虫后的估算值；访客标识按“IP + 浏览器”去重；全部请求才等于访问日志明细总数。
      </div>
    </div>

    <el-row :gutter="18" class="metric-row">
      <el-col v-for="item in metricCards" :key="item.key" :xs="24" :sm="12" :md="12" :lg="6" :xl="6">
        <div :class="['metric-card', 'tone-' + item.type]">
          <div :class="['metric-icon', item.type]"><i :class="item.icon" /></div>
          <div class="metric-body">
            <div class="metric-label">{{ item.label }}</div>
            <div class="metric-value">{{ item.formatter ? item.formatter(item.value) : formatNumber(item.value) }}</div>
            <div class="metric-sub">{{ item.sub }}</div>
          </div>
        </div>
      </el-col>
    </el-row>

    <el-tabs v-model="activeView" class="report-tabs" @tab-click="handleTabChange">
      <el-tab-pane label="数据预览" name="preview">
        <div class="monitor-panel">
          <div class="panel-head">
            <div>
              <span class="panel-title">访问量趋势</span>
              <el-tag v-if="queryParams.host" size="mini" class="ml8">{{ queryParams.host }}</el-tag>
            </div>
            <span class="panel-meta">数据源：{{ sourceText }}</span>
          </div>
          <div v-loading="overviewLoading" ref="trendChart" class="trend-chart" />
        </div>
        <el-row :gutter="12">
          <el-col :xs="24" :lg="8">
            <rank-table
              title="被访问 URL"
              :rows="overview.urlTop"
              link-type="url"
              :host="queryParams.host"
              :can-open-link="canOpenLink"
              :open-link="openTopLink"
              :full-url-label="!queryParams.host"
            />
          </el-col>
          <el-col :xs="24" :lg="8">
            <rank-table
              title="来源 Referer"
              :rows="overview.refererTop"
              link-type="referer"
              :can-open-link="canOpenLink"
              :open-link="openTopLink"
            />
          </el-col>
          <el-col :xs="24" :lg="8">
            <rank-table title="状态码" :rows="overview.statusStats" status />
          </el-col>
        </el-row>
      </el-tab-pane>

      <el-tab-pane label="域名列表" name="domains">
        <div class="monitor-panel">
          <div class="panel-head">
            <span class="panel-title">全部域名</span>
            <div class="domain-tools">
              <span class="panel-meta">点击表头排序，点击域名进入访问日志</span>
            </div>
          </div>
          <el-table v-loading="siteLoading" :data="siteList" size="small" row-key="rowId" class="desktop-data-table" @sort-change="handleSiteSortChange">
            <el-table-column label="ID" width="110" show-overflow-tooltip>
              <template slot-scope="scope">{{ scope.row.rowId || scope.row.id || '-' }}</template>
            </el-table-column>
            <el-table-column label="网站" min-width="210" show-overflow-tooltip>
              <template slot-scope="scope">
                <el-button
                  v-if="primaryHost(scope.row.domain)"
                  type="text"
                  class="table-link-button"
                  @click.stop="selectDomain(scope.row)"
                >{{ primaryHost(scope.row.domain) || '-' }}</el-button>
                <span v-else>{{ primaryHost(scope.row.domain) || '-' }}</span>
              </template>
            </el-table-column>
            <el-table-column label="平台记录" min-width="150" show-overflow-tooltip>
              <template slot-scope="scope">
                <div class="strong-line">记录ID：{{ scope.row.recordId || '-' }}</div>
                <div class="muted-line">上游ID：{{ scope.row.aggregateDomainId || scope.row.aggregateRecordId || scope.row.siteId || '-' }}</div>
              </template>
            </el-table-column>
            <el-table-column label="浏览量" prop="pv" width="110" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatNumber(scope.row.pv || scope.row.requestCount || 0) }}</template>
            </el-table-column>
            <el-table-column label="访客数" prop="visitorCount" width="110" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatNumber(scope.row.visitorCount || 0) }}</template>
            </el-table-column>
            <el-table-column label="IP数" prop="ipCount" width="100" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatNumber(scope.row.ipCount || 0) }}</template>
            </el-table-column>
            <el-table-column label="总流量" prop="trafficBytes" width="130" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatBytes(scope.row.trafficBytes || 0) }}</template>
            </el-table-column>
            <el-table-column label="请求数" prop="requestCount" width="120" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatNumber(scope.row.requestCount || 0) }}</template>
            </el-table-column>
            <el-table-column label="错误数" prop="errorCount" width="110" align="right" sortable="custom">
              <template slot-scope="scope">
                <span :class="{ danger: Number(scope.row.errorCount || 0) > 0 }">{{ formatNumber(scope.row.errorCount || 0) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="内容检测（独立）" min-width="280">
              <template slot-scope="scope">
                <div class="ai-summary-line">
                  <el-tag size="mini" :type="aiRiskType(scope.row.aiRiskLevel)">{{ aiRiskText(scope.row.aiRiskLevel) }}</el-tag>
                  <span class="muted-line">任务 {{ scope.row.aiTaskCount || 0 }} / 快照 {{ scope.row.aiSnapshotCount || 0 }}</span>
                </div>
                <button
                  v-if="hasAiSummary(scope.row)"
                  type="button"
                  class="summary-btn"
                  @click.stop="openAiSummary(scope.row)"
                >{{ scope.row.aiContentDescription }}</button>
                <span v-else class="muted-line">尚未进行内容检测；不影响访问统计</span>
              </template>
            </el-table-column>
            <el-table-column label="最后访问" prop="lastLogTime" width="170" show-overflow-tooltip />
            <el-table-column label="状态" width="100" show-overflow-tooltip>
              <template slot-scope="scope">{{ dnsr1StatusText(scope.row.status, 'proxy') }}</template>
            </el-table-column>
            <el-table-column label="操作" width="90" align="center">
              <template slot-scope="scope">
                <el-button type="text" size="mini" @click="selectDomain(scope.row)">日志</el-button>
              </template>
            </el-table-column>
          </el-table>
          <div v-loading="siteLoading" class="mobile-data-list">
            <div v-if="!siteLoading && siteList.length === 0" class="empty-state">当前范围没有平台域名</div>
            <article v-for="row in siteList" :key="'mobile-domain-' + (row.rowId || row.id || row.domain)" class="mobile-data-card">
              <div class="mobile-card-head">
                <el-button type="text" class="mobile-domain-link" @click="selectDomain(row)">{{ primaryHost(row.domain) || '-' }}</el-button>
                <el-tag size="mini" :type="dataStatusType(row.dataStatus)">{{ dataStatusText(row.dataStatus) }}</el-tag>
              </div>
              <div class="mobile-stat-grid">
                <div><span>页面访问</span><strong>{{ formatNumber(row.pv || 0) }}</strong></div>
                <div><span>访客</span><strong>{{ formatNumber(row.visitorCount || 0) }}</strong></div>
                <div><span>全部请求</span><strong>{{ formatNumber(row.requestCount || 0) }}</strong></div>
                <div><span>错误</span><strong :class="{ danger: Number(row.errorCount || 0) > 0 }">{{ formatNumber(row.errorCount || 0) }}</strong></div>
              </div>
              <div class="mobile-card-meta">最后访问：{{ row.lastLogTime || '当前范围暂无日志' }}</div>
              <div class="mobile-card-meta">平台记录：{{ row.recordId || '-' }} · 上游：{{ row.aggregateDomainId || row.aggregateRecordId || row.siteId || '-' }}</div>
              <div class="mobile-ai-row">
                <span>内容检测（独立）</span>
                <el-button v-if="hasAiSummary(row)" type="text" size="mini" @click="openAiSummary(row)">{{ aiRiskText(row.aiRiskLevel) }} · 查看</el-button>
                <span v-else class="muted-line">未检测</span>
              </div>
            </article>
          </div>
          <pagination v-show="siteTotal > 0" :total="siteTotal" :page.sync="siteQuery.pageNum" :limit.sync="siteQuery.pageSize" @pagination="getSites" />
        </div>
        <div class="monitor-panel url-stats-panel">
          <div class="panel-head log-head">
            <div>
              <span class="panel-title">URL统计</span>
              <el-tag v-if="queryParams.host" size="mini" class="ml8">{{ queryParams.host }}</el-tag>
            </div>
            <div class="log-tools">
              <el-input
                v-model="urlStatsQuery.path"
                clearable
                size="mini"
                placeholder="URL关键词"
                style="width: 220px"
                @keyup.enter.native="handleUrlStatsQuery"
                @clear="handleUrlStatsQuery"
              />
              <el-button size="mini" icon="el-icon-search" @click="handleUrlStatsQuery">筛选</el-button>
            </div>
          </div>
          <el-table v-loading="urlStatsLoading" :data="urlStatsList" size="small" row-key="rowId" @sort-change="handleUrlStatsSortChange">
            <el-table-column v-if="!queryParams.host" label="网站" prop="host" min-width="180" show-overflow-tooltip>
              <template slot-scope="scope">{{ scope.row.host || '-' }}</template>
            </el-table-column>
            <el-table-column label="URL" prop="uri" min-width="320" show-overflow-tooltip>
              <template slot-scope="scope">
                <el-button
                  v-if="canOpenLink(scope.row.uri, scope.row.host || queryParams.host, scope.row.protocol)"
                  type="text"
                  class="table-link-button"
                  @click.stop="openUrl(scope.row.uri, scope.row.host || queryParams.host, scope.row.protocol)"
                >{{ urlStatsLabel(scope.row) }}</el-button>
                <span v-else>{{ urlStatsLabel(scope.row) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="请求数" prop="requestCount" width="110" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatNumber(scope.row.requestCount || 0) }}</template>
            </el-table-column>
            <el-table-column label="PV" prop="pv" width="100" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatNumber(scope.row.pv || 0) }}</template>
            </el-table-column>
            <el-table-column label="UV" prop="uv" width="100" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatNumber(scope.row.uv || 0) }}</template>
            </el-table-column>
            <el-table-column label="流量" prop="trafficBytes" width="120" align="right" sortable="custom">
              <template slot-scope="scope">{{ formatBytes(scope.row.trafficBytes || 0) }}</template>
            </el-table-column>
            <el-table-column label="错误" prop="errorCount" width="100" align="right" sortable="custom">
              <template slot-scope="scope">
                <span :class="{ danger: Number(scope.row.errorCount || 0) > 0 }">{{ formatNumber(scope.row.errorCount || 0) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="最后访问" prop="lastLogTime" width="170" show-overflow-tooltip />
          </el-table>
          <pagination v-show="urlStatsTotal > 0" :total="urlStatsTotal" :page.sync="urlStatsQuery.pageNum" :limit.sync="urlStatsQuery.pageSize" @pagination="getUrlStats" />
        </div>
      </el-tab-pane>

      <el-tab-pane label="访问日志" name="accessLogs">
        <div class="monitor-panel">
          <div class="panel-head log-head">
            <span class="panel-title">访问日志</span>
            <div class="log-tools">
              <el-input v-model="logQuery.keyword" clearable size="mini" placeholder="ID/域名/上游ID/URL" style="width: 190px" @keyup.enter.native="handleLogQuery" />
              <el-input v-model="logQuery.path" clearable size="mini" placeholder="URL" style="width: 190px" @keyup.enter.native="handleLogQuery" />
              <el-input v-model="logQuery.ip" clearable size="mini" placeholder="客户端IP" style="width: 150px" @keyup.enter.native="handleLogQuery" />
              <el-input v-model="logQuery.referer" clearable size="mini" placeholder="Referer" style="width: 190px" @keyup.enter.native="handleLogQuery" />
              <el-select v-model="logQuery.logType" clearable size="mini" placeholder="请求类型" style="width: 120px" @change="handleLogQuery">
                <el-option label="全部请求" value="ACCESS" />
                <el-option label="页面访问" value="PAGE" />
                <el-option label="静态资源" value="ASSET" />
                <el-option label="接口请求" value="API" />
                <el-option label="爬虫" value="SPIDER" />
                <el-option label="错误请求" value="ERROR" />
              </el-select>
              <el-select v-model="logQuery.status" clearable size="mini" placeholder="状态码" style="width: 110px" @change="handleLogQuery">
                <el-option label="2xx" value="2xx" />
                <el-option label="3xx" value="3xx" />
                <el-option label="4xx" value="4xx" />
                <el-option label="5xx" value="5xx" />
                <el-option label="200" value="200" />
                <el-option label="403" value="403" />
                <el-option label="404" value="404" />
                <el-option label="500" value="500" />
              </el-select>
              <el-button size="mini" icon="el-icon-search" @click="handleLogQuery">筛选</el-button>
            </div>
          </div>
          <div class="log-context-bar">
            <span>域名：{{ queryParams.host || '全部平台域名' }}</span>
            <span>范围：{{ summaryRange }}</span>
            <span>访问日志：筛选后 {{ formatNumber(logTotal) }} / 全部 {{ formatNumber(overview.detailTotal || metrics.requestCount || 0) }}</span>
            <el-tag size="mini" :type="freshnessTagType">{{ freshness.label || '正在读取' }}</el-tag>
            <span v-if="hasLogFilters" class="filter-note">当前结果受筛选条件影响</span>
          </div>
          <el-table v-loading="logLoading" :data="logList" size="small" row-key="id" class="desktop-data-table">
            <el-table-column label="ID" prop="id" width="90" show-overflow-tooltip />
            <el-table-column label="时间" width="170">
              <template slot-scope="scope">{{ scope.row.time || displayTimestamp(scope.row.timestamp) }}</template>
            </el-table-column>
            <el-table-column label="域名" min-width="170" show-overflow-tooltip>
              <template slot-scope="scope">
                <el-button
                  v-if="primaryHost(scope.row.host)"
                  type="text"
                  class="table-link-button"
                  @click.stop="previewDomain(scope.row.host)"
                >{{ scope.row.host || '-' }}</el-button>
                <span v-else>{{ scope.row.host || '-' }}</span>
              </template>
            </el-table-column>
            <el-table-column label="URL" min-width="260" show-overflow-tooltip>
              <template slot-scope="scope">
                <el-button
                  v-if="canOpenLink(scope.row.uri, scope.row.host)"
                  type="text"
                  class="table-link-button"
                  @click.stop="openUrl(scope.row.uri, scope.row.host, scope.row.protocol)"
                >{{ displayPath(scope.row.uri) }}</el-button>
                <span v-else>{{ displayPath(scope.row.uri) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="客户IP" min-width="190" show-overflow-tooltip>
              <template slot-scope="scope">
                <div class="strong-line">{{ scope.row.ip || '-' }}</div>
                <div class="muted-line">{{ regionText(scope.row) }}</div>
              </template>
            </el-table-column>
            <el-table-column label="状态码" width="100">
              <template slot-scope="scope">
                <el-tag size="mini" :type="statusTagType(scope.row.status)">{{ scope.row.status || '-' }}/{{ scope.row.method || 'GET' }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column label="类型" width="95">
              <template slot-scope="scope"><el-tag size="mini" type="info">{{ scope.row.requestTypeText || requestTypeText(scope.row.requestType) }}</el-tag></template>
            </el-table-column>
            <el-table-column label="来源" min-width="240" show-overflow-tooltip>
              <template slot-scope="scope">
                <el-button
                  v-if="canOpenLink(scope.row.referer)"
                  type="text"
                  class="table-link-button"
                  @click.stop="openUrl(scope.row.referer)"
                >{{ displayPath(scope.row.referer) }}</el-button>
                <span v-else>{{ displayPath(scope.row.referer) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="UA" prop="userAgent" min-width="260" show-overflow-tooltip />
          </el-table>
          <div v-loading="logLoading" class="mobile-data-list">
            <div v-if="!logLoading && logList.length === 0" class="empty-state">{{ hasLogFilters ? '当前筛选条件没有日志' : '当前范围暂无访问日志' }}</div>
            <article v-for="row in logList" :key="'mobile-log-' + row.id" class="mobile-data-card log-card">
              <div class="mobile-card-head">
                <span class="mobile-log-time">{{ row.time || displayTimestamp(row.timestamp) }}</span>
                <div>
                  <el-tag size="mini" :type="statusTagType(row.status)">{{ row.status || '-' }}/{{ row.method || 'GET' }}</el-tag>
                  <el-tag size="mini" type="info">{{ row.requestTypeText || requestTypeText(row.requestType) }}</el-tag>
                </div>
              </div>
              <el-button type="text" class="mobile-domain-link" @click="previewDomain(row.host)">{{ row.host || '-' }}</el-button>
              <button v-if="canOpenLink(row.uri, row.host)" type="button" class="mobile-path text-link" @click="openUrl(row.uri, row.host, row.protocol)">{{ displayPath(row.uri) }}</button>
              <div v-else class="mobile-path">{{ displayPath(row.uri) }}</div>
              <div class="mobile-card-meta">客户 IP：{{ row.ip || '-' }} · {{ regionText(row) }}</div>
              <div class="mobile-card-meta">来源：{{ displayPath(row.referer) }}</div>
            </article>
          </div>
          <pagination v-show="logTotal > 0" :total="logTotal" :page.sync="logQuery.pageNum" :limit.sync="logQuery.pageSize" @pagination="getLogs" />
        </div>
      </el-tab-pane>

      <el-tab-pane label="访客分析" name="visitors">
        <el-row :gutter="12">
          <el-col :xs="24" :lg="12">
            <div class="monitor-panel">
              <div class="panel-head">
                <span class="panel-title">状态码分布</span>
                <span class="panel-meta">本地日志聚合</span>
              </div>
              <div ref="statusChart" class="mini-chart" />
            </div>
          </el-col>
          <el-col :xs="24" :lg="12">
            <div class="monitor-panel">
              <div class="panel-head">
                <span class="panel-title">世界地区分布</span>
                <span class="panel-meta">颜色越深访问越多</span>
              </div>
              <div ref="regionChart" class="world-map" />
            </div>
          </el-col>
        </el-row>
        <el-row :gutter="12">
          <el-col :xs="24" :lg="12">
            <div class="monitor-panel source-panel">
              <div class="panel-head log-head">
                <span class="panel-title">来源列表</span>
                <div class="log-tools">
                  <el-input v-model="refererQuery.keyword" clearable size="mini" placeholder="ID/来源URL" style="width: 220px" @keyup.enter.native="handleRefererQuery" @clear="handleRefererQuery" />
                  <el-button size="mini" icon="el-icon-search" @click="handleRefererQuery">筛选</el-button>
                </div>
              </div>
              <el-table :data="pagedRefererRows" size="small" row-key="rowId">
                <el-table-column type="expand">
                  <template slot-scope="scope">
                    <div class="source-expand">
                      <button
                        v-if="canOpenLink(scope.row.name)"
                        type="button"
                        class="text-link source-url"
                        @click.stop="openUrl(scope.row.name)"
                      >{{ displayPath(scope.row.name) }}</button>
                      <div v-else class="source-url">{{ displayPath(scope.row.name) }}</div>
                      <div class="muted-line">请求 {{ formatNumber(scope.row.count || 0) }}，流量 {{ formatBytes(scope.row.bytes || 0) }}，错误 {{ formatNumber(scope.row.errorCount || 0) }}</div>
                    </div>
                  </template>
                </el-table-column>
                <el-table-column label="ID" width="80">
                  <template slot-scope="scope">{{ scope.row.rowId || scope.row.rowNo || '-' }}</template>
                </el-table-column>
                <el-table-column label="来源" min-width="260" show-overflow-tooltip>
                  <template slot-scope="scope">
                    <el-button
                      v-if="canOpenLink(scope.row.name)"
                      type="text"
                      class="table-link-button"
                      @click.stop="openUrl(scope.row.name)"
                    >{{ displayPath(scope.row.name) }}</el-button>
                    <span v-else>{{ displayPath(scope.row.name) }}</span>
                  </template>
                </el-table-column>
                <el-table-column label="请求" prop="count" width="90" align="right" />
                <el-table-column label="流量" width="110" align="right">
                  <template slot-scope="scope">{{ formatBytes(scope.row.bytes || 0) }}</template>
                </el-table-column>
                <el-table-column label="操作" width="90" align="center">
                  <template slot-scope="scope">
                    <el-button type="text" size="mini" @click="filterRefererLogs(scope.row)">日志</el-button>
                  </template>
                </el-table-column>
              </el-table>
              <pagination v-show="filteredRefererRows.length > 0" :total="filteredRefererRows.length" :page.sync="refererQuery.pageNum" :limit.sync="refererQuery.pageSize" @pagination="handleRefererPage" />
            </div>
          </el-col>
          <el-col :xs="24" :lg="6">
            <rank-table title="IP排行" :rows="overview.ipTop" />
          </el-col>
          <el-col :xs="24" :lg="6">
            <rank-table title="地区排行" :rows="overview.regionStats" />
          </el-col>
        </el-row>
      </el-tab-pane>
    </el-tabs>

    <el-dialog :title="aiSummaryTitle" :visible.sync="aiSummaryOpen" width="720px" append-to-body>
      <div class="ai-summary-dialog">
        <div class="summary-main">{{ aiSummaryText || '-' }}</div>
        <div v-if="aiSummaryRiskText" class="summary-risk">{{ aiSummaryRiskText }}</div>
        <div v-if="aiSummaryMeta" class="summary-meta">{{ aiSummaryMeta }}</div>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import * as echarts from 'echarts'
import worldJson from '@/assets/maps/world.json'
import { getCdnflyMonitorOverview, listLocalCdnflyAccessLog, listCdnflySite, listCdnflyUrlStats, enqueueCdnflyAccessLogSync, getCdnflyAccessLogSyncQueue } from '@/api/dnsr1/cdnfly'
import { dnsr1StatusText } from '@/utils/dnsr1Status'

echarts.registerMap('world', worldJson)

const RankTable = {
  name: 'RankTable',
  functional: true,
  props: {
    title: String,
    rows: Array,
    status: Boolean,
    linkType: String,
    host: String,
    canOpenLink: Function,
    openLink: Function,
    fullUrlLabel: Boolean
  },
  render(h, ctx) {
    const rows = ctx.props.rows || []
    const statusType = value => {
      const code = Number(value)
      if (code >= 500) return 'danger'
      if (code >= 400) return 'warning'
      if (code >= 300) return 'info'
      return 'success'
    }
    const formatBytes = value => {
      const size = Number(value || 0)
      if (size >= 1024 * 1024 * 1024) return (size / 1024 / 1024 / 1024).toFixed(2) + ' GB'
      if (size >= 1024 * 1024) return (size / 1024 / 1024).toFixed(2) + ' MB'
      if (size >= 1024) return (size / 1024).toFixed(2) + ' KB'
      return size + ' B'
    }
    const displayName = value => {
      const text = String(value || '').trim()
      return (!text || text === '-' || text.toLowerCase() === 'null' || text.toLowerCase() === 'undefined') ? '/' : text
    }
    return h('div', { class: 'monitor-panel rank-panel' }, [
      h('div', { class: 'panel-head' }, [
        h('span', { class: 'panel-title' }, ctx.props.title),
        h('span', { class: 'panel-meta' }, 'TOP ' + rows.length)
      ]),
      h('el-table', { props: { data: rows, size: 'small', height: 320 } }, [
        h('el-table-column', {
          props: { label: 'ID', width: 70, align: 'center' },
          scopedSlots: { default: scope => String(scope.row.rowId || scope.row.rowNo || scope.$index + 1) }
        }),
        h('el-table-column', {
          props: { label: '名称', prop: 'name', minWidth: 180, showOverflowTooltip: true },
          scopedSlots: {
            default: scope => {
              const rawText = displayName(scope.row.name)
              const text = ctx.props.fullUrlLabel && scope.row.openUrl ? String(scope.row.openUrl) : rawText
              if (ctx.props.status) {
                return h('el-tag', { props: { size: 'mini', type: statusType(scope.row.name) } }, text)
              }
              const linkType = ctx.props.linkType
              const host = linkType === 'url' ? (scope.row.host || ctx.props.host) : ''
              const linkValue = scope.row.openUrl || scope.row.targetUrl || scope.row.url || scope.row.name
              const canOpen = linkType && ctx.props.canOpenLink && ctx.props.canOpenLink(linkValue, host, scope.row.protocol)
              if (!canOpen || !ctx.props.openLink) return text
              return h('button', {
                class: 'text-link',
                attrs: { type: 'button', title: '打开链接' },
                on: {
                  click: event => {
                    event.stopPropagation()
                    ctx.props.openLink(scope.row, linkType, ctx.props.host)
                  }
                }
              }, text)
            }
          }
        }),
        h('el-table-column', { props: { label: '请求', prop: 'count', width: 90, align: 'right' } }),
        h('el-table-column', {
          props: { label: '流量', prop: 'bytes', width: 110, align: 'right' },
          scopedSlots: { default: scope => formatBytes(scope.row.bytes) }
        }),
        h('el-table-column', { props: { label: '错误', prop: 'errorCount', width: 80, align: 'right' } })
      ])
    ])
  }
}

export default {
  name: 'Dnsr1CdnflyMonitor',
  components: { RankTable },
  data() {
    return {
      activeView: 'preview',
      quickRange: 'today',
      dateRange: [],
      queryParams: {
        host: '',
        keyword: '',
        scope: 'distributed',
        startTime: '',
        endTime: '',
        limit: 300
      },
      siteQuery: {
        pageNum: 1,
        pageSize: 20,
        sortBy: 'active',
        sortOrder: 'desc'
      },
      urlStatsQuery: {
        pageNum: 1,
        pageSize: 20,
        path: '',
        sortBy: 'urlRequest',
        sortOrder: 'desc'
      },
      logQuery: {
        pageNum: 1,
        pageSize: 20,
        keyword: '',
        path: '',
        ip: '',
        referer: '',
        status: '',
        logType: 'ACCESS'
      },
      refererQuery: {
        pageNum: 1,
        pageSize: 10,
        keyword: ''
      },
      overview: {},
      siteList: [],
      siteTotal: 0,
      urlStatsList: [],
      urlStatsTotal: 0,
      logList: [],
      logTotal: 0,
      overviewLoading: false,
      siteLoading: false,
      urlStatsLoading: false,
      logLoading: false,
      syncing: false,
      syncMessage: '',
      syncQueue: {
        active: 0,
        jobs: []
      },
      syncQueueTimer: null,
      refreshTimer: null,
      overviewPollTimer: null,
      syncQueueHadActive: false,
      aiSummaryOpen: false,
      aiSummaryTitle: '',
      aiSummaryText: '',
      aiSummaryRiskText: '',
      aiSummaryMeta: '',
      lastAutoSyncKey: '',
      lastAutoSyncAt: 0,
      overviewRequestId: 0,
      siteRequestId: 0,
      urlStatsRequestId: 0,
      logRequestId: 0,
      charts: {},
      rangePickerOptions: {
        disabledDate(time) {
          const now = Date.now()
          return time.getTime() > now || time.getTime() < now - 30 * 24 * 3600 * 1000
        }
      }
    }
  },
  computed: {
    metrics() {
      return this.overview.metrics || {}
    },
    freshness() {
      return this.overview.freshness || {}
    },
    freshnessTagType() {
      const map = { FRESH: 'success', DELAYED: 'warning', STALE: 'danger', HISTORICAL: 'info', EMPTY: 'info' }
      return map[this.freshness.status] || 'info'
    },
    hasLogFilters() {
      const query = this.logQuery || {}
      return Boolean((query.keyword || '').trim() || (query.path || '').trim() || (query.ip || '').trim() ||
        (query.referer || '').trim() || (query.status || '').trim() || !['', 'ACCESS'].includes(query.logType || ''))
    },
    sourceText() {
      const source = this.overview.source
      const scope = this.queryParams.scope === 'all' ? '全部解析' : '分发解析'
      if (source === 'local') return scope + ' / 本地日志'
      if (source === 'live') return scope + ' / CDN 实时补充'
      if ((this.overview.monitorHostCount || 0) > 0) {
        return scope + ' / 有效域名 ' + this.overview.monitorHostCount + ' 个，日志未同步'
      }
      return scope + ' / 暂无本地数据'
    },
    summaryRange() {
      return (this.queryParams.startTime || '-') + ' 至 ' + (this.queryParams.endTime || '-')
    },
    metricCards() {
      return [
        { key: 'page', label: '页面访问', value: this.metrics.pageViewCount || 0, sub: '排除静态/接口/爬虫', icon: 'el-icon-view', type: 'green' },
        { key: 'visitor', label: '访客数', value: this.metrics.visitorCount || 0, sub: 'IP + 浏览器去重', icon: 'el-icon-user', type: 'blue' },
        { key: 'total', label: '全部请求', value: this.metrics.requestCount || 0, sub: '等于未筛选日志总数', icon: 'el-icon-data-line', type: 'teal' },
        { key: 'ip', label: 'IP数', value: this.metrics.uniqueIp || 0, sub: '独立访问 IP', icon: 'el-icon-location-outline', type: 'purple' },
        { key: 'error', label: '错误请求数', value: this.metrics.errorCount || 0, sub: '4xx / 5xx', icon: 'el-icon-warning-outline', type: 'red' },
        { key: 'traffic', label: '流量', value: this.metrics.trafficBytes || 0, sub: '下行流量', icon: 'el-icon-connection', type: 'orange', formatter: this.formatBytes },
        { key: 'slow', label: '慢请求', value: this.metrics.slowCount || 0, sub: '响应较慢', icon: 'el-icon-timer', type: 'yellow' },
        { key: 'qps', label: '近5分钟 QPS', value: this.metrics.qps || 0, sub: '按最新完整日志窗口', icon: 'el-icon-odometer', type: 'gray' }
      ]
    },
    refererRows() {
      return (this.overview.refererTop || []).map((row, index) => Object.assign({
        rowNo: index + 1,
        rowId: row.rowId || row.rowNo || index + 1
      }, row))
    },
    filteredRefererRows() {
      const keyword = (this.refererQuery.keyword || '').trim().toLowerCase()
      if (!keyword) return this.refererRows
      return this.refererRows.filter(row => {
        return [row.rowId, row.rowNo, row.name, row.count, row.bytes].some(value => {
          return String(value || '').toLowerCase().indexOf(keyword) !== -1
        })
      })
    },
    pagedRefererRows() {
      const start = (this.refererQuery.pageNum - 1) * this.refererQuery.pageSize
      return this.filteredRefererRows.slice(start, start + this.refererQuery.pageSize)
    },
    worldRows() {
      const rows = this.overview.countryStats || this.overview.countryTop || []
      const bucket = {}
      rows.forEach(row => {
        const name = this.normalizeCountryName(row.name)
        if (!name) return
        bucket[name] = (bucket[name] || 0) + Number(row.count || row.value || 0)
      })
      return Object.keys(bucket).map(name => ({ name, value: bucket[name] }))
    }
  },
  created() {
    this.setQuickRange('today', false)
    this.applyRouteQuery(this.$route.query || {})
  },
  mounted() {
    this.refreshAll()
    this.getSyncQueue()
    this.refreshTimer = setInterval(() => {
      this.refreshAll(false)
    }, 60000)
    window.addEventListener('resize', this.resizeCharts)
  },
  beforeDestroy() {
    window.removeEventListener('resize', this.resizeCharts)
    this.stopSyncQueuePolling()
    if (this.refreshTimer) {
      clearInterval(this.refreshTimer)
      this.refreshTimer = null
    }
    if (this.overviewPollTimer) {
      clearTimeout(this.overviewPollTimer)
      this.overviewPollTimer = null
    }
    Object.keys(this.charts).forEach(key => {
      if (this.charts[key]) this.charts[key].dispose()
    })
  },
  watch: {
    '$route.query': {
      deep: true,
      handler(value) {
        this.applyRouteQuery(value || {})
        this.handleQuery()
      }
    }
  },
  methods: {
    dnsr1StatusText,
    applyRouteQuery(query) {
      this.activeView = this.normalizeView(query && query.view)
      if (query && Object.prototype.hasOwnProperty.call(query, 'host')) {
        this.queryParams.host = this.primaryHost(query.host)
      }
      if (query && Object.prototype.hasOwnProperty.call(query, 'keyword')) {
        this.queryParams.keyword = query.keyword || ''
      }
      if (query && ['all', 'distributed'].includes(query.scope)) {
        this.queryParams.scope = query.scope
      }
    },
    normalizeView(value) {
      const map = {
        overview: 'preview',
        siteLogs: 'accessLogs',
        region: 'visitors',
        status: 'visitors',
        urlReferer: 'visitors'
      }
      const view = map[value] || value || 'preview'
      return ['preview', 'domains', 'accessLogs', 'visitors'].includes(view) ? view : 'preview'
    },
    setQuickRange(type, refresh = true) {
      this.quickRange = type
      this.updateQuickRange()
      if (refresh) this.handleQuery()
    },
    updateQuickRange() {
      const type = this.quickRange
      if (!['today', 'yesterday', '7d', '30d'].includes(type)) return
      const now = new Date()
      let start = new Date(now)
      let end = new Date(now)
      if (type === 'today') {
        start.setHours(0, 0, 0, 0)
      } else if (type === 'yesterday') {
        start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1, 0, 0, 0)
        end = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1, 23, 59, 59)
      } else if (type === '7d') {
        start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 6, 0, 0, 0)
      } else {
        start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 29, 0, 0, 0)
      }
      this.dateRange = [this.formatDate(start), this.formatDate(end)]
      this.applyDateRange()
    },
    handleDateChange() {
      this.quickRange = ''
      this.applyDateRange()
      this.handleQuery()
    },
    applyDateRange() {
      if (!this.dateRange || this.dateRange.length !== 2) return
      let start = new Date(this.dateRange[0].replace(/-/g, '/'))
      const end = new Date(this.dateRange[1].replace(/-/g, '/'))
      if (end.getTime() - start.getTime() > 30 * 24 * 3600 * 1000) {
        start = new Date(end.getTime() - 30 * 24 * 3600 * 1000)
        this.dateRange = [this.formatDate(start), this.formatDate(end)]
      }
      this.queryParams.startTime = this.dateRange[0]
      this.queryParams.endTime = this.dateRange[1]
    },
    baseQuery() {
      this.updateQuickRange()
      this.applyDateRange()
      const query = {
        host: this.queryParams.host,
        keyword: this.queryParams.keyword,
        scope: this.queryParams.scope,
        startTime: this.queryParams.startTime,
        endTime: this.queryParams.endTime,
        limit: this.queryParams.limit
      }
      Object.keys(query).forEach(key => {
        if (query[key] === '' || query[key] === null || query[key] === undefined) delete query[key]
      })
      return query
    },
    siteListQuery() {
      const query = this.baseQuery()
      delete query.host
      return query
    },
    handleScopeChange() {
      this.siteQuery.pageNum = 1
      this.logQuery.pageNum = 1
      this.urlStatsQuery.pageNum = 1
      this.handleQuery()
    },
    handleQuery() {
      this.siteQuery.pageNum = 1
      this.logQuery.pageNum = 1
      this.urlStatsQuery.pageNum = 1
      this.refererQuery.pageNum = 1
      if (this.activeView === 'accessLogs') {
        this.getOverview()
        this.getLogs()
        this.autoSyncLogs('访问日志')
        return
      }
      if (this.activeView === 'domains') {
        this.getOverview()
        this.getSites()
        this.getUrlStats()
        return
      }
      this.getOverview()
      this.getSites()
    },
    refreshAll(autoSync = true) {
      if (this.activeView === 'accessLogs') {
        this.getOverview()
        this.getLogs()
        if (autoSync) this.autoSyncLogs('刷新')
        return
      }
      if (this.activeView === 'domains') {
        this.getOverview()
        this.getSites()
        this.getUrlStats()
        return
      }
      this.getOverview()
      this.getSites()
    },
    handleTabChange() {
      if (this.activeView === 'domains') {
        this.getOverview()
        this.getSites()
        this.getUrlStats()
      }
      if (this.activeView === 'accessLogs') {
        this.getOverview()
        this.getLogs()
        this.autoSyncLogs('访问日志')
      }
      if (this.activeView === 'visitors' || this.activeView === 'preview') {
        this.$nextTick(this.drawCharts)
      }
    },
    getOverview(silent = false) {
      const requestId = ++this.overviewRequestId
      if (!silent) this.overviewLoading = true
      getCdnflyMonitorOverview(this.baseQuery()).then(response => {
        if (requestId !== this.overviewRequestId) return
        this.overview = response.data || {}
        if (this.overview.syncMessage) {
          this.syncMessage = this.overview.syncMessage
        } else if ((this.overview.localTotal || 0) === 0 && this.overview.syncRequired) {
          this.syncMessage = '本地暂无数据，可手动同步最近1小时日志'
        } else if (!this.syncing) {
          this.syncMessage = ''
        }
        if (this.overview.queueStatus === 'REFRESHING') {
          this.scheduleOverviewPoll()
        } else if (this.overviewPollTimer) {
          clearTimeout(this.overviewPollTimer)
          this.overviewPollTimer = null
        }
        this.$nextTick(this.drawCharts)
      }).finally(() => {
        if (!silent && requestId === this.overviewRequestId) this.overviewLoading = false
      })
    },
    scheduleOverviewPoll() {
      if (this.overviewPollTimer) clearTimeout(this.overviewPollTimer)
      this.overviewPollTimer = setTimeout(() => {
        this.overviewPollTimer = null
        this.getOverview(true)
      }, 2500)
    },
    getSites() {
      const requestId = ++this.siteRequestId
      this.siteLoading = true
      listCdnflySite(Object.assign({}, this.siteListQuery(), this.siteQuery)).then(response => {
        if (requestId !== this.siteRequestId) return
        this.siteList = response.rows || []
        this.siteTotal = response.total || 0
      }).finally(() => {
        if (requestId === this.siteRequestId) this.siteLoading = false
      })
    },
    getUrlStats() {
      const requestId = ++this.urlStatsRequestId
      this.urlStatsLoading = true
      listCdnflyUrlStats(Object.assign({}, this.baseQuery(), this.urlStatsQuery)).then(response => {
        if (requestId !== this.urlStatsRequestId) return
        this.urlStatsList = response.rows || []
        this.urlStatsTotal = response.total || 0
      }).finally(() => {
        if (requestId === this.urlStatsRequestId) this.urlStatsLoading = false
      })
    },
    getLogs() {
      const requestId = ++this.logRequestId
      this.logLoading = true
      const query = Object.assign({}, this.baseQuery(), this.logQuery)
      listLocalCdnflyAccessLog(query).then(response => {
        if (requestId !== this.logRequestId) return
        this.logList = response.rows || []
        this.logTotal = response.total || 0
        if (this.logTotal === 0 && this.hasLogFilters) {
          this.syncMessage = '当前筛选条件没有匹配日志，可清除筛选后查看全部请求'
        } else if (this.logTotal === 0) {
          this.syncMessage = this.queryParams.host
            ? '该域名当前范围暂无日志，系统会持续同步，也可手动同步最新数据'
            : '当前范围暂无平台域名日志，可手动同步最新数据'
        } else if (!this.syncing && !((this.syncQueue || {}).active > 0)) {
          this.syncMessage = ''
        }
      }).finally(() => {
        if (requestId === this.logRequestId) this.logLoading = false
      })
    },
    handleLogQuery() {
      this.logQuery.pageNum = 1
      this.getLogs()
    },
    handleSiteQuery() {
      this.siteQuery.pageNum = 1
      this.getSites()
    },
    handleSiteSortChange({ prop, order }) {
      if (!prop) {
        this.siteQuery.sortBy = 'active'
        this.siteQuery.sortOrder = 'desc'
      } else {
        this.siteQuery.sortBy = prop
        this.siteQuery.sortOrder = order === 'ascending' ? 'asc' : 'desc'
      }
      this.siteQuery.pageNum = 1
      this.getSites()
    },
    handleUrlStatsQuery() {
      this.urlStatsQuery.pageNum = 1
      this.getUrlStats()
    },
    handleUrlStatsSortChange({ prop, order }) {
      const map = {
        requestCount: 'urlRequest',
        pv: 'urlPv',
        uv: 'urlUv',
        trafficBytes: 'urlTraffic',
        errorCount: 'urlError',
        lastLogTime: 'urlLatest'
      }
      this.urlStatsQuery.sortBy = map[prop] || 'urlRequest'
      this.urlStatsQuery.sortOrder = order === 'ascending' ? 'asc' : 'desc'
      this.urlStatsQuery.pageNum = 1
      this.getUrlStats()
    },
    handleRefererQuery() {
      this.refererQuery.pageNum = 1
    },
    handleRefererPage() {},
    selectDomain(row) {
      const host = this.primaryHost(row.domain || row.host)
      if (!host) return
      this.queryParams.host = host
      this.queryParams.keyword = ''
      Object.assign(this.logQuery, {
        pageNum: 1,
        keyword: '',
        path: '',
        ip: '',
        referer: '',
        status: '',
        logType: 'ACCESS'
      })
      this.activeView = 'accessLogs'
      this.handleQuery()
    },
    previewDomain(host) {
      const value = this.primaryHost(host)
      if (!value) return
      this.queryParams.host = value
      this.activeView = 'preview'
      this.handleQuery()
      this.$nextTick(this.drawCharts)
    },
    primaryHost(value) {
      const text = String(value || '').trim()
      if (!text) return ''
      return text.split(/[,，\s]+/).filter(Boolean)[0] || text
    },
    canOpenLink(value, host = '', protocol = '') {
      return Boolean(this.buildOpenUrl(value, host, protocol))
    },
    displayPath(value) {
      const text = String(value || '').trim()
      return (!text || text === '-' || text.toLowerCase() === 'null' || text.toLowerCase() === 'undefined') ? '/' : text
    },
    urlStatsLabel(row) {
      const item = row || {}
      const path = this.displayPath(item.uri)
      const host = this.primaryHost(item.host || this.queryParams.host)
      if (!this.queryParams.host && host) {
        return host + (path.charAt(0) === '/' ? path : '/' + path)
      }
      return path
    },
    openTopLink(row, linkType, fallbackHost = '') {
      const host = linkType === 'url' ? (row.host || fallbackHost || this.queryParams.host) : ''
      const value = row.openUrl || row.targetUrl || row.url || row.name
      this.openUrl(value, host, row.protocol)
    },
    openHost(value, protocol = '') {
      const host = this.normalizedHost(value)
      if (!host) return
      window.open(this.urlFromHost(host, protocol), '_blank', 'noopener,noreferrer')
    },
    openUrl(value, host = '', protocol = '') {
      const url = this.buildOpenUrl(value, host, protocol)
      if (!url) return
      window.open(url, '_blank', 'noopener,noreferrer')
    },
    buildOpenUrl(value, host = '', protocol = '') {
      const text = String(value || '').trim()
      if (!text) return ''
      const lower = text.toLowerCase()
      if (['-', 'null', 'undefined', '直接访问', 'direct', 'none'].includes(lower)) return ''
      if (/^https?:\/\//i.test(text)) return text
      if (/^\/\//.test(text)) return window.location.protocol + text
      if (/^[a-z][a-z0-9+.-]*:/i.test(text)) return ''

      const hostText = this.normalizedHost(host)
      if (text.charAt(0) === '/') {
        return hostText ? this.urlFromHost(hostText, protocol) + text : ''
      }

      if (/^[^\s<>]+$/.test(text)) {
        const slashIndex = text.indexOf('/')
        const firstPart = slashIndex > -1 ? text.slice(0, slashIndex) : text
        const candidateHost = this.normalizedHost(firstPart)
        if (candidateHost) {
          return this.urlFromHost(candidateHost, protocol) + (slashIndex > -1 ? text.slice(slashIndex) : '')
        }
        if (hostText) {
          const path = text.charAt(0) === '?' ? '/' + text : '/' + text.replace(/^\/+/, '')
          return this.urlFromHost(hostText, protocol) + path
        }
      }
      return ''
    },
    normalizedHost(value) {
      let text = this.primaryHost(value)
      if (!text) return ''
      text = text.replace(/^https?:\/\//i, '').replace(/^\/\//, '').split('/')[0].trim()
      if (!text || text.indexOf('*') > -1 || /[\s<>]/.test(text)) return ''
      const hostname = text.replace(/:\d+$/, '')
      const hasValidHostname = /^([a-z0-9-]+\.)+[a-z0-9-]+$/i.test(hostname)
      const hasIpv4 = /^\d{1,3}(\.\d{1,3}){3}$/.test(hostname)
      const hasIpv6 = /^\[[0-9a-f:]+\]$/i.test(hostname)
      return (hasValidHostname || hasIpv4 || hasIpv6) ? text : ''
    },
    urlFromHost(host, protocol = '') {
      const scheme = String(protocol || '').replace(':', '').toLowerCase()
      return ((scheme === 'https' || scheme === 'http') ? scheme : 'http') + '://' + host
    },
    filterRefererLogs(row) {
      this.logQuery.referer = row.name === '直接访问' || row.name === '/' ? '' : row.name
      this.logQuery.pageNum = 1
      this.activeView = 'accessLogs'
      this.getLogs()
    },
    syncLatest() {
      this.syncing = true
      const scopeText = this.queryParams.scope === 'all' ? '全部解析' : '分发解析'
      this.syncMessage = this.queryParams.host ? '正在提交该域名同步任务' : '正在提交' + scopeText + '同步任务'
      this.submitSyncJob('已加入同步队列', true).finally(() => {
        this.syncing = false
      })
    },
    autoSyncLogs(reason) {
      if (!this.queryParams.host) return
      const query = {
        scope: this.queryParams.scope,
        host: this.queryParams.host,
        recentTime: '30m'
      }
      const key = [query.scope || '', query.host || '', query.recentTime].join('|')
      const now = Date.now()
      if (this.lastAutoSyncKey === key && now - this.lastAutoSyncAt < 60000) return
      this.lastAutoSyncKey = key
      this.lastAutoSyncAt = now
      this.syncMessage = reason + '正在同步最新日志'
      this.submitSyncJob(reason + '已加入同步队列', false, true, query).catch(() => {
        this.syncMessage = reason + '自动同步提交失败'
      })
    },
    submitSyncJob(messagePrefix, showToast, silent = false, queryOverride = null) {
      return enqueueCdnflyAccessLogSync(queryOverride || this.baseQuery(), { silent }).then(response => {
        const data = response.data || {}
        const duplicate = data.duplicate ? '，已有相同任务在队列中' : ''
        this.syncMessage = messagePrefix + '：' + (data.id || '-') + duplicate
        if (showToast) this.$modal.msgSuccess(this.syncMessage)
        this.syncQueue = data.queue || this.syncQueue
        this.syncQueueHadActive = true
        this.startSyncQueuePolling()
      })
    },
    getSyncQueue() {
      return getCdnflyAccessLogSyncQueue().then(response => {
        const queue = response.data || { active: 0, jobs: [] }
        const wasActive = this.syncQueueHadActive
        this.syncQueue = queue
        if ((queue.active || 0) > 0) {
          this.syncQueueHadActive = true
          this.startSyncQueuePolling()
        } else {
          this.stopSyncQueuePolling()
          if (wasActive) {
            this.syncQueueHadActive = false
            const latest = queue.latest || {}
            if (latest.status === 'FAILED') {
              this.syncMessage = latest.message || '同步任务失败'
            } else if (latest.status === 'SUCCESS') {
              this.syncMessage = latest.message || '同步任务完成'
              this.refreshAll(false)
            }
          }
        }
      })
    },
    startSyncQueuePolling() {
      if (this.syncQueueTimer) return
      this.syncQueueTimer = setInterval(() => {
        this.getSyncQueue()
      }, 4000)
    },
    stopSyncQueuePolling() {
      if (this.syncQueueTimer) {
        clearInterval(this.syncQueueTimer)
        this.syncQueueTimer = null
      }
    },
    syncStatusText(status) {
      return dnsr1StatusText(status, 'sync')
    },
    syncStatusType(status) {
      if (status === 'SUCCESS') return 'success'
      if (status === 'FAILED') return 'danger'
      if (status === 'RUNNING') return 'warning'
      return 'info'
    },
    syncJobTarget(row) {
      if (!row) return '-'
      const scope = row.scope === 'all' ? '全部解析' : '分发解析'
      return row.host || scope
    },
    openAiSummary(row) {
      if (!this.hasAiSummary(row)) return
      const host = this.primaryHost(row.domain || row.host)
      this.aiSummaryTitle = 'AI总描述词 ' + (host || '')
      this.aiSummaryText = row.aiContentDescription || ''
      this.aiSummaryRiskText = row.aiRiskSummary || ''
      this.aiSummaryMeta = '汇总ID：' + (row.aiSummaryId || '-') +
        '，风险：' + this.aiRiskText(row.aiRiskLevel) +
        '，分值：' + (row.aiRiskScore || 0) +
        '，任务：' + (row.aiTaskCount || 0) +
        '，快照：' + (row.aiSnapshotCount || 0) +
        '，时间：' + (row.aiSummaryTime || '-')
      this.aiSummaryOpen = true
    },
    aiRiskText(value) {
      const map = { SAFE: '正常', LOW: '风险', MEDIUM: '风险', HIGH: '违规', CRITICAL: '违法', HIT: '命中' }
      return map[value] || value || '未检测'
    },
    aiRiskType(value) {
      if (value === 'CRITICAL' || value === 'HIT') return 'danger'
      if (value === 'HIGH') return 'warning'
      if (value === 'MEDIUM' || value === 'LOW') return 'info'
      if (value === 'SAFE') return 'success'
      return ''
    },
    hasAiSummary(row) {
      if (!row) return false
      const status = String(row.aiSummaryStatus || '').toUpperCase()
      return status === 'DETECTED' && Boolean(String(row.aiContentDescription || '').trim())
    },
    dataStatusText(value) {
      const map = {
        FRESH: '日志新鲜',
        DELAYED: '同步稍慢',
        STALE: '日志过旧',
        HISTORICAL: '历史范围',
        EMPTY: '暂无日志'
      }
      return map[String(value || '').toUpperCase()] || '暂无日志'
    },
    dataStatusType(value) {
      const map = { FRESH: 'success', DELAYED: 'warning', STALE: 'danger', HISTORICAL: 'info', EMPTY: 'info' }
      return map[String(value || '').toUpperCase()] || 'info'
    },
    requestTypeText(value) {
      const map = { PAGE: '页面', ASSET: '资源', API: '接口', SPIDER: '爬虫', ERROR: '错误', ACCESS: '请求' }
      return map[String(value || '').toUpperCase()] || '请求'
    },
    drawCharts() {
      this.drawTrend()
      this.drawStatus()
      this.drawRegion()
    },
    drawTrend() {
      const el = this.$refs.trendChart
      if (!el) return
      const chart = this.chart('trend', el)
      const rows = this.overview.realtime || []
      chart.setOption({
        tooltip: { trigger: 'axis' },
        grid: { left: 42, right: 24, top: 28, bottom: 36 },
        xAxis: { type: 'category', data: rows.map(item => item.label || item.time), boundaryGap: false },
        yAxis: { type: 'value', minInterval: 1, splitLine: { lineStyle: { color: '#edf1f7' } } },
        series: [{
          name: '请求数',
          type: 'line',
          smooth: true,
          symbolSize: 6,
          data: rows.map(item => Number(item.value || item.count || 0)),
          lineStyle: { color: '#16a34a', width: 2 },
          itemStyle: { color: '#16a34a' },
          areaStyle: { color: 'rgba(22, 163, 74, 0.16)' }
        }]
      })
    },
    drawStatus() {
      const el = this.$refs.statusChart
      if (!el) return
      const chart = this.chart('status', el)
      const rows = this.overview.statusStats || []
      chart.setOption({
        tooltip: { trigger: 'item' },
        legend: { bottom: 0 },
        series: [{
          type: 'pie',
          radius: ['48%', '70%'],
          center: ['50%', '44%'],
          data: rows.map(item => ({ name: item.name, value: item.count })),
          color: ['#16a34a', '#45494f', '#f59e0b', '#ef4444', '#8b5cf6']
        }]
      })
    },
    drawRegion() {
      const el = this.$refs.regionChart
      if (!el) return
      const chart = this.chart('region', el)
      const rows = this.worldRows
      const max = rows.reduce((value, item) => Math.max(value, Number(item.value || 0)), 0)
      chart.setOption({
        tooltip: {
          trigger: 'item',
          formatter: params => params.name + '<br/>访问量：' + this.formatNumber(params.value || 0)
        },
        visualMap: {
          min: 0,
          max: Math.max(1, max),
          left: 8,
          bottom: 8,
          text: ['高', '低'],
          calculable: true,
          inRange: { color: ['#f6f7f8', '#45494f', '#45494f'] }
        },
        series: [{
          name: '地区访问',
          type: 'map',
          map: 'world',
          roam: true,
          zoom: 1.15,
          emphasis: { label: { show: true } },
          itemStyle: { borderColor: '#d5deea', borderWidth: 0.5 },
          data: rows
        }]
      })
    },
    chart(key, el) {
      if (!this.charts[key]) this.charts[key] = echarts.init(el)
      return this.charts[key]
    },
    resizeCharts() {
      Object.keys(this.charts).forEach(key => {
        if (this.charts[key]) this.charts[key].resize()
      })
    },
    statusTagType(value) {
      const code = Number(value)
      if (code >= 500) return 'danger'
      if (code >= 400) return 'warning'
      if (code >= 300) return 'info'
      return 'success'
    },
    regionText(row) {
      const parts = [row.country, row.province, row.city, row.isp].filter(Boolean)
      return parts.length ? parts.join(' / ') : (row.region || '未知')
    },
    displayTimestamp(value) {
      if (!value) return '-'
      const number = Number(value)
      if (!Number.isNaN(number)) return this.formatDate(new Date(number > 1000000000000 ? number : number * 1000))
      return String(value)
    },
    normalizeCountryName(value) {
      const text = String(value || '').trim()
      if (!text || text === '未知' || text === 'null') return ''
      const map = {
        中国: 'China',
        中华人民共和国: 'China',
        香港: 'China',
        台湾: 'China',
        澳门: 'China',
        美国: 'United States',
        英国: 'United Kingdom',
        俄罗斯: 'Russia',
        日本: 'Japan',
        韩国: 'Korea',
        朝鲜: 'Dem. Rep. Korea',
        德国: 'Germany',
        法国: 'France',
        加拿大: 'Canada',
        澳大利亚: 'Australia',
        印度: 'India',
        新加坡: 'Singapore',
        越南: 'Vietnam',
        泰国: 'Thailand',
        马来西亚: 'Malaysia',
        印度尼西亚: 'Indonesia',
        菲律宾: 'Philippines',
        巴西: 'Brazil',
        墨西哥: 'Mexico',
        荷兰: 'Netherlands',
        西班牙: 'Spain',
        意大利: 'Italy',
        土耳其: 'Turkey',
        阿联酋: 'United Arab Emirates'
      }
      return map[text] || text
    },
    formatNumber(value) {
      const number = Number(value || 0)
      return number.toLocaleString()
    },
    formatBytes(value) {
      const size = Number(value || 0)
      if (size >= 1024 * 1024 * 1024) return (size / 1024 / 1024 / 1024).toFixed(2) + ' GB'
      if (size >= 1024 * 1024) return (size / 1024 / 1024).toFixed(2) + ' MB'
      if (size >= 1024) return (size / 1024).toFixed(2) + ' KB'
      return size + ' B'
    },
    formatDuration(value) {
      const seconds = Math.max(0, Number(value || 0))
      if (seconds < 60) return Math.round(seconds) + '秒'
      if (seconds < 3600) return Math.floor(seconds / 60) + '分' + Math.round(seconds % 60) + '秒'
      return Math.floor(seconds / 3600) + '小时' + Math.floor((seconds % 3600) / 60) + '分'
    },
    formatDate(date) {
      const pad = value => String(value).padStart(2, '0')
      return date.getFullYear() + '-' + pad(date.getMonth() + 1) + '-' + pad(date.getDate()) + ' ' +
        pad(date.getHours()) + ':' + pad(date.getMinutes()) + ':' + pad(date.getSeconds())
    }
  }
}
</script>

<style scoped>
.resolve-monitor {
  background: linear-gradient(135deg, #f6f7f8 0%, #f6f7f8 48%, #fff6f1 100%);
  min-height: calc(100vh - 84px);
}

.toolbar-panel,
.monitor-panel,
.metric-card {
  background: rgba(255, 255, 255, 0.86);
  border: 1px solid rgba(230, 232, 235, 0.88);
  border-radius: var(--r-md);
  box-shadow: 0 18px 46px rgba(69, 73, 79, 0.08);
  backdrop-filter: blur(14px);
}

.toolbar-panel {
  padding: 16px 18px 12px;
  margin-bottom: 12px;
}

.quick-range {
  margin-right: 8px;
}

.range-note {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
  color: #697386;
  font-size: 13px;
}

.freshness-bar,
.log-context-bar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px 14px;
  margin-top: 10px;
  padding: 9px 11px;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #526174;
  font-size: 13px;
  line-height: 1.5;
}

.metric-definition {
  margin-top: 8px;
  color: #748196;
  font-size: 12px;
  line-height: 1.55;
}

.filter-note {
  color: #d97706;
}

.sync-text {
  color: #16a34a;
}

.metric-row {
  margin-bottom: 14px;
}

.metric-row ::v-deep .el-col {
  margin-bottom: 14px;
}

.metric-card {
  --tone-rgb: 69, 73, 79;
  position: relative;
  display: flex;
  align-items: center;
  gap: 16px;
  overflow: hidden;
  min-height: 108px;
  padding: 18px 20px;
  isolation: isolate;
  background:
    linear-gradient(145deg, rgba(255, 255, 255, 0.94) 0%, rgba(246, 247, 248, 0.86) 100%),
    linear-gradient(135deg, rgba(var(--tone-rgb), 0.045), rgba(255, 255, 255, 0));
  border: 1px solid rgba(230, 232, 235, 0.9);
  border-radius: var(--r-md);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.98),
    0 12px 28px rgba(62, 82, 114, 0.08),
    0 2px 6px rgba(96, 118, 160, 0.05);
  backdrop-filter: blur(18px) saturate(1.35);
  -webkit-backdrop-filter: blur(18px) saturate(1.35);
  transition: border-color 0.2s ease, box-shadow 0.2s ease, transform 0.2s ease;
}

.metric-card:hover {
  border-color: rgba(var(--tone-rgb), 0.2);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 1),
    0 16px 34px rgba(56, 84, 128, 0.12),
    0 4px 10px rgba(var(--tone-rgb), 0.05);
  transform: translateY(-2px);
}

.metric-card::before {
  content: '';
  position: absolute;
  pointer-events: none;
}

.metric-card::before {
  inset: 1px;
  z-index: -1;
  border-radius: 7px;
  background: linear-gradient(118deg, rgba(255, 255, 255, 0.66) 0%, rgba(255, 255, 255, 0.16) 48%, transparent 72%);
}

.metric-icon {
  position: relative;
  z-index: 1;
  flex: 0 0 54px;
  width: 54px;
  height: 54px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--r-md);
  font-size: 26px;
  background:
    linear-gradient(145deg, rgba(255, 255, 255, 0.94), rgba(255, 255, 255, 0.56)),
    rgba(var(--tone-rgb), 0.06);
  color: rgb(var(--tone-rgb));
  border: 1px solid rgba(230, 232, 235, 0.92);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.96),
    0 8px 18px rgba(var(--tone-rgb), 0.08);
}

.metric-card.tone-green { --tone-rgb: 24, 166, 96; }
.metric-card.tone-blue { --tone-rgb: 69, 73, 79; }
.metric-card.tone-red { --tone-rgb: 255, 73, 91; }
.metric-card.tone-teal { --tone-rgb: 13, 158, 146; }
.metric-card.tone-purple { --tone-rgb: 69, 73, 79; }
.metric-card.tone-orange { --tone-rgb: 255, 126, 51; }
.metric-card.tone-yellow { --tone-rgb: 231, 145, 16; }
.metric-card.tone-gray { --tone-rgb: 100, 116, 139; }

.metric-body {
  position: relative;
  z-index: 1;
  flex: 1;
  min-width: 0;
  padding-left: 0;
}

.metric-label {
  color: #6b778d;
  font-size: 14px;
  line-height: 20px;
  font-weight: 800;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.metric-value {
  margin-top: 6px;
  color: #121826;
  font-size: 30px;
  line-height: 1.12;
  font-weight: 800;
  letter-spacing: 0;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
  text-shadow: 0 1px 0 rgba(255, 255, 255, 0.7);
}

.metric-sub {
  margin-top: 6px;
  color: #718199;
  font-size: 13px;
  line-height: 18px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

@media (max-width: 768px) {
  .metric-card {
    min-height: 96px;
    padding: 15px;
    gap: 12px;
  }

  .metric-icon {
    flex-basis: 48px;
    width: 48px;
    height: 48px;
    border-radius: var(--r-md);
    font-size: 23px;
  }

  .metric-body {
    padding-left: 0;
  }

  .metric-label {
    font-size: 14px;
    line-height: 20px;
  }

  .metric-value {
    margin-top: 5px;
    font-size: 25px;
  }

  .metric-sub {
    margin-top: 7px;
    font-size: 12px;
    line-height: 18px;
  }
}

.report-tabs {
  background: rgba(255, 255, 255, 0.78);
  border: 1px solid rgba(230, 232, 235, 0.88);
  border-radius: var(--r-md);
  padding: 0 16px 16px;
  box-shadow: 0 20px 54px rgba(69, 73, 79, 0.07);
  backdrop-filter: blur(14px);
}

.monitor-panel {
  padding: 14px;
  margin-bottom: 12px;
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 32px;
  margin-bottom: 10px;
}

.panel-title {
  font-weight: 600;
  color: #1f2937;
}

.panel-meta {
  color: #8a94a6;
  font-size: 13px;
}

.trend-chart {
  height: 340px;
}

.mini-chart {
  height: 320px;
}

.world-map {
  height: 380px;
}

.log-head {
  align-items: flex-start;
}

.domain-tools {
  display: flex;
  align-items: center;
  gap: 10px;
}

.log-tools {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 8px;
}

.source-panel {
  min-height: 382px;
}

.url-stats-panel {
  margin-top: 12px;
}

.source-expand {
  padding: 6px 18px;
}

.source-url {
  color: #1f2937;
  line-height: 1.6;
  word-break: break-all;
}

.table-link-button {
  display: inline-block;
  line-height: 22px;
  max-width: 100%;
  min-height: 24px;
  overflow: visible;
  padding: 1px 0 2px;
  vertical-align: baseline;
}

.table-link-button >>> span {
  display: inline-block;
  line-height: 22px;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.text-link {
  max-width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: #45494f;
  cursor: pointer;
  font: inherit;
  line-height: 1.6;
  overflow: hidden;
  text-align: left;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.text-link:hover {
  color: #45494f;
}

.source-url.text-link {
  display: block;
  white-space: normal;
}

.strong-line {
  color: #16a34a;
}

.muted-line {
  color: #909399;
  font-size: 12px;
  line-height: 1.4;
}

.danger {
  color: #ef4444;
}

.mobile-data-list {
  display: none;
}

.empty-state {
  padding: 40px 16px;
  color: #909399;
  text-align: center;
}

.mobile-data-card {
  margin-bottom: 10px;
  padding: 13px;
  border: 1px solid #e6e8eb;
  border-radius: var(--r-md);
  background: #fff;
  box-shadow: 0 5px 16px rgba(41, 45, 51, 0.06);
}

.mobile-card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.mobile-domain-link {
  min-width: 0;
  max-width: 72%;
  padding: 0;
  overflow: hidden;
  font-size: 15px;
  font-weight: 700;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mobile-stat-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 7px;
  margin: 12px 0;
}

.mobile-stat-grid > div {
  min-width: 0;
  padding: 8px 5px;
  border-radius: var(--r-md);
  background: #f6f7f8;
  text-align: center;
}

.mobile-stat-grid span,
.mobile-stat-grid strong {
  display: block;
}

.mobile-stat-grid span {
  overflow: hidden;
  color: #8590a3;
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mobile-stat-grid strong {
  margin-top: 4px;
  color: #233044;
  font-size: 15px;
  font-variant-numeric: tabular-nums;
}

.mobile-card-meta {
  margin-top: 6px;
  overflow-wrap: anywhere;
  color: #78859a;
  font-size: 12px;
  line-height: 1.5;
}

.mobile-ai-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-top: 10px;
  padding-top: 9px;
  border-top: 1px solid #edf1f6;
  color: #526174;
  font-size: 12px;
}

.mobile-log-time {
  color: #5f6c80;
  font-size: 12px;
}

.mobile-path {
  display: block;
  width: 100%;
  margin: 9px 0;
  overflow-wrap: anywhere;
  color: #344054;
  font-size: 13px;
  line-height: 1.55;
  white-space: normal;
}

.ai-summary-line {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 4px;
}

.summary-btn {
  display: -webkit-box;
  width: 100%;
  max-height: 42px;
  overflow: hidden;
  padding: 0;
  border: 0;
  background: transparent;
  color: #344054;
  text-align: left;
  line-height: 1.45;
  cursor: pointer;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}

.summary-btn:hover {
  color: #45494f;
}

.ai-summary-dialog {
  max-height: 60vh;
  overflow: auto;
  line-height: 1.7;
  color: #344054;
}

.summary-main,
.summary-risk,
.summary-meta {
  white-space: pre-wrap;
}

.summary-risk,
.summary-meta {
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid #e5e9f2;
  color: #667085;
}

.ml8 {
  margin-left: 8px;
}

@media (max-width: 768px) {
  .resolve-monitor {
    padding: 10px;
  }

  .toolbar-panel,
  .monitor-panel {
    padding: 12px;
  }

  .toolbar-panel >>> .el-form-item {
    display: block;
    margin-right: 0;
  }

  .toolbar-panel >>> .el-form-item__label {
    float: none;
    display: block;
    width: auto !important;
    padding: 0 0 5px;
    text-align: left;
  }

  .toolbar-panel >>> .el-form-item__content {
    display: block;
    margin-left: 0 !important;
  }

  .toolbar-panel >>> .el-select,
  .toolbar-panel >>> .el-input {
    width: 100% !important;
  }

  .toolbar-panel >>> .el-date-editor {
    width: 100% !important;
  }

  .quick-range {
    display: flex;
    width: 100%;
    margin: 0 0 8px;
  }

  .quick-range >>> .el-button {
    flex: 1;
    padding-right: 8px;
    padding-left: 8px;
  }

  .freshness-bar,
  .log-context-bar {
    align-items: flex-start;
    gap: 5px 10px;
  }

  .report-tabs {
    padding: 0 8px 10px;
  }

  .report-tabs >>> .el-tabs__item {
    padding: 0 10px;
    font-size: 13px;
  }

  .panel-head,
  .log-head {
    display: block;
  }

  .panel-meta,
  .domain-tools {
    display: block;
    margin-top: 5px;
  }

  .log-tools {
    display: grid;
    grid-template-columns: 1fr 1fr;
    width: 100%;
    margin-top: 10px;
    justify-content: flex-start;
  }

  .log-tools >>> .el-input,
  .log-tools >>> .el-select {
    width: 100% !important;
  }

  .desktop-data-table {
    display: none;
  }

  .mobile-data-list {
    display: block;
  }

  .mobile-stat-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .trend-chart {
    height: 260px;
  }

  .ai-summary-dialog {
    max-height: 70vh;
  }
}
</style>
