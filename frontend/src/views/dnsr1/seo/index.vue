<template>
  <div class="app-container seo-cluster-page">
    <div class="page-hero">
      <div>
        <span class="eyebrow">STATIC SEO SITES</span>
        <h2>SEO 站群</h2>
        <p>同一套 SaaS 管理多个独立域名，每个站点拥有自己的品牌、模板、文章、URL、sitemap 和 robots。</p>
      </div>
      <div class="hero-actions">
        <el-button icon="el-icon-folder-opened" @click="showStorage">静态目录</el-button>
        <el-button v-hasPermi="['dnsr1:seo:site:publish']" type="success" plain icon="el-icon-upload2" :loading="publishAllLoading" @click="publishAll">全部发布</el-button>
        <el-button v-hasPermi="['dnsr1:seo:site:add']" type="primary" icon="el-icon-plus" @click="openSite()">新增站点</el-button>
      </div>
    </div>

    <el-alert
      title="发布后由 Nginx 按访问域名直接读取静态 HTML；宝塔只需把域名绑定到当前网站。搜索表现主要取决于真实、独立、有价值的内容，不建议复制或批量改写同一篇文章。"
      type="info"
      show-icon
      :closable="false"
      class="seo-alert"
    />

    <nav class="workspace-nav" aria-label="SEO 站群功能">
      <button v-for="item in workspaceModules" :key="item.key" type="button" :class="{ active: activeModule === item.key }" @click="activeModule = item.key">
        <i :class="item.icon" /><span><strong>{{ item.name }}</strong><small>{{ item.note }}</small></span>
      </button>
    </nav>

    <el-card v-if="activeModule === 'sites' || activeModule === 'articles'" shadow="never" class="list-card">
      <div v-if="activeModule === 'articles'" class="module-guide"><strong>文章管理</strong><span>文章归属于具体站点，请从站点列表点击“文章”进入。公开地址固定为 <code>站点域名/站群ID/文章ID.html</code>，例如 <code>/20/1.html</code>。</span></div>
      <el-form :model="queryParams" size="small" :inline="true" class="query-form">
        <el-form-item label="域名">
          <el-input v-model="queryParams.domain" placeholder="填写完整域名" clearable @keyup.enter.native="handleQuery" />
        </el-form-item>
        <el-form-item label="站点名称">
          <el-input v-model="queryParams.siteName" placeholder="独立品牌名称" clearable @keyup.enter.native="handleQuery" />
        </el-form-item>
        <el-form-item label="模板">
          <el-select v-model="queryParams.templateCode" clearable placeholder="全部模板">
            <el-option v-for="item in templateOptions" :key="item.value" :label="item.label" :value="item.value" />
          </el-select>
        </el-form-item>
        <el-form-item label="发布状态">
          <el-select v-model="queryParams.publishStatus" clearable placeholder="全部状态">
            <el-option label="未发布" value="UNPUBLISHED" />
            <el-option label="待更新" value="DIRTY" />
            <el-option label="已发布" value="PUBLISHED" />
            <el-option label="发布失败" value="FAILED" />
          </el-select>
        </el-form-item>
        <el-form-item>
          <el-button type="primary" icon="el-icon-search" @click="handleQuery">搜索</el-button>
          <el-button icon="el-icon-refresh" @click="resetQuery">重置</el-button>
        </el-form-item>
      </el-form>

      <el-table
        ref="siteTable"
        v-loading="loading"
        :data="siteList"
        class="site-table"
        :class="{ 'is-mobile-list': isCompactSiteList }"
      >
        <el-table-column v-if="!isCompactSiteList" label="ID" prop="id" width="76" align="center" />
        <el-table-column label="独立站点" :min-width="isCompactSiteList ? 150 : 240">
          <template slot-scope="scope">
            <button type="button" class="domain-link" @click="openPublicSite(scope.row)">{{ scope.row.domain }}</button>
            <div class="site-name">{{ scope.row.siteName }}</div>
            <div class="site-subtitle">{{ scope.row.siteTitle || '未设置副标题' }}</div>
            <div v-if="isCompactSiteList" class="compact-site-meta">
              <span>#{{ scope.row.id }}</span>
              <el-tag size="mini" :type="scope.row.status === '0' ? 'success' : 'info'">{{ scope.row.status === '0' ? '启用' : '停用' }}</el-tag>
            </div>
          </template>
        </el-table-column>
        <el-table-column v-if="!isCompactSiteList" label="模板 / URL" min-width="170">
          <template slot-scope="scope">
            <el-tag size="mini" effect="plain">{{ templateLabel(scope.row.templateCode) }}</el-tag>
            <div class="site-subtitle">/{{ scope.row.id || '站群ID' }}/文章ID.html · CDN 友好</div>
          </template>
        </el-table-column>
        <el-table-column v-if="!isCompactSiteList" label="行业定位" min-width="180">
          <template slot-scope="scope">
            <el-tag size="mini" type="warning" effect="plain">{{ marketPositionLabel(scope.row.marketPosition) }}</el-tag>
            <el-tag size="mini" effect="plain" class="position-tag">{{ serviceLevelLabel(scope.row.serviceLevel) }}</el-tag>
            <div class="site-subtitle">{{ scope.row.focusTopic || '二级域名接入' }}</div>
          </template>
        </el-table-column>
        <el-table-column v-if="!isCompactSiteList" label="文章" prop="articleCount" width="86" align="center">
          <template slot-scope="scope">
            <el-button type="text" @click="openArticles(scope.row)">{{ scope.row.articleCount || 0 }} 篇</el-button>
          </template>
        </el-table-column>
        <el-table-column label="展示域名" :width="isCompactSiteList ? 72 : 96" align="center">
          <template slot-scope="scope">
            <el-button type="text" @click="openSiteDomains(scope.row)">{{ scope.row.domainCount || 0 }} 条</el-button>
          </template>
        </el-table-column>
        <el-table-column v-if="!isCompactSiteList" label="站点状态" width="96" align="center">
          <template slot-scope="scope">
            <el-tag size="mini" :type="scope.row.status === '0' ? 'success' : 'info'">{{ scope.row.status === '0' ? '启用' : '停用' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column v-if="!isCompactSiteList" label="静态发布" min-width="190">
          <template slot-scope="scope">
            <el-tag size="mini" :type="publishTagType(scope.row.publishStatus)">{{ publishStatusText(scope.row.publishStatus) }}</el-tag>
            <div class="site-subtitle" :title="scope.row.publishMessage">{{ scope.row.publishMessage || '尚未发布' }}</div>
            <div v-if="scope.row.lastPublishTime" class="site-subtitle">{{ scope.row.lastPublishTime }}</div>
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          :width="isCompactSiteList ? 82 : 350"
          align="center"
          :fixed="isMobileTable ? false : 'right'"
          class-name="mobile-action-column"
        >
          <template slot-scope="scope">
            <el-dropdown v-if="isCompactSiteList" trigger="click" @command="handleSiteMobileCommand($event, scope.row)">
              <el-button type="primary" plain size="mini">操作<i class="el-icon-arrow-down el-icon--right" /></el-button>
              <el-dropdown-menu slot="dropdown">
                <el-dropdown-item v-hasPermi="['dnsr1:seo:article:list']" command="articles" icon="el-icon-document">文章</el-dropdown-item>
                <el-dropdown-item v-hasPermi="['dnsr1:seo:site:edit']" command="domains" icon="el-icon-collection-tag">域名</el-dropdown-item>
                <el-dropdown-item v-hasPermi="['dnsr1:seo:site:edit']" command="edit" icon="el-icon-edit">编辑</el-dropdown-item>
                <el-dropdown-item v-hasPermi="['dnsr1:seo:site:publish']" command="publish" icon="el-icon-upload2">发布</el-dropdown-item>
                <el-dropdown-item v-hasPermi="['dnsr1:seo:site:remove']" command="remove" icon="el-icon-delete" divided>删除</el-dropdown-item>
              </el-dropdown-menu>
            </el-dropdown>
            <template v-else>
              <el-button v-hasPermi="['dnsr1:seo:article:list']" type="text" size="mini" icon="el-icon-document" @click="openArticles(scope.row)">文章</el-button>
              <el-button v-hasPermi="['dnsr1:seo:site:edit']" type="text" size="mini" icon="el-icon-collection-tag" @click="openSiteDomains(scope.row)">域名</el-button>
              <el-button v-hasPermi="['dnsr1:seo:site:edit']" type="text" size="mini" icon="el-icon-edit" @click="openSite(scope.row)">编辑</el-button>
              <el-button v-hasPermi="['dnsr1:seo:site:publish']" type="text" size="mini" icon="el-icon-upload2" :loading="publishingId === scope.row.id" @click="publishSite(scope.row)">发布</el-button>
              <el-button v-hasPermi="['dnsr1:seo:site:remove']" type="text" size="mini" icon="el-icon-delete" class="danger-btn" @click="removeSite(scope.row)">删除</el-button>
            </template>
          </template>
        </el-table-column>
      </el-table>
      <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />
    </el-card>

    <el-card v-if="activeModule === 'templates'" shadow="never" class="list-card module-panel">
      <div class="panel-heading"><div><span class="eyebrow">TEMPLATE CENTER</span><h3>模板中心</h3><p>所有模板共用稳定的 SEO 数据、文章发布和 URL 规则；模板只负责视觉与页面结构。</p></div><el-tag type="success">默认框架已启用</el-tag></div>
      <div class="template-grid">
        <article v-for="item in templateOptions" :key="item.value" class="template-card" :class="{ primary: item.value === 'DEFAULT_NATIVE' }">
          <div class="template-preview" :class="'preview-' + item.value.toLowerCase()"><span /><span /><span /></div>
          <div><h4>{{ item.label }}</h4><p>{{ item.description }}</p><el-tag v-if="item.value === 'DEFAULT_NATIVE'" size="mini" type="success">系统默认</el-tag><el-tag v-else size="mini" effect="plain">可复用</el-tag></div>
        </article>
      </div>
    </el-card>

    <el-dialog :title="siteForm.id ? '编辑 SEO 站点' : '新增 SEO 站点'" :visible.sync="siteOpen" width="1120px" append-to-body class="seo-dialog">
      <el-form ref="siteForm" :model="siteForm" :rules="siteRules" label-width="112px">
        <el-tabs v-model="siteTab">
          <el-tab-pane label="站点信息" name="basic">
            <el-row :gutter="18">
              <el-col :xs="24" :md="12"><el-form-item label="绑定域名" prop="domain"><el-input v-model="siteForm.domain" placeholder="只填域名，不含协议和路径" /><div class="form-tip">先在宝塔当前网站绑定这个域名；这里只填域名，不填协议和路径。</div></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="站点名称" prop="siteName"><el-input v-model="siteForm.siteName" placeholder="每个域名使用独立品牌名" /></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="站点副标题"><el-input v-model="siteForm.siteTitle" placeholder="显示在浏览器标题和首页主标题" /></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="平台地址"><el-input v-model="siteForm.platformUrl" placeholder="可选，例如 https://dns.example.com" /><div class="form-tip">首页登录/注册按钮跳转地址；留空时使用当前站点域名。</div></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="启用状态"><el-switch v-model="siteForm.status" active-value="0" inactive-value="1" active-text="启用" inactive-text="停用" /></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="备注"><el-input v-model="siteForm.remark" type="textarea" :rows="3" /></el-form-item></el-col>
            </el-row>
          </el-tab-pane>
          <el-tab-pane label="SEO 与品牌" name="seo">
            <el-row :gutter="18">
              <el-col :xs="24" :md="12"><el-form-item label="价格定位"><el-select v-model="siteForm.marketPosition" style="width:100%"><el-option v-for="item in marketPositionOptions" :key="item.value" :label="item.label" :value="item.value" /></el-select></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="服务层级"><el-select v-model="siteForm.serviceLevel" style="width:100%"><el-option v-for="item in serviceLevelOptions" :key="item.value" :label="item.label" :value="item.value" /></el-select></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="本站专长"><el-input v-model="siteForm.focusTopic" placeholder="例如：微信公众号 H5、企业 SaaS、多品牌活动站" /></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="Logo 地址"><el-input v-model="siteForm.logoUrl" placeholder="https://... 或 /prod-api/profile/..." /></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="备案号"><el-input v-model="siteForm.icp" /></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="关键词"><el-input v-model="siteForm.keywords" placeholder="用逗号分隔，保持与本站真实内容一致" /></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="站点描述"><el-input v-model="siteForm.description" type="textarea" :rows="4" placeholder="独立描述本站解决什么问题、提供什么内容" /></el-form-item></el-col>
            </el-row>
          </el-tab-pane>
          <el-tab-pane label="模板" name="template">
            <el-row :gutter="18">
              <el-col :xs="24" :md="12"><el-form-item label="模板风格"><el-select v-model="siteForm.templateCode" style="width:100%"><el-option v-for="item in templateOptions" :key="item.value" :label="item.label" :value="item.value" /></el-select></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="文章 URL"><el-input :value="'站点域名/' + (siteForm.id || '站群ID') + '/文章ID.html'" disabled /><div class="form-tip">例如第 20 个站群的第 1 篇文章为 /20/1.html，固定数字路径便于 CDN 缓存。</div></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="自定义 CSS"><el-input v-model="siteForm.customCss" type="textarea" :rows="6" placeholder="可选；覆盖当前站点的配色、字体和布局细节" /></el-form-item></el-col>
              <el-col :xs="24"><el-alert title="自定义 HTML 可使用占位符：｛｛siteName｝｝、｛｛siteTitle｝｝、｛｛description｝｝、｛｛domain｝｝、｛｛domainList｝｝、｛｛articleList｝｝、｛｛articleTitle｝｝、｛｛articleSummary｝｝、｛｛articleContent｝｝、｛｛articlePublishedAt｝｝、｛｛canonicalUrl｝｝。实际模板中请使用半角花括号。留空时使用内置模板。" type="warning" :closable="false" class="template-alert" /></el-col>
              <el-col :xs="24"><el-form-item label="首页 HTML"><el-input v-model="siteForm.homeTemplateHtml" type="textarea" :rows="9" placeholder="可选；支持完整 HTML 文档或 HTML 片段" /></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="文章 HTML"><el-input v-model="siteForm.articleTemplateHtml" type="textarea" :rows="9" placeholder="可选；正文位置使用半角花括号 articleContent 占位符" /></el-form-item></el-col>
            </el-row>
          </el-tab-pane>
          <el-tab-pane label="站点地图与扩展" name="extensions">
            <el-row :gutter="18">
              <el-col :xs="24" :md="12"><el-form-item label="Sitemap"><el-switch v-model="siteForm.sitemapEnabled" active-value="1" inactive-value="0" active-text="生成 sitemap.xml" /></el-form-item></el-col>
              <el-col :xs="24" :md="12"><el-form-item label="RSS"><el-switch v-model="siteForm.rssEnabled" active-value="1" inactive-value="0" active-text="生成 rss.xml" /></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="Head 扩展"><el-input v-model="siteForm.customHeadHtml" type="textarea" :rows="5" placeholder="验证标签、预加载资源或其他需要放在 head 内的代码" /></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="Body 扩展"><el-input v-model="siteForm.customBodyHtml" type="textarea" :rows="5" placeholder="需要放在 body 结束前的自定义 HTML/JS" /></el-form-item></el-col>
              <el-col :xs="24"><el-form-item label="统计代码"><el-input v-model="siteForm.statisticsCode" type="textarea" :rows="6" placeholder="百度统计、Google Analytics、51LA 或其他统计脚本；每个站点独立配置" /></el-form-item></el-col>
            </el-row>
          </el-tab-pane>
        </el-tabs>
      </el-form>
      <div slot="footer"><el-button type="primary" :loading="siteSaving" @click="submitSite">保存站点</el-button><el-button @click="siteOpen=false">取消</el-button></div>
    </el-dialog>

    <el-dialog :title="siteDomainSite ? siteDomainSite.siteName + ' · 展示域名' : '展示域名'" :visible.sync="siteDomainOpen" width="1180px" append-to-body class="site-domain-dialog">
      <el-alert
        :title="siteDomainMode === 'INHERIT'
          ? (siteDomainSite ? siteDomainSite.domain + ' ' : '') + '当前跟随' + (siteDomainInheritedFrom || '主站') + '，共展示 ' + siteDomainInheritedCount + ' 条域名；切换为自定义后可单独配置。'
          : (siteDomainSite ? siteDomainSite.domain + ' ' : '') + '当前独立展示 ' + selectedSiteDomainCount + ' 条域名；保存后只影响从这个域名进入的用户。'"
        type="info"
        show-icon
        :closable="false"
        class="site-domain-alert"
      />
      <div class="site-domain-mode">
        <div>
          <strong>域名展示方式</strong>
          <span>新站默认跟随主站域名目录；需要独立控制时切换为自定义。</span>
        </div>
        <el-radio-group v-model="siteDomainMode" size="small" @change="handleSiteDomainModeChange">
          <el-radio-button label="INHERIT" :disabled="siteDomainPrimary">跟随主站</el-radio-button>
          <el-radio-button label="CUSTOM">自定义域名</el-radio-button>
        </el-radio-group>
      </div>
      <div v-if="siteDomainMode === 'CUSTOM'" class="site-domain-toolbar">
        <div>
          <el-input v-model="siteDomainQuery.keyword" clearable prefix-icon="el-icon-search" placeholder="搜索域名" @input="resetSiteDomainPage" />
          <el-button type="primary" plain :disabled="siteDomainMode !== 'CUSTOM'" @click="batchSetFilteredSiteDomains(1)">选择筛选结果（{{ filteredSiteDomainRows.length }}）</el-button>
          <el-button :disabled="siteDomainMode !== 'CUSTOM'" @click="batchSetFilteredSiteDomains(0)">取消筛选结果</el-button>
          <el-button :disabled="siteDomainMode !== 'CUSTOM'" @click="batchSetCurrentSiteDomainPage(1)">选择本页</el-button>
          <el-button :disabled="siteDomainMode !== 'CUSTOM'" @click="batchSetCurrentSiteDomainPage(0)">取消本页</el-button>
        </div>
        <span>{{ siteDomainSite ? siteDomainSite.domain : '当前站点' }} 共选中 {{ selectedSiteDomainCount }} 条；翻页和搜索不会丢失选择，其他入口保持各自配置。</span>
      </div>
      <el-table
        v-if="siteDomainMode === 'CUSTOM'"
        ref="siteDomainTable"
        v-loading="siteDomainLoading"
        :data="pagedSiteDomainRows"
        height="480"
        row-key="domainId"
        @select="handleSiteDomainSelect"
        @select-all="handleSiteDomainSelectAll"
      >
        <el-table-column type="selection" width="54" align="center" :selectable="siteDomainSelectable" />
        <el-table-column label="共享域名" min-width="180">
          <template slot-scope="scope">
            <strong>{{ scope.row.domainName }}</strong>
            <div class="site-subtitle">
              <el-tag v-if="scope.row.domainStatus === 1" size="mini" type="info">已停用</el-tag>
              <span v-else>{{ scope.row.assigned === 1 ? '本站显示' : '本站隐藏' }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="主推" width="75" align="center">
          <template slot-scope="scope"><el-switch v-model="scope.row.featured" :active-value="1" :inactive-value="0" :disabled="siteDomainMode !== 'CUSTOM' || scope.row.assigned !== 1" /></template>
        </el-table-column>
        <el-table-column label="排序" width="105" align="center">
          <template slot-scope="scope"><el-input-number v-model="scope.row.sortOrder" :min="0" :max="9999" controls-position="right" size="mini" :disabled="siteDomainMode !== 'CUSTOM' || scope.row.assigned !== 1" /></template>
        </el-table-column>
        <el-table-column label="本站标签" min-width="145">
          <template slot-scope="scope"><el-input v-model="scope.row.displayLabel" size="mini" :disabled="siteDomainMode !== 'CUSTOM' || scope.row.assigned !== 1" placeholder="如：企业优选" /></template>
        </el-table-column>
        <el-table-column label="推荐理由" min-width="220">
          <template slot-scope="scope"><el-input v-model="scope.row.displayReason" size="mini" :disabled="siteDomainMode !== 'CUSTOM' || scope.row.assigned !== 1" placeholder="说明为什么适合本站客户" /></template>
        </el-table-column>
        <el-table-column label="转化方式" width="125">
          <template slot-scope="scope">
            <el-select v-model="scope.row.displayMode" size="mini" :disabled="siteDomainMode !== 'CUSTOM' || scope.row.assigned !== 1">
              <el-option v-for="item in displayModeOptions" :key="item.value" :label="item.label" :value="item.value" />
            </el-select>
          </template>
        </el-table-column>
      </el-table>
      <div v-if="siteDomainMode === 'CUSTOM'" class="site-domain-pagination">
        <el-pagination
          background
          layout="total, prev, pager, next, jumper"
          :total="filteredSiteDomainRows.length"
          :page-size="siteDomainPageSize"
          :current-page.sync="siteDomainPage"
          @current-change="handleSiteDomainPageChange"
        />
      </div>
      <div slot="footer"><el-button type="primary" :loading="siteDomainSaving" @click="submitSiteDomains">保存域名配置</el-button><el-button @click="siteDomainOpen=false">取消</el-button></div>
    </el-dialog>

    <el-dialog :title="articleSite ? articleSite.siteName + ' · 文章管理' : '文章管理'" :visible.sync="articlesOpen" width="1180px" append-to-body class="articles-dialog">
      <div class="article-toolbar">
        <div><strong>{{ articleSite ? articleSite.domain : '' }}</strong><span>定时文章到点后自动更新首页、站点地图和 RSS。</span></div>
        <div><el-button icon="el-icon-refresh" @click="getArticles">刷新</el-button><el-button v-hasPermi="['dnsr1:seo:article:add']" type="primary" icon="el-icon-plus" @click="openArticle()">新增文章</el-button></div>
      </div>
      <el-form :inline="true" size="small" :model="articleQuery" class="article-query">
        <el-form-item label="标题"><el-input v-model="articleQuery.title" clearable @keyup.enter.native="getArticles" /></el-form-item>
        <el-form-item label="状态"><el-select v-model="articleQuery.publishStatus" clearable><el-option label="草稿" value="DRAFT" /><el-option label="定时发布" value="SCHEDULED" /><el-option label="已发布" value="PUBLISHED" /></el-select></el-form-item>
        <el-form-item><el-button type="primary" icon="el-icon-search" @click="getArticles">搜索</el-button></el-form-item>
      </el-form>
      <el-table v-loading="articleLoading" :data="articleList">
        <el-table-column label="ID" prop="id" width="72" align="center" />
        <el-table-column label="文章" min-width="300"><template slot-scope="scope"><div class="article-title">{{ scope.row.title }}</div><div class="site-subtitle">/{{ articleSite ? articleSite.id : scope.row.siteId }}/{{ scope.row.id }}.html</div><div class="site-subtitle">{{ scope.row.summary }}</div></template></el-table-column>
        <el-table-column label="静态发布" width="126" align="center"><template slot-scope="scope"><el-tag size="mini" :type="articleStaticTagType(scope.row)">{{ articleStaticText(scope.row) }}</el-tag><div v-if="scope.row.staticPath" class="site-subtitle">{{ scope.row.staticPath }}</div></template></el-table-column>
        <el-table-column label="作者" prop="author" width="120" />
        <el-table-column label="发布时间（北京）" prop="publishedAt" width="180" />
        <el-table-column label="更新时间" prop="updateTime" width="168" />
        <el-table-column label="操作" width="250" :fixed="isMobileTable ? false : 'right'" align="center" class-name="mobile-action-column"><template slot-scope="scope"><el-button v-hasPermi="['dnsr1:seo:article:edit']" type="text" icon="el-icon-edit" @click="openArticle(scope.row)">编辑</el-button><el-button v-if="scope.row.publishStatus === 'DRAFT'" v-hasPermi="['dnsr1:seo:article:publish']" type="text" icon="el-icon-upload2" @click="publishArticle(scope.row)">发布</el-button><el-button v-else-if="scope.row.publishStatus === 'PUBLISHED'" v-hasPermi="['dnsr1:seo:article:publish']" type="text" icon="el-icon-download" @click="unpublishArticle(scope.row)">下线</el-button><el-button v-hasPermi="['dnsr1:seo:article:remove']" type="text" class="danger-btn" icon="el-icon-delete" @click="removeArticle(scope.row)">删除</el-button></template></el-table-column>
      </el-table>
      <pagination v-show="articleTotal>0" :total="articleTotal" :page.sync="articleQuery.pageNum" :limit.sync="articleQuery.pageSize" @pagination="getArticles" />
    </el-dialog>

    <el-dialog :title="articleForm.id ? '编辑文章' : '新增文章'" :visible.sync="articleOpen" width="1080px" append-to-body class="article-editor-dialog">
      <el-form ref="articleForm" :model="articleForm" :rules="articleRules" label-width="100px">
        <el-row :gutter="18">
          <el-col :xs="24" :md="16"><el-form-item label="文章标题" prop="title"><el-input v-model="articleForm.title" @blur="fillSlug" /></el-form-item></el-col>
          <el-col :xs="24" :md="8"><el-form-item label="发布状态"><el-select v-model="articleForm.publishStatus" style="width:100%"><el-option label="草稿" value="DRAFT" /><el-option label="定时发布" value="SCHEDULED" /><el-option label="已发布" value="PUBLISHED" /></el-select></el-form-item></el-col>
          <el-col :xs="24" :md="12"><el-form-item label="URL 标识" prop="slug"><el-input v-model="articleForm.slug" placeholder="例如 domain-guide" /><div class="form-tip">只使用小写字母、数字和短横线；留空会自动生成。</div></el-form-item></el-col>
          <el-col :xs="24" :md="6"><el-form-item label="作者"><el-input v-model="articleForm.author" /></el-form-item></el-col>
          <el-col :xs="24" :md="6"><el-form-item label="排序"><el-input-number v-model="articleForm.sortOrder" :min="0" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24" :md="12"><el-form-item :label="articleForm.publishStatus === 'SCHEDULED' ? '定时时间' : '发布时间'" :required="articleForm.publishStatus === 'SCHEDULED'"><el-date-picker v-model="articleForm.publishedAt" type="datetime" value-format="yyyy-MM-dd HH:mm:ss" placeholder="请选择北京时间" style="width:100%" /><div v-if="articleForm.publishStatus === 'SCHEDULED'" class="form-tip">按北京时间自动发布，改为草稿可取消定时。</div></el-form-item></el-col>
          <el-col :xs="24" :md="12"><el-form-item label="封面地址"><el-input v-model="articleForm.coverUrl" placeholder="https://... 或 /prod-api/profile/..." /></el-form-item></el-col>
          <el-col :xs="24" :md="12"><el-form-item label="封面描述"><el-input v-model="articleForm.coverAlt" placeholder="准确描述图片内容；留空使用文章标题" /></el-form-item></el-col>
          <el-col :xs="12" :md="6"><el-form-item label="封面宽度"><el-input-number v-model="articleForm.coverWidth" :min="1" :max="8000" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="12" :md="6"><el-form-item label="封面高度"><el-input-number v-model="articleForm.coverHeight" :min="1" :max="8000" style="width:100%" /></el-form-item></el-col>
          <el-col :xs="24"><el-form-item label="文章关键词"><el-input v-model="articleForm.keywords" placeholder="用逗号分隔，与正文实际内容一致" /></el-form-item></el-col>
          <el-col :xs="24"><el-form-item label="文章摘要"><el-input v-model="articleForm.summary" type="textarea" :rows="3" /></el-form-item></el-col>
          <el-col :xs="24"><el-form-item label="文章正文" prop="contentHtml"><ai-rich-editor v-model="articleForm.contentHtml" :attachments="articleAttachments" :height="380" :min-height="320" :file-size="20" @update:attachments="updateArticleAttachments" /></el-form-item></el-col>
          <el-col :xs="24"><el-form-item label="备注"><el-input v-model="articleForm.remark" type="textarea" :rows="2" /></el-form-item></el-col>
        </el-row>
      </el-form>
      <div slot="footer"><el-button type="primary" :loading="articleSaving" @click="submitArticle">{{ articleForm.publishStatus === 'SCHEDULED' ? '保存定时' : '保存文章' }}</el-button><el-button @click="articleOpen=false">取消</el-button></div>
    </el-dialog>
  </div>
</template>

<script>
import {
  listSeoSites, getSeoSite, addSeoSite, updateSeoSite, deleteSeoSite,
  publishSeoSite, publishAllSeoSites, getSeoStorage, listSeoArticles,
  getSeoArticle, addSeoArticle, updateSeoArticle, deleteSeoArticle,
  publishSeoArticle, unpublishSeoArticle,
  listSeoSiteDomains, saveSeoSiteDomains
} from '@/api/dnsr1/seo'
import AiRichEditor from '@/views/dnsr1/ai/components/AiRichEditor'
import { getTableViewMode } from '@/utils/tableViewMode'

const EMPTY_SITE = {
  id: undefined, domain: '', siteName: '', siteTitle: '', keywords: '', description: '', logoUrl: '', icp: '',
  platformUrl: '', baotaSiteName: '', domainMode: 'INHERIT', templateCode: 'DEFAULT_NATIVE', marketPosition: 'SELF_SERVICE', serviceLevel: 'ORDINARY', focusTopic: '二级域名接入', articlePath: 'root', urlStyle: 'ID_HTML',
  customCss: '', homeTemplateHtml: '', articleTemplateHtml: '', customHeadHtml: '', customBodyHtml: '',
  statisticsCode: '', pluginsJson: '{"siteStats":{"enabled":false}}',
  rssEnabled: '1', sitemapEnabled: '1', status: '0', remark: ''
}

const EMPTY_ARTICLE = {
  id: undefined, siteId: undefined, title: '', slug: '', summary: '', keywords: '', coverUrl: '', coverAlt: '', coverWidth: 1200, coverHeight: 630, author: '',
  contentHtml: '', attachmentsJson: '[]', publishStatus: 'DRAFT', publishedAt: undefined, sortOrder: 0, remark: ''
}

const DISPLAY_MODE_OPTIONS = [
  { label: '立即使用', value: 'DIRECT' },
  { label: '积分领取', value: 'POINTS' },
  { label: '定制方案', value: 'CONSULT' }
]

const SOURCE_TEMPLATE_FAMILIES = [
  'ApiFlow', 'ApiFlow', 'ApiFlow', 'Capital', 'Capital', 'Driven', 'Driven', 'Planar', 'Planar', 'Saa-Sleek',
  'Saa-Sleek', 'Saaas', 'Saaas', 'Syntive', 'Syntive', 'Lusion Labs', 'Lusion Labs', 'Lusion Labs', 'Lusion Home', 'Lusion Home',
  'ActiveTheory', 'ActiveTheory', 'Dogstudio', 'Dogstudio', 'Immersive Garden', 'Immersive Garden', 'Jesko', 'Jesko', 'Resend', 'Resend',
  'Capital', 'Driven', 'Planar', 'Saa-Sleek', 'Saaas', 'Syntive', 'Lusion Home', 'Dogstudio', 'Jesko', 'Resend'
]

const SOURCE_TEMPLATE_OPTIONS = SOURCE_TEMPLATE_FAMILIES.map((family, index) => ({
  value: `SOURCE_S${String(index + 1).padStart(2, '0')}`,
  label: `源码 ${String(index + 1).padStart(2, '0')} · ${family}`,
  description: `直接适配 th 中 ${family} 的原始布局、资源与动效，站名和 SEO 始终读取当前正式站点字段。`
}))

export default {
  name: 'Dnsr1SeoSites',
  components: { AiRichEditor },
  data() {
    return {
      loading: false,
      siteSaving: false,
      articleLoading: false,
      articleSaving: false,
      publishAllLoading: false,
      publishingId: undefined,
      total: 0,
      siteList: [],
      isMobileTable: false,
      tableViewMode: getTableViewMode(),
      activeModule: 'sites',
      workspaceModules: [
        { key: 'sites', name: '站点管理', note: '域名、品牌与发布', icon: 'el-icon-monitor' },
        { key: 'articles', name: '文章管理', note: '内容与静态页面', icon: 'el-icon-document' },
        { key: 'templates', name: '模板中心', note: '默认框架与主题', icon: 'el-icon-brush' }
      ],
      queryParams: { pageNum: 1, pageSize: 10, domain: '', siteName: '', templateCode: '', publishStatus: '' },
      templateOptions: [
        { value: 'DEFAULT_NATIVE', label: '默认 · 原生框架', description: '无外部依赖的稳定基线，包含首页、文章页、SEO 元数据与响应式阅读布局。' },
        { value: 'AURORA', label: '极光 · 动效服务', description: '服务型官网首屏，配本地原创主视觉、轻量动效与完整文章区。' },
        { value: 'JOURNAL', label: '期刊 · 资讯编辑', description: '适合更新频繁、标题密度较高的资讯型站点。' },
        { value: 'INK', label: '墨记 · 深度文章', description: '适合长文、教程和更强调正文阅读的站点。' },
        { value: 'FOREST', label: '青林 · 服务指南', description: '适合二级域名服务介绍与指南内容组合。' },
        { value: 'LANDING', label: '开场 · 转化落地页', description: '源自 MIT Landing Page，适合免费、积分和自助入口。' },
        { value: 'AGENCY', label: '机构 · 企业方案', description: '源自 MIT Agency，突出流程、能力与企业服务。' },
        { value: 'CLEAN_BLOG', label: '清阅 · 专栏博客', description: '源自 MIT Clean Blog，强调专题内容与搜索阅读。' },
        { value: 'CREATIVE', label: '锋面 · 创意服务', description: '源自 MIT Creative，适合场景化服务与鲜明主张。' },
        { value: 'NEW_AGE', label: '新域 · 移动业务', description: '源自 MIT New Age，适合 APP、小程序和移动页面。' },
        { value: 'HUGO', label: '轻站 · 极简 SaaS', description: '源自 MIT Hugo Landing Page，信息直接、加载轻量。' },
        { value: 'CATALOG', label: '域集 · 产品目录', description: '以域名列表和选择路径为核心的目录式首页。' },
        { value: 'ENTERPRISE', label: '矩阵 · 企业门户', description: '适合多团队、多品牌和长期项目的正式企业首页。' },
        { value: 'COLUMN', label: '纵栏 · 编辑服务', description: '大字号编辑排版与纵向信息栏，适合内容和服务并重的站点。' },
        { value: 'BLUEPRINT', label: '蓝图 · 清晰流程', description: '高对比蓝色长页，用步骤和规范感建立清晰的接入路径。' },
        { value: 'SIGNAL', label: '信号 · 深色技术', description: '深色高对比技术风，适合强调状态、规则与长期维护。' },
        { value: 'MODULAR', label: '模块 · 品牌网格', description: '非对称模块首页，品牌、服务重点与文章入口层次鲜明。' },
        { value: 'MONOCHROME', label: '黑白 · 直接表达', description: '黑白大字与严格分栏，适合主张明确、信息直接的服务站。' },
        { value: 'TIDELINE', label: '潮线 · 明亮服务', description: '明亮蓝色服务页，突出流程、说明和轻量转化。' },
        { value: 'NIGHTFALL', label: '夜幕 · 长期基建', description: '克制的深色企业技术风，适合定制与长期业务。' },
        { value: 'STUDIO', label: '工作室 · 观点编辑', description: '编辑部式留白与编号系统，适合有观点的内容型站点。' },
        { value: 'BRUTALIST', label: '醒目 · 粗野排版', description: '硬边框、大字号和强节奏，适合年轻、直接的品牌表达。' },
        { value: 'CANVAS', label: '画布 · 温暖内容', description: '纸张色、宋体与舒缓留白，适合新手友好的内容服务站。' },
        { value: 'DIRECTORY', label: '目录 · 索引优先', description: '先展示内容目录和接入方法，不使用常规大首屏结构。' },
        { value: 'GALLERY', label: '画廊 · 横向作品集', description: '横向滚动的内容画廊，节奏更像独立工作室与作品集网站。' },
        { value: 'CASEFILE', label: '档案 · 服务记录', description: '深色案例档案与纵向时间线，突出方法、过程和持续维护。' },
        { value: 'NEWSPAPER', label: '报刊 · 信息头版', description: '报纸头版式多栏排版，适合文章数量较多的知识站。' },
        { value: 'HORIZONTAL', label: '横卷 · 分屏浏览', description: '桌面端横向分屏、移动端顺序阅读，结构与常规官网明显不同。' },
        { value: 'NARROW', label: '书信 · 窄栏长读', description: '窄栏书信式说明与阅读清单，适合克制、可信的服务表达。' },
        { value: 'APIFLOW_GRID', label: '接口网格 · 赤红工程感', description: '源自 ApiFlow 的编辑网格、短首屏和高识别赤红入口。' },
        { value: 'VOICE_STRIPE', label: '声纹珊瑚 · 温暖接口站', description: '暖桃与珊瑚色组合，适合语音、客服与自动化服务。' },
        { value: 'AGENT_FRAME', label: '智能边框 · 极简实验室', description: '硬边框、大字号和错位媒体，适合 AI 与开发者内容。' },
        { value: 'PROTOCOL_RED', label: '协议红 · 规范说明站', description: '紧凑红白体系，突出规则、协议和接入步骤。' },
        { value: 'FLOW_CONSOLE', label: '流程控制台 · 服务编排', description: '以服务流程和实用文章为主的暖白控制台式首页。' },
        { value: 'CAPITAL_LIME', label: '资本青柠 · 深色数据台', description: '源自 Capital 的深海军蓝、青柠按钮与产品面板。' },
        { value: 'NIGHT_LEDGER', label: '夜账 · 深色研究站', description: '暗底黄绿数据风，适合研究、财务和运营内容。' },
        { value: 'DARK_FINANCE', label: '暗金财务 · 企业洞察', description: '黑金硬边框与大数字，适合企业分析和案例。' },
        { value: 'TRUST_METRIC', label: '信任指标 · 墨绿数据', description: '墨绿深色与柔和圆角，强调长期服务和可信指标。' },
        { value: 'DRIVEN_PEARL', label: '驱动留白 · 大字叙事', description: '源自 Driven 的极大留白、非对称肖像与行动主张。' },
        { value: 'KINETIC_TYPE', label: '动势字体 · 编辑官网', description: '错位媒体与强标题节奏，适合观点型品牌。' },
        { value: 'ORBIT_EDITOR', label: '轨道编辑 · 紫蓝专栏', description: '柔和紫蓝编辑感，服务说明和内容栏目并重。' },
        { value: 'SOFT_SIGNAL', label: '柔光信号 · 品牌叙事', description: '低饱和莓红与轻留白，适合创意和内容服务。' },
        { value: 'PLANAR_TILES', label: '平面拼贴 · 业务系统', description: '源自 Planar 的真实人物、信息拼贴与克制黑白。' },
        { value: 'SUPPLY_CANVAS', label: '供应画布 · 墨绿运营', description: '人物主视觉与业务便签组合，适合运营和供应服务。' },
        { value: 'MOSAIC_OS', label: '模块系统 · 暖灰拼贴', description: '模块化版面与硬边框，适合工具和目录型内容。' },
        { value: 'HUMAN_DASH', label: '人本面板 · 蓝灰服务', description: '以真实人物和清晰数据建立服务可信感。' },
        { value: 'QUIET_OPS', label: '静默运营 · 低噪官网', description: '灰褐低饱和与不对称内容节奏，适合长期运营站。' },
        { value: 'SLEEK_NEON', label: '霓虹暗舱 · 科技目录', description: '源自 Saa-Sleek 的纯黑卡片、青色入口与页面矩阵。' },
        { value: 'CYAN_GRID', label: '青色网格 · 安全工具', description: '深青网格与硬边框，适合安全、工具和技术内容。' },
        { value: 'DASH_GLOW', label: '数据微光 · 紫色夜站', description: '低亮紫光与大产品面板，适合分析和 AI 服务。' },
        { value: 'BLACK_PRISM', label: '黑曜棱镜 · 赤色技术', description: '近黑背景、赤色动作和锐利卡片形成强对比。' },
        { value: 'SAAAS_MATRIX', label: '矩阵数据 · 增长面板', description: '源自 Saaas 的大仪表盘、三段服务和完整内容闭环。' },
        { value: 'MIDNIGHT_CRM', label: '午夜客户台 · 蓝黑系统', description: '午夜蓝客户运营面板，适合 SaaS 与协作服务。' },
        { value: 'AQUA_TERMINAL', label: '青水终端 · 自动化站', description: '黑绿控制台和清晰指标，适合自动化与开发内容。' },
        { value: 'LUX_ANALYTICS', label: '奢华分析 · 黑金报告', description: '黑金分析台与报告式文章，适合研究和企业专题。' },
        { value: 'SYNTIVE_MIST', label: '雾面套件 · 柔和编辑', description: '源自 Syntive 的雾灰底、衬线标题与产品画廊。' },
        { value: 'PEARL_CLOUD', label: '珠光云 · 蓝灰知识站', description: '浅蓝珠光与大留白，适合知识、教育和云服务。' },
        { value: 'EDITORIAL_AI', label: '编辑智库 · 淡紫专栏', description: '淡紫编辑气质和柔和卡片，适合 AI 观察与专栏。' },
        { value: 'SOFT_AUTOMATE', label: '柔彩自动化 · 薄荷服务', description: '薄荷灰绿与产品画廊，适合自动化和效率内容。' },
        ...SOURCE_TEMPLATE_OPTIONS,
        { value: 'CUSTOM', label: '自定义 HTML', description: '基于统一变量契约完全自定义首页和文章页面。' }
      ],
      marketPositionOptions: [
        { value: 'FREE_TASK', label: '公益免费 · 任务领取' },
        { value: 'POINTS', label: '积分兑换' },
        { value: 'SELF_SERVICE', label: '自助开通' },
        { value: 'TEAM', label: '团队服务' },
        { value: 'ENTERPRISE', label: '企业方案' },
        { value: 'CUSTOM', label: '专属定制' }
      ],
      serviceLevelOptions: [
        { value: 'ORDINARY', label: '普通' },
        { value: 'RESILIENT', label: '抗用' },
        { value: 'DURABLE', label: '耐用' },
        { value: 'ROBUST', label: '抗封' },
        { value: 'CUSTOM', label: '定制域名' }
      ],
      siteOpen: false,
      siteTab: 'basic',
      siteForm: { ...EMPTY_SITE },
      siteRules: {
        domain: [{ required: true, message: '请输入绑定域名', trigger: 'blur' }],
        siteName: [{ required: true, message: '请输入站点名称', trigger: 'blur' }]
      },
      siteDomainOpen: false,
      siteDomainLoading: false,
      siteDomainSaving: false,
      siteDomainSite: null,
      siteDomainRows: [],
      siteDomainQuery: { keyword: '' },
      siteDomainMode: 'INHERIT',
      siteDomainPrimary: false,
      siteDomainInheritedFrom: '',
      siteDomainInheritedCount: 0,
      siteDomainPage: 1,
      siteDomainPageSize: 10,
      displayModeOptions: DISPLAY_MODE_OPTIONS,
      articlesOpen: false,
      articleSite: null,
      articleList: [],
      articleTotal: 0,
      articleQuery: { pageNum: 1, pageSize: 10, siteId: undefined, title: '', publishStatus: '' },
      articleOpen: false,
      articleForm: { ...EMPTY_ARTICLE },
      articleAttachments: [],
      articleRules: {
        title: [{ required: true, message: '请输入文章标题', trigger: 'blur' }],
        contentHtml: [{ required: true, message: '请输入文章正文', trigger: 'change' }]
      }
    }
  },
  created() {
    this.getList()
  },
  mounted() {
    this.syncSeoViewport()
    window.addEventListener('resize', this.syncSeoViewport)
    window.addEventListener('dnsr1-table-view-change', this.handleTableViewChange)
  },
  beforeDestroy() {
    window.removeEventListener('resize', this.syncSeoViewport)
    window.removeEventListener('dnsr1-table-view-change', this.handleTableViewChange)
  },
  computed: {
    isCompactSiteList() {
      return this.isMobileTable && this.tableViewMode === 'list'
    },
    selectedSiteDomainCount() {
      return this.siteDomainRows.filter(item => item.assigned === 1).length
    },
    filteredSiteDomainRows() {
      const keyword = (this.siteDomainQuery.keyword || '').trim().toLowerCase()
      return this.siteDomainRows.filter(item => {
        return !keyword || (item.domainName || '').toLowerCase().includes(keyword)
      })
    },
    pagedSiteDomainRows() {
      const start = (this.siteDomainPage - 1) * this.siteDomainPageSize
      return this.filteredSiteDomainRows.slice(start, start + this.siteDomainPageSize)
    }
  },
  methods: {
    syncSeoViewport() {
      this.isMobileTable = window.innerWidth <= 768
      this.tableViewMode = getTableViewMode()
      this.$nextTick(() => this.resetSiteTableScroll())
    },
    handleTableViewChange(event) {
      this.tableViewMode = event && event.detail && event.detail.mode
        ? event.detail.mode
        : getTableViewMode()
      this.$nextTick(() => this.resetSiteTableScroll())
    },
    resetSiteTableScroll() {
      const table = this.$refs.siteTable
      if (table && table.bodyWrapper) table.bodyWrapper.scrollLeft = 0
    },
    getList() {
      this.loading = true
      listSeoSites(this.queryParams).then(res => {
        this.siteList = res.rows || []
        this.total = res.total || 0
        this.$nextTick(() => this.resetSiteTableScroll())
      }).finally(() => { this.loading = false })
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.queryParams = { pageNum: 1, pageSize: 10, domain: '', siteName: '', templateCode: '', publishStatus: '' }
      this.getList()
    },
    openSite(row) {
      this.siteTab = 'basic'
      this.siteForm = { ...EMPTY_SITE }
      if (!row || !row.id) {
        this.siteOpen = true
        this.$nextTick(() => this.$refs.siteForm && this.$refs.siteForm.clearValidate())
        return
      }
      getSeoSite(row.id).then(res => {
        this.siteForm = { ...EMPTY_SITE, ...(res.data || {}) }
        this.siteOpen = true
        this.$nextTick(() => this.$refs.siteForm && this.$refs.siteForm.clearValidate())
      })
    },
    submitSite() {
      this.$refs.siteForm.validate(valid => {
        if (!valid) return
        this.siteSaving = true
        const request = this.siteForm.id ? updateSeoSite(this.siteForm) : addSeoSite(this.siteForm)
        request.then(() => {
          this.$modal.msgSuccess(this.siteForm.id ? '站点已保存，请重新发布静态页' : '站点已创建，可以开始发布文章')
          this.siteOpen = false
          this.getList()
        }).finally(() => { this.siteSaving = false })
      })
    },
    handleSiteMobileCommand(command, row) {
      const actions = {
        articles: () => this.openArticles(row),
        domains: () => this.openSiteDomains(row),
        edit: () => this.openSite(row),
        publish: () => this.publishSite(row),
        remove: () => this.removeSite(row)
      }
      if (actions[command]) actions[command]()
    },
    openSiteDomains(row) {
      this.siteDomainSite = row
      this.siteDomainRows = []
      this.siteDomainQuery = { keyword: '' }
      this.siteDomainMode = row.domainMode || 'INHERIT'
      this.siteDomainPrimary = false
      this.siteDomainInheritedFrom = ''
      this.siteDomainInheritedCount = 0
      this.siteDomainPage = 1
      this.siteDomainOpen = true
      this.siteDomainLoading = true
      listSeoSiteDomains(row.id).then(res => {
        const data = res.data || {}
        this.siteDomainMode = data.mode || this.siteDomainMode
        this.siteDomainPrimary = data.primarySite === true
        this.siteDomainInheritedFrom = data.inheritedFrom || ''
        this.siteDomainInheritedCount = Number(data.inheritedCount || 0)
        this.siteDomainRows = (data.rows || []).map(item => ({
          ...item,
          assigned: item.assigned === 1 ? 1 : 0,
          featured: item.featured === 1 ? 1 : 0,
          sortOrder: Number(item.sortOrder || 0),
          displayMode: item.displayMode || 'DIRECT'
        }))
        this.$nextTick(() => this.syncSiteDomainTableSelection())
      }).finally(() => { this.siteDomainLoading = false })
    },
    resetSiteDomainPage() {
      this.siteDomainPage = 1
      this.$nextTick(() => this.syncSiteDomainTableSelection())
    },
    handleSiteDomainPageChange() {
      this.$nextTick(() => this.syncSiteDomainTableSelection())
    },
    siteDomainSelectable() {
      return this.siteDomainMode === 'CUSTOM'
    },
    handleSiteDomainSelect(selection, row) {
      row.assigned = selection.some(item => item.domainId === row.domainId) ? 1 : 0
      if (row.assigned !== 1) row.featured = 0
    },
    handleSiteDomainSelectAll(selection) {
      const selectedIds = selection.map(item => item.domainId)
      this.pagedSiteDomainRows.forEach(row => {
        row.assigned = selectedIds.indexOf(row.domainId) > -1 ? 1 : 0
        if (row.assigned !== 1) row.featured = 0
      })
    },
    batchSetCurrentSiteDomainPage(value) {
      this.pagedSiteDomainRows.forEach(row => {
        row.assigned = value
        if (value !== 1) row.featured = 0
      })
      this.$nextTick(() => this.syncSiteDomainTableSelection())
    },
    batchSetFilteredSiteDomains(value) {
      this.filteredSiteDomainRows.forEach(row => {
        row.assigned = value
        if (value !== 1) row.featured = 0
      })
      this.$nextTick(() => this.syncSiteDomainTableSelection())
    },
    syncSiteDomainTableSelection() {
      const table = this.$refs.siteDomainTable
      if (!table) return
      table.clearSelection()
      this.pagedSiteDomainRows.forEach(row => {
        if (row.assigned === 1) table.toggleRowSelection(row, true)
      })
    },
    handleSiteDomainModeChange(mode) {
      if (mode === 'CUSTOM') {
        this.$nextTick(() => this.syncSiteDomainTableSelection())
        return
      }
      this.$nextTick(() => this.syncSiteDomainTableSelection())
    },
    submitSiteDomains() {
      if (!this.siteDomainSite) return
      const domains = this.siteDomainRows.filter(item => item.assigned === 1).map(item => ({
        domainId: item.domainId,
        featured: item.featured === 1 ? 1 : 0,
        sortOrder: Number(item.sortOrder || 0),
        displayLabel: item.displayLabel || '',
        displayReason: item.displayReason || '',
        displayMode: item.displayMode || 'DIRECT'
      }))
      this.siteDomainSaving = true
      saveSeoSiteDomains(this.siteDomainSite.id, {
        mode: this.siteDomainMode,
        domains: this.siteDomainMode === 'CUSTOM' ? domains : []
      }).then(res => {
        const data = res.data || {}
        this.$modal.msgSuccess(data.message || `已保存 ${domains.length} 条展示域名`)
        this.siteDomainOpen = false
        this.getList()
      }).finally(() => { this.siteDomainSaving = false })
    },
    removeSite(row) {
      this.$modal.confirm(`确认删除并下线站点 ${row.domain} 吗？文章数据会软删除，静态目录会移入回收区。`).then(() => deleteSeoSite(row.id)).then(() => {
        this.$modal.msgSuccess('站点已删除并下线')
        this.getList()
      }).catch(() => {})
    },
    publishSite(row) {
      this.publishingId = row.id
      publishSeoSite(row.id).then(res => {
        this.$modal.msgSuccess((res.data && res.data.message) || '静态站点发布成功')
        this.getList()
      }).finally(() => { this.publishingId = undefined })
    },
    publishAll() {
      this.$modal.confirm('确认重新生成并发布全部启用的 SEO 站点吗？').then(() => {
        this.publishAllLoading = true
        return publishAllSeoSites()
      }).then(res => {
        const data = res.data || {}
        if (data.failed) this.$modal.msgWarning(`批量发布完成：成功 ${data.success || 0}，失败 ${data.failed}`)
        else this.$modal.msgSuccess(`批量发布完成：成功 ${data.success || 0} 个站点`)
        this.getList()
      }).catch(() => {}).finally(() => { this.publishAllLoading = false })
    },
    showStorage() {
      getSeoStorage().then(res => {
        const data = res.data || {}
        this.$alert(`静态目录：${data.root || '-'}\n目录状态：${data.exists ? '已创建' : '未创建'} / ${data.writable ? '可写' : '不可写'}\n启用站点：${data.siteCount || 0} 个`, 'SEO 静态发布目录', { confirmButtonText: '知道了' })
      })
    },
    openPublicSite(row) {
      window.open('https://' + row.domain + '/', '_blank')
    },
    openArticles(site) {
      this.articleSite = site
      this.articleQuery = { pageNum: 1, pageSize: 10, siteId: site.id, title: '', publishStatus: '' }
      this.articlesOpen = true
      this.getArticles()
    },
    getArticles() {
      if (!this.articleSite) return
      this.articleLoading = true
      this.articleQuery.siteId = this.articleSite.id
      listSeoArticles(this.articleQuery).then(res => {
        this.articleList = res.rows || []
        this.articleTotal = res.total || 0
      }).finally(() => { this.articleLoading = false })
    },
    openArticle(row) {
      this.articleForm = { ...EMPTY_ARTICLE, siteId: this.articleSite.id, author: this.articleSite.siteName }
      this.articleAttachments = []
      if (!row || !row.id) {
        this.articleOpen = true
        this.$nextTick(() => this.$refs.articleForm && this.$refs.articleForm.clearValidate())
        return
      }
      getSeoArticle(row.id).then(res => {
        this.articleForm = { ...EMPTY_ARTICLE, ...(res.data || {}) }
        this.articleAttachments = this.parseAttachments(this.articleForm.attachmentsJson)
        this.articleOpen = true
        this.$nextTick(() => this.$refs.articleForm && this.$refs.articleForm.clearValidate())
      })
    },
    preparePublishTime() {
      const row = this.articleForm
      if (row.publishStatus === 'DRAFT') {
        row.publishedAt = null
        return true
      }
      const time = Date.parse(String(row.publishedAt || '').replace(' ', 'T') + '+08:00')
      if (row.publishStatus === 'SCHEDULED' && !(time > Date.now())) {
        this.$modal.msgError('定时发布需要填写未来的北京时间')
        return false
      }
      if (time > Date.now()) row.publishStatus = 'SCHEDULED'
      return true
    },
    submitArticle() {
      this.$refs.articleForm.validate(valid => {
        if (!valid) return
        if (!this.preparePublishTime()) return
        this.articleSaving = true
        this.articleForm.attachmentsJson = JSON.stringify(this.articleAttachments || [])
        const request = this.articleForm.id ? updateSeoArticle(this.articleForm) : addSeoArticle(this.articleForm)
        request.then(() => {
          this.$modal.msgSuccess(this.articleForm.publishStatus === 'SCHEDULED' ? '已安排发布（北京时间）' + this.articleForm.publishedAt : '文章已保存，已发布文章需重新发布站点以更新静态页')
          this.articleOpen = false
          this.getArticles()
          this.getList()
        }).finally(() => { this.articleSaving = false })
      })
    },
    publishArticle(row) {
      publishSeoArticle(row.id).then(res => {
        this.$modal.msgSuccess((res.data && res.data.message) || '文章与站点静态页发布成功')
        this.getArticles()
        this.getList()
      })
    },
    unpublishArticle(row) {
      this.$modal.confirm(`确认下线文章“${row.title}”并重新生成站点吗？`).then(() => unpublishSeoArticle(row.id)).then(() => {
        this.$modal.msgSuccess('文章已下线，站点静态页已更新')
        this.getArticles()
        this.getList()
      }).catch(() => {})
    },
    removeArticle(row) {
      this.$modal.confirm(`确认删除文章“${row.title}”吗？删除后请重新发布站点。`).then(() => deleteSeoArticle(row.id)).then(() => {
        this.$modal.msgSuccess('文章已删除')
        this.getArticles()
        this.getList()
      }).catch(() => {})
    },
    fillSlug() {
      if (this.articleForm.slug || !this.articleForm.title) return
      const slug = this.articleForm.title.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '')
      this.articleForm.slug = slug || `article-${Date.now()}`
    },
    updateArticleAttachments(items) {
      this.articleAttachments = items || []
    },
    parseAttachments(value) {
      try { return JSON.parse(value || '[]') } catch (e) { return [] }
    },
    templateLabel(value) {
      const item = this.templateOptions.find(option => option.value === value)
      return item ? item.label : (value || '视野 · 现代服务')
    },
    marketPositionLabel(value) {
      const item = this.marketPositionOptions.find(option => option.value === value)
      return item ? item.label : '自助开通'
    },
    serviceLevelLabel(value) {
      const item = this.serviceLevelOptions.find(option => option.value === value)
      return item ? item.label : '普通'
    },
    publishStatusText(value) {
      return { UNPUBLISHED: '未发布', DIRTY: '待更新', PUBLISHED: '已发布', FAILED: '发布失败' }[value] || '未发布'
    },
    publishTagType(value) {
      return { PUBLISHED: 'success', DIRTY: 'warning', FAILED: 'danger', UNPUBLISHED: 'info' }[value] || 'info'
    },
    articleStaticText(row) {
      if (row.publishStatus === 'SCHEDULED') return '定时发布'
      if (row.publishStatus !== 'PUBLISHED') return '草稿'
      return row.staticPath ? '发布成功' : '等待发布'
    },
    articleStaticTagType(row) {
      if (row.publishStatus === 'SCHEDULED') return 'warning'
      if (row.publishStatus !== 'PUBLISHED') return 'info'
      return row.staticPath ? 'success' : 'warning'
    }
  }
}
</script>

<style scoped>
.seo-cluster-page { color: #1f2937; }
.page-hero { display:flex; justify-content:space-between; align-items:flex-end; gap:20px; padding:22px 24px; margin-bottom:14px; border:1px solid rgba(148,163,184,.22); border-radius:20px; background:rgba(255,255,255,.76); box-shadow:0 16px 38px rgba(37,49,72,.06); }
.page-hero h2 { margin:4px 0 6px; font-size:26px; }
.page-hero p { margin:0; color:#64748b; }
.eyebrow { color:#64748b; font-size:11px; letter-spacing:.14em; }
.hero-actions { display:flex; gap:8px; flex-wrap:wrap; }
.seo-alert { margin-bottom:14px; }
.workspace-nav { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:10px; margin-bottom:14px; }
.workspace-nav button { display:flex; align-items:center; gap:11px; padding:14px; border:1px solid #e5eaf1; border-radius:14px; background:#fff; color:#64748b; text-align:left; cursor:pointer; }
.workspace-nav button.active { border-color:#45494f; color:#45494f; background:#f6f7f8; box-shadow:0 8px 22px rgba(69, 73, 79,.09); }
.workspace-nav i { font-size:21px; }.workspace-nav span { display:flex; flex-direction:column; gap:3px; }.workspace-nav strong { color:#27364a; }.workspace-nav small { font-size:11px; }
.list-card { border-radius:18px; }
.module-guide { display:flex; flex-direction:column; gap:5px; margin-bottom:14px; padding:13px 15px; border-radius:12px; background:#f6f7f8; color:#64748b; }.module-guide strong { color:#27364a; }.module-guide code { color:#45494f; }
.panel-heading { display:flex; justify-content:space-between; gap:16px; align-items:flex-start; margin-bottom:18px; }.panel-heading h3 { margin:4px 0 5px; font-size:21px; }.panel-heading p { margin:0; color:#7a8798; }
.template-grid { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:14px; }.template-card { border:1px solid #e6eaf0; border-radius:14px; padding:15px; background:#fff; }.template-card.primary { border-color:#cdd1d6; background:#f6f7f8; }.template-card h4 { margin:11px 0 6px; }.template-card p { min-height:44px; margin:0 0 10px; color:#758196; font-size:13px; line-height:1.65; }
.template-preview { height:104px; padding:18px; border-radius:10px; background:#f6f7f8; }.template-preview span { display:block; height:8px; margin-bottom:10px; border-radius: var(--r-sm); background:#45494f; }.template-preview span:nth-child(1){width:42%;height:16px}.template-preview span:nth-child(2){width:82%}.template-preview span:nth-child(3){width:65%}.preview-aurora{background:#181b20}.preview-aurora span{background:linear-gradient(90deg,#45494f,#45494f)}.preview-aurora span:nth-child(3){width:35%}.preview-journal{background:#f6f0e8}.preview-ink{background:#eeeef2}.preview-forest{background:#edf6ef}.preview-landing{background:linear-gradient(135deg,#292d33,#292d33)}.preview-landing span{background:#fff}.preview-agency{background:#172033}.preview-agency span{background:#f5c451}.preview-clean_blog{background:#f7f2e9}.preview-clean_blog span{background:#31343b}.preview-creative{background:#ff7043}.preview-creative span{background:#2b1710}.preview-new_age{background:linear-gradient(135deg,#f2eaff,#ffd8ed)}.preview-new_age span{background:#7c3aed}.preview-hugo{background:#f6f7f8}.preview-catalog{background:#eef1f5}.preview-catalog span:nth-child(2),.preview-catalog span:nth-child(3){width:100%}.preview-enterprise{background:#e6e8eb}.preview-enterprise span{background:#292d33}.preview-custom{background:#f2f3f5}
.query-form { padding-bottom:4px; }
.domain-link { border:0; padding:0; background:none; color:#45494f; font-weight:700; cursor:pointer; font-size:14px; }
.site-name,.article-title { margin-top:4px; font-weight:650; color:#27364a; }
.position-tag { margin-left:5px; }
.site-subtitle { margin-top:3px; color:#7a8798; font-size:12px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
.danger-btn { color:#f56c6c; }
.form-tip { margin-top:5px; color:#8a94a3; font-size:12px; line-height:1.5; }
.template-alert { margin-bottom:18px; }
.article-toolbar { display:flex; justify-content:space-between; align-items:center; gap:16px; margin-bottom:14px; }
.article-toolbar>div:first-child { display:flex; flex-direction:column; gap:3px; }
.article-toolbar span { color:#7a8798; font-size:12px; }
.article-query { padding:12px 14px 0; border-radius:12px; background:#f6f7f8; }
.site-domain-alert { margin-bottom:14px; }
.site-domain-mode { display:flex; align-items:center; justify-content:space-between; gap:18px; margin-bottom:12px; padding:14px 16px; border:1px solid #e6e8eb; border-radius:12px; background:#f6f7f8; }
.site-domain-mode>div { display:flex; flex-direction:column; gap:4px; }
.site-domain-mode strong { color:#253650; }
.site-domain-mode span { color:#7a8798; font-size:12px; line-height:1.55; }
.site-domain-toolbar { display:flex; justify-content:space-between; align-items:center; gap:18px; margin-bottom:12px; }
.site-domain-toolbar>div { display:flex; flex:1 1 760px; flex-wrap:wrap; gap:10px; min-width:0; }
.site-domain-toolbar>div .el-input { flex:1 1 220px; }
.site-domain-toolbar span { color:#7a8798; font-size:12px; text-align:right; }
.site-domain-pagination { display:flex; justify-content:flex-end; margin-top:14px; }
@media(max-width:768px) {
  .workspace-nav,.template-grid { grid-template-columns:1fr; }
  .page-hero,.article-toolbar { align-items:stretch; flex-direction:column; }
  .hero-actions,.article-toolbar>div:last-child { display:grid; grid-template-columns:1fr; }
  .hero-actions .el-button,.article-toolbar .el-button { width:100%; margin-left:0; }
  .site-table { width:100%; overflow:hidden; }
  .site-table.is-mobile-list ::v-deep .el-table__header,
  .site-table.is-mobile-list ::v-deep .el-table__body { width:auto !important; min-width:100%; }
  .site-table.is-mobile-list ::v-deep .el-table__body-wrapper { overflow-x:hidden; }
  .site-table.is-mobile-list ::v-deep td:first-child .cell { padding-right:10px; padding-left:10px; }
  .site-table.is-mobile-list ::v-deep .domain-link,
  .site-table.is-mobile-list ::v-deep .site-name,
  .site-table.is-mobile-list ::v-deep .site-subtitle {
    display:block;
    width:100%;
    max-width:100%;
    overflow:hidden;
    text-overflow:ellipsis;
    text-align:left;
  }
  .compact-site-meta { display:flex; align-items:center; gap:6px; margin-top:6px; color:#8090a5; font-size:11px; }
  .site-table.is-mobile-list ::v-deep .mobile-action-column .cell {
    min-height:0;
    padding:4px 0;
    display:flex;
    align-items:center;
    justify-content:center;
  }
  .site-table.is-mobile-list ::v-deep .mobile-action-column .el-dropdown,
  .site-table.is-mobile-list ::v-deep .mobile-action-column .el-button { width:auto; }
  .site-domain-mode,.site-domain-toolbar { align-items:stretch; flex-direction:column; }
  .site-domain-mode .el-radio-group { display:flex; }
  .site-domain-mode ::v-deep .el-radio-button { flex:1; }
  .site-domain-mode ::v-deep .el-radio-button__inner { width:100%; }
  .site-domain-toolbar>div { width:100%; flex-direction:column; flex-wrap:nowrap; }
  .site-domain-toolbar>div .el-input,
  .site-domain-toolbar>div .el-button { width:100%; flex:none; margin-left:0; }
  .site-domain-toolbar span { text-align:left; }
  .site-domain-pagination { justify-content:flex-start; overflow-x:auto; }
}
</style>
