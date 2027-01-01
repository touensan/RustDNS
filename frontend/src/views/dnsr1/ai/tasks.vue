<template>
  <div class="app-container ai-task-page">
    <el-form :model="queryParams" ref="queryForm" size="small" :inline="true" label-width="84px">
      <el-form-item label="检测ID">
        <el-input v-model="queryParams.id" placeholder="检测ID" clearable style="width: 120px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="解析域名">
        <el-input v-model="queryParams.fqdn" placeholder="域名关键词" clearable style="width: 190px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="对应用户">
        <el-input v-model="queryParams.userName" placeholder="用户名" clearable style="width: 150px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="来源">
        <el-select v-model="queryParams.sourceType" clearable style="width: 140px" @change="handleQuery">
          <el-option label="链接" value="URL" />
          <el-option label="SPA路由" value="SPA_ROUTE" />
          <el-option label="文本" value="TEXT" />
          <el-option label="图片" value="IMAGE" />
        </el-select>
      </el-form-item>
      <el-form-item label="候选ID">
        <el-input v-model="queryParams.monitorCandidateId" placeholder="候选ID" clearable style="width: 120px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="快照ID">
        <el-input v-model="queryParams.snapshotId" placeholder="快照ID" clearable style="width: 120px" @keyup.enter.native="handleQuery" />
      </el-form-item>
      <el-form-item label="模型状态">
        <el-select v-model="queryParams.modelStatus" clearable style="width: 140px">
          <el-option label="待提交" value="PENDING" />
          <el-option label="队列中" value="SUBMITTED" />
          <el-option label="已完成" value="COMPLETED" />
          <el-option label="失败" value="FAILED" />
        </el-select>
      </el-form-item>
      <el-form-item label="风控标签">
        <el-select v-model="queryParams.riskLabelFilter" clearable style="width: 130px" @change="handleQuery">
          <el-option v-for="item in aiRiskLabelOptions" :key="item.value" :label="item.label" :value="item.value" />
        </el-select>
      </el-form-item>
      <el-form-item>
        <el-button type="primary" icon="el-icon-search" @click="handleQuery">搜索</el-button>
        <el-button icon="el-icon-refresh" @click="resetQuery">重置</el-button>
        <el-button icon="el-icon-download" @click="handleExport">导出</el-button>
        <el-radio-group v-model="viewMode" size="mini" class="task-view-mode" @change="handleViewModeChange">
          <el-radio-button label="domain">域名表格</el-radio-button>
          <el-radio-button label="table">明细表格</el-radio-button>
        </el-radio-group>
      </el-form-item>
    </el-form>

    <el-table
      v-if="viewMode === 'domain'"
      key="task-domain-table"
      v-loading="loading"
      :data="groupedTaskList"
      class="task-domain-table"
      row-key="host"
      :expand-row-keys="expandedTaskDomains"
      @expand-change="handleTaskDomainExpand"
    >
      <el-table-column type="expand" width="48">
        <template slot-scope="scope">
          <div class="domain-inner-panel" v-loading="domainTaskState(scope.row.host).loading">
            <el-table :data="domainTaskState(scope.row.host).rows" size="mini" class="inner-table" height="360">
              <el-table-column label="检测任务 / URL" min-width="260">
                <template slot-scope="inner">
                  <div class="task-review-line">
                    <span>#{{ inner.row.id }}</span>
                    <el-button v-if="canReview(inner.row)" key="pending" v-hasPermi="['dnsr1:ai:task:review', 'dnsr1:risk:task:review']"
                               class="ai-review-open" size="mini" type="primary" plain icon="el-icon-finished" @click.stop="openReview(inner.row)">复核</el-button>
                    <el-button v-else-if="hasReview(inner.row)" key="reviewed" size="mini" type="text"
                               class="ai-review-history" @click.stop="openReview(inner.row)">已复核</el-button>
                  </div>
                  <button type="button" class="url-link" :title="displayUrl(inner.row)" @click.stop="openUrl(displayUrl(inner.row))">{{ displayUrl(inner.row) || '-' }}</button>
                  <div v-if="taskDescription(inner.row)" class="url-desc-line">{{ taskDescription(inner.row) }}</div>
                </template>
              </el-table-column>
              <el-table-column label="来源" prop="sourceType" width="90" align="center" />
              <el-table-column label="状态" width="90" align="center">
                <template slot-scope="inner">
                  <el-tag size="mini" :type="detectionStatusType(inner.row)">{{ detectionStatusText(inner.row) }}</el-tag>
                </template>
              </el-table-column>
              <el-table-column label="风控" width="90" align="center">
                <template slot-scope="inner">
                  <el-tag size="mini" :type="riskLabelType(taskRiskLabel(inner.row))">{{ taskRiskLabel(inner.row) || '-' }}</el-tag>
                </template>
              </el-table-column>
              <el-table-column label="分值" prop="riskScore" width="70" align="center" />
              <el-table-column label="怀疑" prop="suspicionScore" width="70" align="center" />
              <el-table-column label="环境" width="90" align="center">
                <template slot-scope="inner">
                  <el-tag size="mini" :type="environmentType(inner.row)">{{ environmentText(inner.row) }}</el-tag>
                </template>
              </el-table-column>
              <el-table-column label="快照" width="90" align="center">
                <template slot-scope="inner">{{ inner.row.snapshotId || '-' }}</template>
              </el-table-column>
              <el-table-column label="创建时间" prop="createTime" width="150" show-overflow-tooltip />
              <el-table-column label="操作" width="210" align="center">
                <template slot-scope="inner">
                  <el-button size="mini" type="text" icon="el-icon-view" @click="openDescription(inner.row, '描述词')">描述</el-button>
                  <el-button v-if="inner.row.snapshotId" size="mini" type="text" icon="el-icon-folder-opened" @click="handleDomainCommand('snapshots', inner.row)">快照</el-button>
                  <el-button v-if="canOpenCommander(inner.row)" size="mini" type="text" icon="el-icon-tickets" @click="openCommander(inner.row)">指挥记录</el-button>
                </template>
              </el-table-column>
            </el-table>
            <el-pagination
              class="inner-pagination"
              small
              background
              layout="total, sizes, prev, pager, next"
              :total="domainTaskState(scope.row.host).total"
              :page-size="domainTaskState(scope.row.host).pageSize"
              :current-page="domainTaskState(scope.row.host).pageNum"
              :page-sizes="[5, 10, 20, 50]"
              @size-change="handleDomainTaskSizeChange(scope.row.host, $event)"
              @current-change="handleDomainTaskPageChange(scope.row.host, $event)"
            />
          </div>
        </template>
      </el-table-column>
      <el-table-column label="解析域名" min-width="220" show-overflow-tooltip>
        <template slot-scope="scope">
          <el-dropdown trigger="click" @command="handleDomainCommand($event, domainLatest(scope.row))">
            <button type="button" class="domain-link">
              {{ scope.row.host }}<i class="el-icon-arrow-down el-icon--right" />
            </button>
            <el-dropdown-menu slot="dropdown">
              <el-dropdown-item v-if="canOpenMonitor(domainLatest(scope.row))" command="monitorPreview" icon="el-icon-data-line">解析监控</el-dropdown-item>
              <el-dropdown-item v-if="canOpenMonitor(domainLatest(scope.row))" command="monitorLogs" icon="el-icon-document">访问日志</el-dropdown-item>
              <el-dropdown-item command="aiDomains" icon="el-icon-menu">检测域名</el-dropdown-item>
              <el-dropdown-item command="snapshots" icon="el-icon-folder-opened">快照证据</el-dropdown-item>
            </el-dropdown-menu>
          </el-dropdown>
          <div class="muted-line">最近检测 {{ domainLatest(scope.row).createTime || scope.row.latestTime || '-' }}</div>
        </template>
      </el-table-column>
      <el-table-column label="域名概况" width="230">
        <template slot-scope="scope">
          <div class="task-domain-stats">
            <el-tag size="mini">记录 {{ scope.row.totalCount || 0 }}</el-tag>
            <el-tag v-if="scope.row.riskCount" size="mini" type="danger">风险 {{ scope.row.riskCount }}</el-tag>
            <el-tag v-if="scope.row.queuedCount" size="mini" type="warning">排队 {{ scope.row.queuedCount }}</el-tag>
            <el-tag v-if="scope.row.failedCount" size="mini" type="danger">累计失败 {{ scope.row.failedCount }}</el-tag>
            <el-tag v-if="scope.row.latest" size="mini" :type="detectionStatusType(scope.row.latest)">最近{{ detectionStatusText(scope.row.latest) }}</el-tag>
            <el-tag v-if="scope.row.riskLabel && scope.row.riskLabel !== '检测失败'" size="mini" :type="riskLabelType(scope.row.riskLabel)">{{ scope.row.riskLabel }}</el-tag>
          </div>
        </template>
      </el-table-column>
      <el-table-column label="最近描述词" min-width="360">
        <template slot-scope="scope">
          <button type="button" class="desc-btn" @click="openDescription(domainLatest(scope.row), '域名最近描述')">
            {{ taskDescription(domainLatest(scope.row)) || domainLatest(scope.row).domainPurposeSummary || '-' }}
          </button>
        </template>
      </el-table-column>
      <el-table-column label="操作" width="170" align="center">
        <template slot-scope="scope">
          <el-button size="mini" type="text" icon="el-icon-search" @click="openDomainDetail(scope.row)">明细</el-button>
          <el-button size="mini" type="text" icon="el-icon-folder-opened" @click="handleDomainCommand('snapshots', domainLatest(scope.row))">快照</el-button>
        </template>
      </el-table-column>
    </el-table>

    <el-table
      v-else
      key="task-detail-table"
      v-loading="loading"
      :data="taskList"
      row-key="id"
      :expand-row-keys="expandedTaskRows"
      @expand-change="handleTaskRowExpand"
    >
      <el-table-column type="expand">
        <template slot-scope="scope">
          <div class="task-expand">
            <el-descriptions :column="3" size="small" border>
              <el-descriptions-item label="候选ID">{{ scope.row.monitorCandidateId || '-' }}</el-descriptions-item>
              <el-descriptions-item label="快照ID">{{ scope.row.snapshotId || '-' }}</el-descriptions-item>
              <el-descriptions-item label="快照编号">{{ scope.row.snapshotNo || '-' }}</el-descriptions-item>
              <el-descriptions-item label="URL形态">{{ scope.row.urlShape || '-' }}</el-descriptions-item>
              <el-descriptions-item label="入队原因">{{ scope.row.detectReason || '-' }}</el-descriptions-item>
              <el-descriptions-item label="快照模式">{{ scope.row.snapshotMode || '-' }}</el-descriptions-item>
              <el-descriptions-item label="快照类型">{{ scope.row.snapshotSourceType || '-' }}</el-descriptions-item>
              <el-descriptions-item label="HTTP">{{ scope.row.snapshotHttpStatus || '-' }}</el-descriptions-item>
              <el-descriptions-item label="环境状态">{{ environmentText(scope.row) }}</el-descriptions-item>
              <el-descriptions-item label="Content-Type">{{ scope.row.snapshotContentType || '-' }}</el-descriptions-item>
              <el-descriptions-item label="大小">{{ formatBytes(scope.row.snapshotContentLength || 0) }}</el-descriptions-item>
              <el-descriptions-item label="过期时间">{{ scope.row.snapshotFileExpireTime || '-' }}</el-descriptions-item>
              <el-descriptions-item label="汇总ID">{{ scope.row.domainSummaryId || '-' }}</el-descriptions-item>
            </el-descriptions>
            <div class="expand-block">
              <div class="expand-title">分数与环境依据</div>
              <div class="component-stats">
                <el-tag size="mini">风险分 {{ scope.row.riskScore || 0 }}</el-tag>
                <el-tag size="mini" type="warning">怀疑分 {{ scope.row.suspicionScore || 0 }}</el-tag>
                <el-tag size="mini" :type="environmentType(scope.row)">环境 {{ environmentText(scope.row) }}</el-tag>
              </div>
              <div class="expand-text">{{ scope.row.suspicionReason || '暂无分数解释' }}</div>
              <div v-if="environmentProfiles(scope.row).length" class="environment-grid">
                <div v-for="profile in environmentProfiles(scope.row)" :key="profile.key || profile.label" class="environment-item">
                  <el-tag size="mini" :type="profile.suspicious ? 'warning' : 'success'">{{ profile.label || profile.key }}</el-tag>
                  <span>HTTP {{ profile.httpStatus || '-' }}</span>
                  <span>文本 {{ profile.textLength || 0 }}</span>
                  <span v-if="profile.challengeSignals && profile.challengeSignals.length" class="component-risk">{{ shortJoin(profile.challengeSignals, 4) }}</span>
                </div>
              </div>
            </div>
            <div class="expand-block">
              <div class="expand-title">快照描述</div>
              <div class="expand-text">{{ scope.row.snapshotAiDescription || scope.row.snapshotDescription || '-' }}</div>
            </div>
            <div class="expand-block">
              <div class="expand-title">快照内容</div>
              <div class="snapshot-links">
                <a v-if="scope.row.snapshotFinalUrl" :href="scope.row.snapshotFinalUrl" target="_blank" rel="noopener noreferrer">最终URL</a>
                <a v-if="scope.row.snapshotHtmlPath" :href="fileUrl(scope.row.snapshotHtmlPath)" target="_blank" rel="noopener noreferrer">HTML</a>
                <a v-if="scope.row.snapshotTextPath" :href="fileUrl(scope.row.snapshotTextPath)" target="_blank" rel="noopener noreferrer">文本</a>
                <a v-if="scope.row.snapshotAssetManifestPath" :href="fileUrl(scope.row.snapshotAssetManifestPath)" target="_blank" rel="noopener noreferrer">组件清单</a>
                <a v-if="scope.row.snapshotImagePath" :href="fileUrl(scope.row.snapshotImagePath)" target="_blank" rel="noopener noreferrer">图片</a>
              </div>
              <img v-if="scope.row.snapshotImagePath" class="snapshot-image" :src="fileUrl(scope.row.snapshotImagePath)" alt="snapshot" />
              <div v-if="scope.row.snapshotTextExcerpt" class="expand-text">{{ scope.row.snapshotTextExcerpt }}</div>
            </div>
            <div v-if="assetSummary(scope.row)" class="expand-block">
              <div class="expand-title">首层组件</div>
              <div class="component-stats">
                <el-tag size="mini">组件 {{ assetSummary(scope.row).count || 0 }}</el-tag>
                <el-tag size="mini" type="danger">优先 {{ assetSummary(scope.row).highPriorityCount || 0 }}</el-tag>
                <el-tag size="mini" type="warning">二维码样式 {{ assetSummary(scope.row).qrcodeLikeCount || 0 }}</el-tag>
                <el-tag v-if="assetSummary(scope.row).riskSignalCount" size="mini" type="danger">静态风险 {{ assetSummary(scope.row).riskSignalCount }}</el-tag>
                <el-tag v-if="assetSummary(scope.row).decodedUrlCount" size="mini" type="warning">解码URL {{ assetSummary(scope.row).decodedUrlCount }}</el-tag>
              </div>
              <div class="component-list">
                <div v-for="(asset, index) in topAssets(scope.row)" :key="index" class="component-item">
                  <el-tag size="mini" :type="asset.priority === 'HIGH' ? 'danger' : asset.priority === 'MEDIUM' ? 'warning' : 'info'">{{ asset.priority }}</el-tag>
                  <span class="component-kind">{{ asset.kind || asset.tag }}</span>
                  <el-tag v-if="asset.cacheStatus" size="mini" :type="asset.cacheStatus === 'SUCCESS' ? 'success' : asset.cacheStatus === 'FAILED' ? 'danger' : 'info'">
                    {{ asset.cacheStatus === 'SUCCESS' ? '已缓存' : asset.cacheStatus === 'FAILED' ? '未缓存' : '仅记录' }}
                  </el-tag>
                  <a v-if="asset.cachePath" :href="fileUrl(asset.cachePath)" target="_blank" rel="noopener noreferrer">本地缓存</a>
                  <a v-if="asset.resolvedUrl" class="source-link" :href="asset.resolvedUrl" target="_blank" rel="noopener noreferrer">源地址</a>
                  <el-tag v-for="signal in (asset.riskSignals || [])" :key="signal" size="mini" type="danger">{{ signal }}</el-tag>
                  <span v-if="asset.decodedUrlCount" class="component-risk">解出 {{ asset.decodedUrlCount }} 个URL</span>
                  <span class="component-url" :title="asset.cacheMessage || asset.url">{{ asset.url }}</span>
                </div>
              </div>
            </div>
            <div v-if="hasSpaEvidence(scope.row)" class="expand-block">
              <div class="expand-title">SPA隐藏路由与静态证据</div>
              <div class="component-stats">
                <el-tag v-for="tag in spaEvidenceTags(scope.row)" :key="tag.label" size="mini" :type="tag.type">{{ tag.label }}</el-tag>
              </div>
              <div class="spa-evidence-detail">
                <div v-if="spaEvidenceRoutes(scope.row).length">隐藏路由：{{ shortJoin(spaEvidenceRoutes(scope.row), 8) }}</div>
                <div v-if="spaEvidenceChunks(scope.row).length">高风险chunk：{{ shortJoin(spaEvidenceChunks(scope.row), 8) }}</div>
                <div v-if="spaEvidenceTerms(scope.row).length">业务词：{{ shortJoin(spaEvidenceTerms(scope.row), 10) }}</div>
                <div v-if="spaEvidenceDecodedUrls(scope.row).length">混淆/编码解出URL：{{ shortJoin(spaEvidenceDecodedUrls(scope.row), 6) }}</div>
                <div v-if="spaEvidenceSourceAssets(scope.row).length">来源静态文件：{{ shortJoin(spaEvidenceSourceAssets(scope.row), 4) }}</div>
              </div>
              <div class="spa-hint">这些路径可能只存在于前端 Router 或动态 chunk，不一定出现在 CDN/nginx/反向代理访问日志。</div>
            </div>
            <div class="expand-block">
              <div class="expand-title">域名总描述词</div>
              <div class="expand-text">{{ scope.row.domainPurposeSummary || '-' }}</div>
              <div class="expand-risk">{{ scope.row.domainRiskSummary || '' }}</div>
            </div>
          </div>
        </template>
      </el-table-column>
      <el-table-column label="检测ID" prop="id" width="106" align="center">
        <template slot-scope="scope">
          <div>{{ scope.row.id }}</div>
          <el-button v-if="canReview(scope.row)" key="pending" v-hasPermi="['dnsr1:ai:task:review', 'dnsr1:risk:task:review']"
                     class="ai-review-open" size="mini" type="primary" plain icon="el-icon-finished" @click.stop="openReview(scope.row)">复核</el-button>
          <el-button v-else-if="hasReview(scope.row)" key="reviewed" size="mini" type="text"
                     class="ai-review-history" @click.stop="openReview(scope.row)">已复核</el-button>
        </template>
      </el-table-column>
      <el-table-column label="解析域名" min-width="180" show-overflow-tooltip>
        <template slot-scope="scope">
          <el-dropdown v-if="rowHost(scope.row)" trigger="click" @command="handleDomainCommand($event, scope.row)">
            <button type="button" class="domain-link">
              {{ rowHost(scope.row) }}<i class="el-icon-arrow-down el-icon--right" />
            </button>
            <el-dropdown-menu slot="dropdown">
              <el-dropdown-item v-if="canOpenMonitor(scope.row)" command="monitorPreview" icon="el-icon-data-line">解析监控</el-dropdown-item>
              <el-dropdown-item v-if="canOpenMonitor(scope.row)" command="monitorDomains" icon="el-icon-s-grid">域名列表</el-dropdown-item>
              <el-dropdown-item v-if="canOpenMonitor(scope.row)" command="monitorLogs" icon="el-icon-document">访问日志</el-dropdown-item>
              <el-dropdown-item command="aiDomains" icon="el-icon-menu">检测域名</el-dropdown-item>
              <el-dropdown-item command="snapshots" icon="el-icon-folder-opened">快照证据</el-dropdown-item>
            </el-dropdown-menu>
          </el-dropdown>
          <span v-else>-</span>
        </template>
      </el-table-column>
      <el-table-column label="对应用户" prop="userName" width="130" show-overflow-tooltip />
      <el-table-column label="域名URL" min-width="260" show-overflow-tooltip>
        <template slot-scope="scope">
          <button
            v-if="displayUrl(scope.row)"
            type="button"
            class="url-link"
            @click.stop="openUrl(displayUrl(scope.row))"
          >{{ displayUrl(scope.row) }}</button>
              <span v-else>-</span>
              <div v-if="taskDescription(scope.row)" class="url-desc-line">
                {{ taskDescription(scope.row) }}
              </div>
            </template>
          </el-table-column>
          <el-table-column label="来源" prop="sourceType" width="100" align="center" />
      <el-table-column label="SPA证据" min-width="280">
        <template slot-scope="scope">
          <div v-if="hasSpaEvidence(scope.row)" class="spa-evidence-cell">
            <div class="spa-tag-row">
              <el-tag v-for="tag in spaEvidenceTags(scope.row)" :key="tag.label" size="mini" :type="tag.type">{{ tag.label }}</el-tag>
            </div>
            <div v-if="spaEvidenceRoutes(scope.row).length" class="spa-evidence-line">隐藏路由：{{ shortJoin(spaEvidenceRoutes(scope.row), 3) }}</div>
            <div v-if="spaEvidenceChunks(scope.row).length" class="spa-evidence-line">高危chunk：{{ shortJoin(spaEvidenceChunks(scope.row), 3) }}</div>
            <div v-if="spaEvidenceTerms(scope.row).length" class="spa-evidence-line">业务词：{{ shortJoin(spaEvidenceTerms(scope.row), 4) }}</div>
          </div>
          <span v-else class="muted-line">暂无</span>
        </template>
      </el-table-column>
      <el-table-column label="检测状态" width="100" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="detectionStatusType(scope.row)">
            {{ detectionStatusText(scope.row) }}
          </el-tag>
        </template>
      </el-table-column>
      <el-table-column label="候选/快照" width="120" align="center">
        <template slot-scope="scope">
          <div>{{ scope.row.monitorCandidateId || '-' }}</div>
          <div class="muted-line">{{ scope.row.snapshotId || '-' }}</div>
        </template>
      </el-table-column>
      <el-table-column label="风控" width="90" align="center">
        <template slot-scope="scope"><el-tag size="mini" :type="riskLabelType(taskRiskLabel(scope.row))">{{ taskRiskLabel(scope.row) || '-' }}</el-tag></template>
      </el-table-column>
      <el-table-column label="分值" prop="riskScore" width="80" align="center" />
      <el-table-column label="怀疑分" width="90" align="center">
        <template slot-scope="scope">
          <el-tag v-if="(scope.row.suspicionScore || 0) >= 70" size="mini" type="warning">{{ scope.row.suspicionScore }}</el-tag>
          <span v-else>{{ scope.row.suspicionScore === undefined || scope.row.suspicionScore === null ? '-' : scope.row.suspicionScore }}</span>
        </template>
      </el-table-column>
      <el-table-column label="环境" width="100" align="center">
        <template slot-scope="scope">
          <el-tag size="mini" :type="environmentType(scope.row)">{{ environmentText(scope.row) }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column label="置信度" width="100" align="center">
        <template slot-scope="scope">
          <el-tag v-if="scope.row.lowConfidenceFlag === 1" size="mini" type="warning">低 {{ scope.row.confidenceScore || '-' }}</el-tag>
          <span v-else>{{ scope.row.confidenceScore === undefined || scope.row.confidenceScore === null ? '-' : scope.row.confidenceScore }}</span>
        </template>
      </el-table-column>
      <el-table-column label="描述词" min-width="260">
        <template slot-scope="scope">
          <button type="button" class="desc-btn" @click="openDescription(scope.row, '描述词')">
            {{ taskDescription(scope.row) || '-' }}
          </button>
        </template>
      </el-table-column>
      <el-table-column label="总描述词" min-width="260">
        <template slot-scope="scope">
          <div class="summary-cell">
            <button type="button" class="desc-btn" @click="openDescription(scope.row, '总描述词', scope.row.domainPurposeSummary)">
              {{ scope.row.domainPurposeSummary || '-' }}
            </button>
            <el-button v-if="canOpenCommander(scope.row)" size="mini" type="text" icon="el-icon-tickets" @click.stop="openCommander(scope.row)">指挥记录</el-button>
          </div>
        </template>
      </el-table-column>
      <el-table-column label="队列信息" prop="queueInfoText" width="130" show-overflow-tooltip />
      <el-table-column label="耗时" prop="modelElapsedText" width="100" align="center" />
      <el-table-column label="创建时间" prop="createTime" width="160" align="center" />
    </el-table>

    <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    <el-dialog :title="(canReview(reviewTask) ? '人工复核' : '复核记录') + ' #' + reviewTask.id"
               :visible.sync="reviewOpen" custom-class="ai-review-dialog" width="580px" top="6vh" append-to-body
               :show-close="!reviewSaving" :close-on-click-modal="false" :close-on-press-escape="!reviewSaving">
      <div :key="reviewTask.id" class="review-body">
        <div class="review-target">
          <strong>{{ rowHost(reviewTask) || '检测任务' }}</strong>
          <span v-if="reviewTask.snapshotId">快照 #{{ reviewTask.snapshotId }}</span>
          <div class="review-url">{{ displayUrl(reviewTask) }}</div>
          <details v-if="reviewEvidence">
            <summary>查看检测依据</summary>
            <div class="review-evidence">{{ reviewEvidence }}</div>
          </details>
        </div>
        <div v-if="hasReview(reviewTask)" class="review-record">{{ reviewTask.lastMessage || '此任务已复核' }}</div>
        <template v-else-if="canReview(reviewTask)">
          <p class="review-policy">提交后不能重复复核。CDN、AI 检查和采样频率保持不变，不加入白名单。</p>
          <p v-if="isCapturePath" class="review-notice">该地址疑似快照占位符。请先核对是否为系统采集误报，真实业务页面需另行复核。</p>
          <el-radio-group v-model="reviewResult" class="review-options" :disabled="reviewSaving" aria-label="复核结论">
            <el-radio v-for="item in reviewOptions" :key="item.value" :label="item.value"
                      :disabled="item.disabled" :class="{ 'review-danger': item.value === 'CONFIRM_VIOLATION' }">
              <strong>{{ item.label }}</strong>
              <span>{{ item.description }}</span>
            </el-radio>
          </el-radio-group>
          <label for="ai-review-remark" class="review-label">
            {{ businessReview ? '已核实的业务用途' : '复核备注' }}
            <span>{{ businessReview ? '必填，至少 10 字' : '必填' }}</span>
          </label>
          <el-input id="ai-review-remark" v-model="reviewRemark" type="textarea" :rows="3" maxlength="300" show-word-limit
                    :disabled="reviewSaving" :placeholder="reviewPlaceholder" />
        </template>
      </div>
      <div slot="footer" class="dialog-footer">
        <el-button :disabled="reviewSaving" @click="reviewOpen = false">{{ canReview(reviewTask) ? '取消' : '关闭' }}</el-button>
        <el-button v-if="canReview(reviewTask)" class="ai-review-submit" :type="violationReview ? 'danger' : 'primary'"
                   :disabled="!validReview" :loading="reviewSaving" @click="submitReview">提交复核</el-button>
      </div>
    </el-dialog>

    <el-dialog :title="descTitle" :visible.sync="descOpen" width="720px" append-to-body>
      <div class="full-desc">{{ descText || '-' }}</div>
    </el-dialog>

    <el-dialog :title="commanderTitle" :visible.sync="commanderOpen" width="920px" append-to-body>
      <div v-loading="commanderLoading" class="commander-dialog">
        <div class="commander-state">
          <el-tag size="small">{{ commanderState.riskLevel || 'UNKNOWN' }}</el-tag>
          <span>分值 {{ commanderState.riskScore || 0 }}</span>
          <span>怀疑 {{ commanderState.suspicionScore || 0 }}</span>
          <span>最近决策 {{ commanderState.lastDecision || '-' }}</span>
          <span>连续不可访问 {{ commanderState.consecutiveUnavailableCount || 0 }}</span>
        </div>
        <div class="commander-summary">{{ commanderState.commanderSummary || '暂无指挥官状态' }}</div>
        <el-table :data="commanderLogs" size="small">
          <el-table-column label="时间" prop="createTime" width="160" />
          <el-table-column label="阶段" prop="phase" width="120" />
          <el-table-column label="决策" prop="decision" width="110" />
          <el-table-column label="动作" prop="finalAction" width="150" show-overflow-tooltip />
          <el-table-column label="风险" prop="riskLevel" width="90" />
          <el-table-column label="怀疑" prop="suspicionScore" width="80" />
          <el-table-column label="理由" prop="reason" min-width="280" show-overflow-tooltip />
        </el-table>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { listAiTask, listAiTaskDomain, reviewAiTask, listAiCommanderLogs } from '@/api/dnsr1/ai'
import { optionType, aiRiskLabelOptions } from '../components/options'
import { parseTime } from '@/utils/ruoyi'
import { exportRowsToExcel, loadPagedRows } from '@/utils/dnsr1Excel'

export default {
  name: 'Dnsr1AiTasks',
  data() {
    return {
      loading: false,
      total: 0,
      taskList: [],
      taskDomainList: [],
      viewMode: 'domain',
      aiRiskLabelOptions,
      queryParams: {
        pageNum: 1,
        pageSize: 10,
        id: undefined,
        fqdn: undefined,
        userName: undefined,
	        sourceType: undefined,
	        monitorCandidateId: undefined,
	        snapshotId: undefined,
	        modelStatus: undefined,
	        riskLabelFilter: undefined
	      },
      descOpen: false,
      descTitle: '',
      descText: '',
      reviewOpen: false,
      reviewSaving: false,
      reviewTask: {},
      reviewResult: '',
      reviewRemark: '',
      commanderOpen: false,
      commanderLoading: false,
      commanderTitle: '',
      commanderState: {},
      commanderLogs: [],
      domainTasks: {},
      expandedTaskDomains: [],
      expandedTaskRows: []
    }
  },
  computed: {
    reviewEvidence() {
      const task = this.reviewTask
      return task.modelSummary || task.modelDescription || task.snapshotAiDescription || task.snapshotDescription || task.suspicionReason
    },
    isCapturePath() {
      const path = this.pathOnly(this.reviewTask.targetUrl).split(/[?#]/)[0]
      return /\/dnsr1_[a-f0-9]{24}_\d+_(?:\/|$)/i.test(path)
    },
    businessReview() {
      return this.reviewResult === 'CONFIRM_BUSINESS'
    },
    violationReview() {
      return this.reviewResult === 'CONFIRM_VIOLATION'
    },
    reviewOptions() {
      const unavailable = this.isCapturePath ? '请核对真实业务页面' : !this.reviewTask.recordId ? '此任务未关联解析' : ''
      return [
        { value: 'THIS_TIME_SAFE', label: '本次无违规', description: '仅结束这次告警，后续照常检查。' },
        { value: 'CONFIRM_BUSINESS', label: '确认正常业务', disabled: !!unavailable,
          description: unavailable || '仅供 AI 在同一解析、同一配置下参考。' },
        { value: 'COLLECTOR_ERROR', label: '系统采集误报', description: '排除本次采集错误，不影响真实页面。' },
        { value: 'NEED_OBSERVE', label: '继续观察', description: '保留风险标记，继续跟踪。' },
        { value: 'CONFIRM_VIOLATION', label: '确认违规', description: '记录本次违规并保留证据，不自动暂停。' }
      ]
    },
    validReview() {
      const length = this.reviewRemark.trim().length
      return this.canReview(this.reviewTask) && length >= (this.businessReview ? 10 : 1) && length <= 300 &&
        this.reviewOptions.some(item => item.value === this.reviewResult && !item.disabled)
    },
    reviewPlaceholder() {
      if (this.businessReview) return '说明已核实的场景和用途，请勿填写个人信息'
      if (this.violationReview) return '说明命中的规则及核实到的违规证据'
      if (this.reviewResult === 'COLLECTOR_ERROR') return '说明采集异常及核实依据'
      return '请说明复核依据或仍需观察的问题'
    },
    groupedTaskList() {
      return this.taskDomainList || []
    }
  },
	  created() {
	    this.applyRouteQuery(this.$route.query || {})
	    this.getList()
	  },
	  watch: {
	    '$route.query'(query) {
	      this.applyRouteQuery(query || {})
	      this.handleQuery()
	    }
	  },
	  methods: {
    parseTime,
    getList(afterReview = false) {
      this.loading = true
      const request = this.viewMode === 'domain' ? listAiTaskDomain : listAiTask
      request(this.queryParams).then(response => {
        if (this.viewMode === 'domain') {
          this.taskDomainList = response.rows || []
          this.taskList = []
        } else {
          this.taskList = response.rows || []
          this.taskDomainList = []
        }
        this.total = response.total || 0
        if (afterReview === true && this.viewMode === 'domain') {
          this.expandedTaskDomains = this.expandedTaskDomains.filter(host => this.taskDomainList.some(row => row.host === host))
          this.expandedTaskDomains.forEach(host => this.loadDomainTasks(host))
        } else {
          this.domainTasks = {}
          this.expandedTaskDomains = []
          this.expandedTaskRows = []
        }
      }).finally(() => {
        this.loading = false
      })
    },
    handleViewModeChange() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    async handleExport() {
      const rows = await loadPagedRows(listAiTask, this.queryParams)
      exportRowsToExcel({
        fileName: `AI检测任务_${this.parseTime(new Date(), '{y}{m}{d}{h}{i}{s}')}.xlsx`,
        sheetName: 'AI检测任务',
        columns: [
          { label: '检测ID', value: row => row.id || '' },
          { label: '解析域名', value: row => this.rowHost(row) || '' },
          { label: '对应用户', value: row => row.userName || '' },
          { label: '域名URL', value: row => this.displayUrl(row) || '' },
          { label: '来源', value: row => row.sourceType || '' },
          { label: '检测状态', value: row => this.detectionStatusText(row) },
          { label: '候选ID', value: row => row.monitorCandidateId || '' },
          { label: '快照ID', value: row => row.snapshotId || '' },
          { label: '风控标签', value: row => this.taskRiskLabel(row) || '' },
          { label: '分值', value: row => row.riskScore || 0 },
          { label: '怀疑分', value: row => row.suspicionScore || 0 },
          { label: '怀疑原因', value: row => row.suspicionReason || '' },
          { label: '环境状态', value: row => this.environmentText(row) },
          { label: '置信度', value: row => row.confidenceScore || '' },
          { label: 'SPA隐藏路由', value: row => this.shortJoin(this.spaEvidenceRoutes(row), 8) },
          { label: 'SPA高危chunk', value: row => this.shortJoin(this.spaEvidenceChunks(row), 8) },
          { label: 'SPA业务词', value: row => this.shortJoin(this.spaEvidenceTerms(row), 10) },
          { label: '解码URL', value: row => this.shortJoin(this.spaEvidenceDecodedUrls(row), 8) },
          { label: '描述词', value: row => this.taskDescription(row) || '' },
          { label: '总描述词', value: row => row.domainPurposeSummary || '' },
          { label: '队列信息', value: row => row.queueInfoText || '' },
          { label: '耗时', value: row => row.modelElapsedText || '' },
          { label: '创建时间', value: row => row.createTime || '' }
        ],
        rows
      })
      this.$modal.msgSuccess('AI检测任务已导出')
    },
    domainTaskState(host) {
      const key = host || '未识别域名'
      if (!this.domainTasks[key]) {
        this.$set(this.domainTasks, key, {
          loading: false,
          loaded: false,
          rows: [],
          total: 0,
          pageNum: 1,
          pageSize: 10
        })
      }
      return this.domainTasks[key]
    },
    handleTaskDomainExpand(row, expandedRows) {
      const expanded = (expandedRows || []).some(item => item.host === row.host)
      this.expandedTaskDomains = expanded && row.host ? [row.host] : []
      if (expanded) {
        const state = this.domainTaskState(row.host)
        if (!state.loaded) this.loadDomainTasks(row.host)
      }
    },
    handleTaskRowExpand(row, expandedRows) {
      const expanded = (expandedRows || []).some(item => item.id === row.id)
      this.expandedTaskRows = expanded && row.id ? [row.id] : []
    },
    loadDomainTasks(host) {
      const state = this.domainTaskState(host)
      state.loading = true
      const params = Object.assign({}, this.queryParams, {
        pageNum: state.pageNum,
        pageSize: state.pageSize,
        fqdn: host
      })
      listAiTask(params).then(response => {
        state.rows = response.rows || []
        state.total = response.total || 0
        state.loaded = true
      }).finally(() => {
        state.loading = false
      })
    },
    handleDomainTaskSizeChange(host, size) {
      const state = this.domainTaskState(host)
      state.pageSize = size
      state.pageNum = 1
      this.loadDomainTasks(host)
    },
    handleDomainTaskPageChange(host, page) {
      const state = this.domainTaskState(host)
      state.pageNum = page
      this.loadDomainTasks(host)
    },
    openDomainDetail(group) {
      if (!group || !group.host) return
      this.queryParams.fqdn = group.host
      this.queryParams.pageNum = 1
      this.viewMode = 'table'
      this.getList()
    },
    domainLatest(group) {
      if (group && group.latest) return group.latest
      const host = group && group.host ? group.host : ''
      return { fqdn: host, domainName: host, createTime: group && group.latestTime }
    },
    resetQuery() {
      this.queryParams = {
        pageNum: 1,
        pageSize: 10,
        id: undefined,
        fqdn: undefined,
        userName: undefined,
	        sourceType: undefined,
	        monitorCandidateId: undefined,
	        snapshotId: undefined,
	        modelStatus: undefined,
	        riskLabelFilter: undefined
	      }
	      this.getList()
	    },
	    applyRouteQuery(query) {
	      if (query.fqdn) this.queryParams.fqdn = query.fqdn
	      if (query.host) this.queryParams.fqdn = query.host
	      if (query.url) this.queryParams.targetUrl = query.url
	      if (query.riskLabel) this.queryParams.riskLabelFilter = query.riskLabel
	    },
    taskRiskLabel(row) {
      if (row.reviewStatus === 'REVIEWED') {
        if (row.status === 'SAFE') return '正常'
        if ((row.lastMessage || '').startsWith('人工复核：确认违规')) return '违规'
      }
      return row.riskLabel
    },
    riskLabelType(value) {
      return optionType(aiRiskLabelOptions, value)
    },
    canOpenMonitor(row) {
      return !!(row && (row.recordId || row.commanderAvailable === 1))
    },
    canOpenCommander(row) {
      return !!(row && row.commanderAvailable === 1)
    },
    rowHost(row) {
      return this.primaryHost(row.domainName || row.fqdn || '')
    },
    primaryHost(value) {
      const text = String(value || '').trim()
      if (!text) return ''
      return text.split(/[,，\s]+/).filter(Boolean)[0] || text
    },
    displayUrl(row) {
      const target = String(row.targetUrl || '').trim()
      const host = this.rowHost(row)
      if (/^https?:\/\//i.test(target)) return target
      if (/^\/\//.test(target)) return window.location.protocol + target
      if (target && target.charAt(0) === '/' && host) return this.urlFromHost(host) + target
      return target || this.urlFromHost(host)
    },
	    handleDomainCommand(command, row) {
	      const host = this.rowHost(row)
	      if (!host) return
	      if (!this.canOpenMonitor(row) && ['monitorPreview', 'monitorDomains', 'monitorLogs'].includes(command)) {
	        this.$modal.msgWarning('该域名属于用户在线自查，不在本站解析域名列表中')
	        return
	      }
	      const map = {
	        monitorPreview: { path: '/resolve-monitor-report/preview', query: { view: 'preview', host } },
	        monitorDomains: { path: '/resolve-monitor-report/domains', query: { view: 'domains', keyword: host } },
	        monitorLogs: { path: '/resolve-monitor-report/access-logs', query: { view: 'accessLogs', host } },
	        aiDomains: { path: '/ai-detection/domains', query: { host } },
	        snapshots: { path: '/ai-detection/snapshots', query: { host } }
	      }
	      if (map[command]) this.$router.push(map[command])
	    },
    openUrl(url) {
      if (!url) return
      window.open(url, '_blank', 'noopener,noreferrer')
    },
    detectionStatusText(row) {
      return this.isQueuedDetection(row) ? '排队中' : '已检测'
    },
    detectionStatusType(row) {
      return this.isQueuedDetection(row) ? 'warning' : 'success'
    },
    isQueuedDetection(row) {
      const modelStatus = String(row && row.modelStatus || '').toUpperCase()
      const taskStatus = String(row && row.status || '').toUpperCase()
      return ['PENDING', 'SUBMITTED'].includes(modelStatus) || ['PENDING', 'SUBMITTED'].includes(taskStatus)
    },
    taskDescription(row) {
      if (!row) return ''
      return row.modelDescription ||
        row.modelSummary ||
        row.snapshotAiDescription ||
        row.snapshotDescription ||
        row.domainPurposeSummary ||
        row.lastMessage ||
        ''
    },
    urlFromHost(host) {
      return host ? 'http://' + host : ''
    },
    openDescription(row, title, customText) {
      this.descTitle = title + ' #' + row.id
      this.descText = customText || this.taskDescription(row) || ''
      this.descOpen = true
    },
    openCommander(row) {
      if (!this.canOpenCommander(row)) {
        this.$modal.msgWarning('用户在线自查任务没有 AI 指挥官记录')
        return
      }
      const host = row.domainName || row.fqdn || ''
      this.commanderTitle = 'AI指挥记录 ' + host
      this.commanderOpen = true
      this.commanderLoading = true
      this.commanderState = {}
      this.commanderLogs = []
      listAiCommanderLogs({ host, recordId: row.recordId, limit: 80 }).then(response => {
        const data = response.data || {}
        this.commanderState = data.state || {}
        this.commanderLogs = data.logs || []
      }).finally(() => {
        this.commanderLoading = false
      })
    },
    canReview(row) {
      return row.status === 'REVIEW' && row.reviewStatus === 'PENDING' && row.dispositionStatus !== 'AUTO_BLOCKED'
    },
    hasReview(row) {
      return row.reviewStatus === 'REVIEWED' || (row.reviewStatus !== 'PENDING' && /^人工复核[：:]/.test(row.lastMessage || ''))
    },
    openReview(row) {
      if (this.reviewSaving || (!this.canReview(row) && !this.hasReview(row))) return
      this.reviewTask = row
      this.reviewResult = ''
      this.reviewRemark = ''
      this.reviewOpen = true
    },
    async submitReview() {
      if (this.reviewSaving || !this.validReview) return
      this.reviewSaving = true
      try {
        const row = this.reviewTask
        if (this.violationReview) {
          const confirmed = await this.$confirm(
            '确认将 ' + this.rowHost(row) + ' 的检测任务 #' + row.id + ' 记为违规并保留证据？此操作不会自动暂停解析，提交后不能重复复核。',
            '确认违规', {
              type: 'warning', customClass: 'ai-review-confirm', closeOnClickModal: false,
              confirmButtonText: '确认违规', confirmButtonClass: 'el-button--danger', cancelButtonText: '返回核对'
            }
          ).then(() => true, () => false)
          if (!confirmed) return
        }
        const response = await reviewAiTask(row.id, {
          reviewResult: this.reviewResult,
          reviewRemark: this.reviewRemark.trim(),
          resumeRecord: 0,
          resumeProxySite: 0
        }).catch(() => null)
        // The API interceptor displays errors. Keep the form and its note open on failure.
        if (!response) return
        if (response.data && response.data.reviewStatus === 'REVIEWED') Object.assign(row, response.data)
        this.reviewOpen = false
        this.$modal.msgSuccess(this.violationReview ? '已记录本次违规，未自动暂停解析' : '已提交复核，后续照常检查')
        this.getList(true)
      } finally {
        this.reviewSaving = false
      }
    },
    assetSummary(row) {
      if (!row || !row.snapshotAssetSummary) return null
      try {
        return JSON.parse(row.snapshotAssetSummary)
      } catch (e) {
        return null
      }
    },
    evidenceTrace(row) {
      return this.parseJson(row && row.evidenceTraceJson)
    },
    environmentEvidence(row) {
      const fromTask = this.evidenceTrace(row)
      if (fromTask && fromTask.environment) return fromTask.environment
      return this.parseJson(row && row.snapshotEnvironmentJson) || (this.assetSummary(row) && this.assetSummary(row).environmentProbe) || null
    },
    environmentProfiles(row) {
      const env = this.environmentEvidence(row)
      return env && Array.isArray(env.profiles) ? env.profiles : []
    },
    environmentText(row) {
      const status = String((row && row.environmentStatus) || (this.environmentEvidence(row) && this.environmentEvidence(row).status) || '').toUpperCase()
      const map = { NORMAL: '正常', SUSPECT: '存疑', CHALLENGE: '验证/阻断', BLOCKED: '阻断' }
      return map[status] || '未记录'
    },
    environmentType(row) {
      const status = String((row && row.environmentStatus) || (this.environmentEvidence(row) && this.environmentEvidence(row).status) || '').toUpperCase()
      if (status === 'NORMAL') return 'success'
      if (status === 'CHALLENGE' || status === 'BLOCKED') return 'danger'
      if (status === 'SUSPECT') return 'warning'
      return 'info'
    },
    topAssets(row) {
      const summary = this.assetSummary(row)
      const assets = summary && Array.isArray(summary.assets) ? summary.assets : []
      return assets.slice(0, 8)
    },
    sourceSummary(row) {
      if (!row || !row.sourceSummary) return null
      return this.parseJson(row.sourceSummary)
    },
    parseJson(value) {
      if (!value) return null
      if (typeof value === 'object') return value
      try {
        return JSON.parse(value)
      } catch (e) {
        return null
      }
    },
    spaEvidence(row) {
      const evidence = {
        routePaths: [],
        suspiciousRoutePaths: [],
        chunkSignals: [],
        businessTerms: [],
        decodedUrls: [],
        spaSignals: [],
        riskSignals: [],
        sourceAssets: []
      }
      if (!row) return this.finalizeSpaEvidence(evidence)
      const source = this.sourceSummary(row)
      this.collectSpaEvidence(source, evidence)
      if (source && source.spaRouteEvidence) this.collectSpaEvidence(source.spaRouteEvidence, evidence)
      const assetSummary = this.assetSummary(row)
      this.collectSpaEvidence(assetSummary, evidence)
      const assets = assetSummary && Array.isArray(assetSummary.assets) ? assetSummary.assets : []
      assets.forEach(asset => {
        this.addValue(evidence.sourceAssets, asset.resolvedUrl || asset.url || asset.cachePath)
        this.collectSpaEvidence(asset, evidence)
      })
      if (String(row.sourceType || '').toUpperCase() === 'SPA_ROUTE') {
        const path = this.pathOnly(row.targetUrl || row.canonicalUrl || row.snapshotFinalUrl || '')
        this.addValue(evidence.routePaths, path)
        this.addValue(evidence.suspiciousRoutePaths, path)
      }
      return this.finalizeSpaEvidence(evidence)
    },
    collectSpaEvidence(source, evidence) {
      if (!source || typeof source !== 'object') return
      this.addValue(evidence.routePaths, source.routePath)
      if (source.suspiciousRoute) this.addValue(evidence.suspiciousRoutePaths, source.routePath)
      this.addValue(evidence.sourceAssets, source.sourceAssetUrl)
      this.addArray(evidence.spaSignals, source.spaSignals)
      this.addArray(evidence.routePaths, source.routePaths)
      this.addArray(evidence.suspiciousRoutePaths, source.suspiciousRoutePaths)
      this.addArray(evidence.chunkSignals, source.chunkSignals)
      this.addArray(evidence.businessTerms, source.businessTerms)
      this.addArray(evidence.riskSignals, source.riskSignals)
      this.addDecodedUrls(evidence.decodedUrls, source.decodedUrls)
      if (source.rawSample) this.collectSpaEvidence(source.rawSample, evidence)
      if (source.staticAnalysis) this.collectSpaEvidence(source.staticAnalysis, evidence)
      if (source.spaRouteEvidence) this.collectSpaEvidence(source.spaRouteEvidence, evidence)
    },
    finalizeSpaEvidence(evidence) {
      Object.keys(evidence).forEach(key => {
        evidence[key] = Array.from(new Set((evidence[key] || []).filter(item => item !== undefined && item !== null && String(item).trim()).map(item => String(item).trim())))
      })
      evidence.hasEvidence = evidence.routePaths.length || evidence.chunkSignals.length || evidence.businessTerms.length || evidence.decodedUrls.length || evidence.spaSignals.length || evidence.riskSignals.length ? 1 : 0
      evidence.routePathCount = evidence.routePaths.length
      evidence.suspiciousRoutePathCount = evidence.suspiciousRoutePaths.length
      evidence.chunkSignalCount = evidence.chunkSignals.length
      evidence.businessTermCount = evidence.businessTerms.length
      evidence.decodedUrlCount = evidence.decodedUrls.length
      evidence.spaSignalCount = evidence.spaSignals.length
      return evidence
    },
    hasSpaEvidence(row) {
      return Number(this.spaEvidence(row).hasEvidence || 0) > 0
    },
    spaEvidenceTags(row) {
      const evidence = this.spaEvidence(row)
      const tags = []
      if (evidence.routePathCount) tags.push({ label: `路由 ${evidence.routePathCount}`, type: 'danger' })
      if (evidence.chunkSignalCount) tags.push({ label: `chunk ${evidence.chunkSignalCount}`, type: 'warning' })
      if (evidence.businessTermCount) tags.push({ label: `业务词 ${evidence.businessTermCount}`, type: 'warning' })
      if (evidence.decodedUrlCount) tags.push({ label: `解码URL ${evidence.decodedUrlCount}`, type: 'danger' })
      if (evidence.spaSignalCount) tags.push({ label: `SPA ${evidence.spaSignalCount}`, type: 'info' })
      return tags.length ? tags : [{ label: '静态证据', type: 'info' }]
    },
    spaEvidenceRoutes(row) {
      const evidence = this.spaEvidence(row)
      return evidence.suspiciousRoutePaths.length ? evidence.suspiciousRoutePaths : evidence.routePaths
    },
    spaEvidenceChunks(row) {
      return this.spaEvidence(row).chunkSignals
    },
    spaEvidenceTerms(row) {
      return this.spaEvidence(row).businessTerms
    },
    spaEvidenceDecodedUrls(row) {
      return this.spaEvidence(row).decodedUrls
    },
    spaEvidenceSourceAssets(row) {
      return this.spaEvidence(row).sourceAssets
    },
    addArray(target, values) {
      if (!Array.isArray(values)) return
      values.forEach(item => {
        if (item && typeof item === 'object') this.addValue(target, item.path || item.route || item.url || item.name || item.value || item.text)
        else this.addValue(target, item)
      })
    },
    addDecodedUrls(target, values) {
      if (!Array.isArray(values)) return
      values.forEach(item => {
        if (item && typeof item === 'object') this.addValue(target, item.url || item.decodedUrl || item.targetUrl || item.value)
        else this.addValue(target, item)
      })
    },
    addValue(target, value) {
      const text = value === undefined || value === null ? '' : String(value).replace(/\s+/g, ' ').trim()
      if (text && text.toLowerCase() !== 'null') target.push(text.length > 260 ? text.slice(0, 260) : text)
    },
    pathOnly(value) {
      const text = String(value || '').trim()
      if (!text) return ''
      if (/^https?:\/\//i.test(text)) {
        try {
          const url = new URL(text)
          return url.pathname + (url.search || '')
        } catch (e) {
          return text
        }
      }
      return text.charAt(0) === '/' ? text : ''
    },
    shortJoin(list, limit) {
      return Array.isArray(list) ? list.slice(0, limit || 3).join('、') : ''
    },
    fileUrl(url) {
      if (!url) return ''
      if (/^https?:\/\//i.test(url)) return url
      return process.env.VUE_APP_BASE_API + url
    },
    formatBytes(value) {
      const size = Number(value || 0)
      if (size >= 1024 * 1024 * 1024) return (size / 1024 / 1024 / 1024).toFixed(2) + ' GB'
      if (size >= 1024 * 1024) return (size / 1024 / 1024).toFixed(2) + ' MB'
      if (size >= 1024) return (size / 1024).toFixed(2) + ' KB'
      return size + ' B'
    }
  }
}
</script>

<style scoped>
.task-review-line {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 4px;
  font-size: 12px;
  color: #667085;
}
.review-body {
  color: #344054;
  line-height: 1.5;
  overflow-wrap: anywhere;
}
.review-target {
  padding: 10px 12px;
  border-radius: var(--r-md);
  background: #f6f7f8;
}
.review-target > span,
.review-label span {
  margin-left: 8px;
  color: #667085;
  font-size: 12px;
  font-weight: normal;
}
.review-url,
.review-evidence {
  margin-top: 4px;
  max-height: 110px;
  overflow-y: auto;
  color: #475467;
  font-size: 13px;
}
.review-target summary {
  margin-top: 5px;
  color: #45494f;
  cursor: pointer;
}
.review-record,
.review-label {
  display: block;
  margin: 14px 0 6px;
  font-weight: 600;
  white-space: pre-wrap;
}
.review-policy,
.review-notice {
  margin: 10px 0;
  color: #475467;
  font-size: 13px;
}
.review-notice {
  color: #995000;
}
.review-options {
  display: block;
}
.review-options .el-radio {
  display: flex;
  align-items: center;
  margin: 0;
  min-height: 43px;
  padding: 8px 4px;
  border-bottom: 1px solid #eef2f7;
  white-space: normal;
}
.review-options /deep/ .el-radio__label {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  line-height: 1.55;
  gap: 0 8px;
}
.review-options strong {
  min-width: 100px;
}
.review-options .review-danger strong {
  color: #b42318;
}
.review-options /deep/ .el-radio__label > span {
  color: #667085;
  font-size: 13px;
}
.review-body /deep/ .el-textarea__inner {
  padding-bottom: 22px;
}
.task-view-mode {
  margin-left: 8px;
}
.task-domain-list {
  display: grid;
  gap: 12px;
}
.domain-inner-panel {
  padding: 12px 18px;
  background: #f6f7f8;
}
.inner-table {
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
}
.inner-pagination {
  margin-top: 10px;
  text-align: right;
}
.task-domain-group {
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.task-domain-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 14px;
  border-bottom: 1px solid #eef2f7;
}
.task-domain-title {
  min-width: 0;
}
.task-domain-title .domain-link {
  display: block;
  max-width: 560px;
  font-weight: 700;
}
.task-domain-stats,
.task-url-main,
.task-url-meta,
.task-url-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.task-domain-stats {
  justify-content: flex-end;
}
.task-domain-desc {
  padding: 10px 14px;
  border-bottom: 1px solid #f0f3f8;
  background: #f6f7f8;
}
.task-url-list {
  display: grid;
  gap: 10px;
  padding: 12px;
}
.task-url-item {
  min-width: 0;
  padding: 10px;
  border: 1px solid #edf1f7;
  border-radius: var(--r-md);
  background: #fff;
}
.task-url-main .url-link {
  flex: 1 1 240px;
}
.task-url-meta {
  margin-top: 6px;
  color: #667085;
  font-size: 12px;
}
.task-url-desc {
  display: -webkit-box;
  margin-top: 6px;
  overflow: hidden;
  color: #344054;
  line-height: 1.55;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}
.task-url-actions {
  margin-top: 6px;
}
.desc-btn {
  display: -webkit-box;
  width: 100%;
  max-height: 58px;
  overflow: hidden;
  padding: 0;
  border: 0;
  background: transparent;
  color: #344054;
  text-align: left;
  line-height: 1.45;
  cursor: pointer;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
}
.desc-btn:hover {
  color: #45494f;
}
.url-desc-line {
  display: -webkit-box;
  margin-top: 5px;
  overflow: hidden;
  color: #667085;
  font-size: 12px;
  line-height: 1.45;
  white-space: normal;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}
.domain-link,
.url-link {
  max-width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: #45494f;
  cursor: pointer;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  vertical-align: middle;
}
.domain-link:hover,
.url-link:hover {
  color: #45494f;
}
.summary-cell {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}
.summary-cell .desc-btn {
  flex: 1;
}
.full-desc {
  max-height: 60vh;
  overflow: auto;
  white-space: pre-wrap;
  line-height: 1.7;
  color: #344054;
}
.muted-line {
  color: #909399;
  font-size: 12px;
}
.task-expand {
  padding: 12px 18px;
  background: #f6f7f8;
}
.expand-block {
  margin-top: 12px;
}
.expand-title {
  margin-bottom: 6px;
  font-weight: 700;
  color: #1f2937;
}
.expand-text,
.expand-risk {
  white-space: pre-wrap;
  line-height: 1.7;
  color: #344054;
}
.expand-risk {
  margin-top: 6px;
  color: #667085;
}
.snapshot-links {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-bottom: 8px;
}
.snapshot-links a {
  color: #45494f;
}
.snapshot-image {
  display: block;
  max-width: 360px;
  max-height: 220px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  object-fit: contain;
}
.component-stats {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 8px;
}
.component-list {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
  gap: 6px 12px;
}
.component-item {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  min-width: 0;
  gap: 8px;
  color: #475467;
}
.component-kind {
  flex: 0 0 auto;
  font-size: 12px;
  color: #667085;
}
.component-url {
  flex: 1 1 120px;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.component-risk {
  color: #b42318;
  font-size: 12px;
}
.environment-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 8px;
  margin-top: 8px;
}
.environment-item {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  min-width: 0;
  padding: 8px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
  color: #475467;
}
.source-link {
  color: #7a869a;
}
.spa-evidence-cell {
  min-width: 0;
  color: #344054;
  line-height: 1.5;
}
.spa-tag-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 4px;
}
.spa-evidence-line {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.spa-evidence-detail {
  color: #344054;
  line-height: 1.7;
  word-break: break-all;
}
.spa-hint {
  margin-top: 6px;
  color: #b42318;
  font-size: 12px;
}
.commander-dialog {
  min-height: 180px;
}
.commander-state {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin-bottom: 10px;
  color: #475467;
}
.commander-summary {
  margin-bottom: 12px;
  padding: 10px 12px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #344054;
  line-height: 1.6;
  white-space: pre-wrap;
}
@media (max-width: 768px) {
  .ai-review-open,
  .ai-review-history {
    min-height: 34px;
  }
  .review-options /deep/ .el-radio__label {
    display: grid;
  }
  .review-body /deep/ .el-textarea__inner {
    font-size: 16px;
  }
  .ai-task-page {
    padding: 10px;
    overflow-x: hidden;
  }
  .ai-task-page /deep/ .el-form-item {
    display: block;
    margin-right: 0;
  }
  .ai-task-page /deep/ .el-form-item__content,
  .ai-task-page /deep/ .el-input,
  .ai-task-page /deep/ .el-select {
    width: 100% !important;
  }
  .task-view-mode {
    display: block;
    margin: 8px 0 0;
  }
  .task-view-mode /deep/ .el-radio-button__inner {
    min-width: 118px;
  }
  .task-domain-table /deep/ .el-table__body-wrapper,
  .task-domain-table /deep/ .el-table__header-wrapper {
    overflow-x: auto;
  }
  .task-domain-table /deep/ .el-table__header,
  .task-domain-table /deep/ .el-table__body {
    min-width: 900px;
  }
  .domain-inner-panel {
    padding: 8px;
    overflow-x: auto;
  }
  .inner-table {
    min-width: 860px;
  }
  .inner-pagination {
    min-width: 860px;
    text-align: left;
  }
  .task-domain-head {
    display: block;
  }
  .task-domain-stats {
    justify-content: flex-start;
    margin-top: 8px;
  }
}
</style>

<style>
body:has(.el-dialog__wrapper:not([style*="display: none"]) > .ai-review-dialog) .table-view-switch.is-floating {
  visibility: hidden;
}
@media (max-width: 768px) {
  .ai-review-dialog .review-options .el-radio {
    padding-block: 4px;
  }
}
.ai-review-dialog.el-dialog {
  display: flex;
  flex-direction: column;
  max-height: 88vh;
  max-height: 88dvh;
  margin-bottom: 0;
}
.ai-review-dialog .el-dialog__body {
  min-height: 0;
  padding-block: 12px;
  overflow-y: auto;
  overscroll-behavior: contain;
}
.ai-review-confirm.el-message-box {
  max-width: calc(100vw - 24px);
  overflow-wrap: anywhere;
}
</style>
