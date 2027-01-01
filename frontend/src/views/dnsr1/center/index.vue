<template>
  <div class="app-container dnsr1-center">
    <el-row v-if="activeTab === 'dashboard'" :gutter="16" class="mb16 account-overview-strip">
      <el-col :xs="24" :sm="12" :md="6">
        <el-card shadow="never" class="metric-card">
          <div class="metric-label">积分余额</div>
          <div class="metric-value">{{ formatPoints(account.balance) }}</div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :md="6">
        <el-card shadow="never" class="metric-card">
          <div class="metric-label">解析数量</div>
          <div class="metric-value">{{ recordTotal }}</div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :md="6">
        <el-card shadow="never" class="metric-card">
          <div class="metric-label">会员组</div>
          <div class="metric-value text">{{ context.memberGroup && context.memberGroup.groupName || '默认会员' }}</div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :md="6">
        <el-card shadow="never" class="metric-card">
          <div class="metric-label">用户名</div>
          <div class="metric-value text">{{ currentAccount }}</div>
        </el-card>
      </el-col>
    </el-row>

    <el-tabs v-model="activeTab" :class="{ 'overview-tabs': activeTab === 'dashboard' }" type="border-card">
      <el-tab-pane lazy label="控制台" name="dashboard">
        <el-card shadow="never" class="console-panel">
          <div class="shortcut-heading">
            <strong>常用服务</strong>
          </div>
          <console-shortcuts :items="visibleConsoleActions" @select="goConsoleTab($event.tab)" />
        </el-card>
        <el-row :gutter="16">
          <el-col :xs="24" :lg="16">
            <el-card shadow="never" class="console-panel">
              <div slot="header" class="console-panel-head">
                <span>最近解析</span>
                <el-button size="mini" icon="el-icon-refresh" @click="getRecords">刷新</el-button>
              </div>
              <el-table v-loading="recordLoading" class="no-card-table" :data="recordList.slice(0, 5)">
                <div slot="empty" v-if="!recordLoading">
                  暂无解析
                  <el-button type="text" @click="goConsoleTab('domains')">选择域名，创建第一条解析 →</el-button>
                </div>
                <el-table-column label="完整域名" prop="fqdn" min-width="200" show-overflow-tooltip>
                  <template slot-scope="scope">
                    <button v-if="scope.row.fqdn" type="button" class="domain-open-link" @click.stop="openDomain(scope.row.fqdn)">
                      <span>{{ scope.row.fqdn }}</span>
                      <i class="el-icon-top-right" />
                    </button>
                    <span v-else>-</span>
                  </template>
                </el-table-column>
                <el-table-column label="类型" prop="recordType" width="80" align="center" />
                <el-table-column label="状态" prop="status" width="90" align="center">
                  <template slot-scope="scope"><el-tag :type="optionType(statusOptions, scope.row.status)">{{ optionLabel(statusOptions, scope.row.status) }}</el-tag></template>
                </el-table-column>
                <el-table-column label="到期时间" prop="expireTime" width="110" align="center">
                  <template slot-scope="scope"><span :title="parseTime(scope.row.expireTime)">{{ parseTime(scope.row.expireTime, '{y}-{m}-{d}') }}</span></template>
                </el-table-column>
              </el-table>
            </el-card>
          </el-col>
          <el-col :xs="24" :lg="8">
            <el-card shadow="never" class="console-panel announcement-panel" v-loading="noticeLoading">
              <div slot="header" class="console-panel-head announcement-head">
                <span>站点公告</span>
                <div class="announcement-actions">
                  <el-button v-if="userNoticeList.length > 3" size="mini" type="text" @click="toggleAllNotices">
                    {{ noticeListExpanded ? '收起公告' : '展开全部公告' }}
                  </el-button>
                  <el-button size="mini" icon="el-icon-refresh" @click="getUserNotices">刷新</el-button>
                </div>
              </div>
              <div v-if="!userNoticeList.length" class="announcement-empty">暂无公告</div>
              <div v-else class="announcement-list" :class="{ 'is-expanded': noticeListExpanded }">
                <div v-for="item in displayedUserNotices" :key="item.noticeId" class="announcement-item" :class="{ 'is-top': Number(item.topFlag) === 1, 'is-read': item.isRead }">
                  <button type="button" class="announcement-row" @click="openUserNotice(item)">
                    <span class="announcement-title-wrap">
                      <el-tag v-if="Number(item.topFlag) === 1" size="mini" type="danger">置顶</el-tag>
                      <el-tag v-if="Number(item.popupFlag) === 1" size="mini" type="warning">后台弹窗</el-tag>
                      <el-tag v-if="Number(item.registerPopupFlag) === 1" size="mini" type="info">注册须知</el-tag>
                      <span class="announcement-title">{{ item.noticeTitle }}</span>
                    </span>
                    <span class="announcement-meta">
                      <span>{{ parseTime(item.publishTime || item.updateTime || item.createTime) }}</span>
                      <i class="el-icon-view" />
                    </span>
                  </button>
                </div>
              </div>
            </el-card>
          </el-col>
        </el-row>
      </el-tab-pane>
      <el-tab-pane lazy label="实名认证" name="realname">
        <div class="realname-panel" :class="'status-' + realnameStatusClass">
          <div class="realname-hero">
            <div class="realname-hero-icon"><i :class="realnameStatusIcon" /></div>
            <div class="realname-hero-copy">
              <h3>{{ realnameText }}</h3>
              <p>{{ realnameStatusHint }}</p>
            </div>
            <el-tag v-if="realnameProviderText !== '-'" :type="realnameAlertType" effect="plain">{{ realnameProviderText }}</el-tag>
          </div>
          <div v-if="realnameRemarkText" class="realname-explain">
            <i class="el-icon-info" />
            <span>{{ realnameRemarkText }}</span>
          </div>
          <div class="realname-summary">
            <div class="realname-summary-item">
              <span>状态</span>
              <strong>{{ realnameText }}</strong>
            </div>
            <div class="realname-summary-item">
              <span>接口</span>
              <strong>{{ realnameProviderText }}</strong>
            </div>
            <div class="realname-summary-item">
              <span>姓名</span>
              <strong>{{ realnameMaskedName }}</strong>
            </div>
            <div class="realname-summary-item">
              <span>证件</span>
              <strong>{{ realnameMaskedId }}</strong>
            </div>
          </div>
          <el-alert v-if="!realnameEnabled" title="实名认证暂未开启" type="info" :closable="false" show-icon />
          <el-alert v-else-if="realnameResult.message" :title="realnameResult.message" :type="realnameAlertType" :closable="false" show-icon class="realname-message" />
          <el-alert v-if="realnameError" :title="realnameError" type="warning" :closable="false" show-icon class="realname-message" />
          <div v-if="realnameAuthUrl && !isRealnamePassed" class="realname-auth-card">
            <div class="auth-card-copy">
              <div class="auth-card-title">{{ realnameActionTitle }}</div>
              <div class="auth-card-desc">
                外部 H5 无法直接完成支付宝身份核验，手机端请唤起支付宝继续；电脑端可用手机扫码。
              </div>
              <div class="auth-card-actions">
                <el-button type="primary" icon="el-icon-mobile-phone" @click="openAlipayCertify">打开支付宝认证</el-button>
                <el-button plain icon="el-icon-link" @click="openAuthUrl">打开认证链接</el-button>
                <el-button plain icon="el-icon-refresh" :loading="realnameQuerying" :disabled="realnameSubmitting" @click="queryRealname">查询结果</el-button>
              </div>
            </div>
            <button v-if="realnameQrDataUrl" type="button" class="auth-qr-button" @click="openAlipayCertify">
              <img :src="realnameQrDataUrl" alt="实名认证二维码">
              <span>点击或扫码</span>
            </button>
          </div>
          <el-form
            v-if="realnameEnabled && !isRealnamePassed"
            ref="realnameForm"
            :model="realnameForm"
            :rules="realnameRules"
            label-width="86px"
            class="realname-form"
          >
            <el-row :gutter="12">
              <el-col :xs="24" :md="8">
                <el-form-item label="姓名" prop="realName">
                  <el-input v-model="realnameForm.realName" maxlength="64" />
                </el-form-item>
              </el-col>
              <el-col :xs="24" :md="10">
                <el-form-item label="身份证号" prop="idCard">
                  <el-input
                    v-model="realnameForm.idCard"
                    maxlength="18"
                    v-autofill="{ name: 'realname-id-card', autocomplete: 'off' }"
                    show-password
                  />
                </el-form-item>
              </el-col>
              <el-col :xs="24" :md="6">
                <div class="realname-actions">
                  <el-button type="primary" icon="el-icon-user-solid" :loading="realnameSubmitting" :disabled="realnameQuerying" @click="submitRealname">发起认证</el-button>
                  <el-button icon="el-icon-refresh" :loading="realnameQuerying" :disabled="realnameSubmitting" @click="queryRealname">查询结果</el-button>
                </div>
              </el-col>
            </el-row>
          </el-form>
          <div v-if="realnameResult.faceIdToken" class="realname-token-line">
            <el-input v-model="realnameResult.faceIdToken" readonly>
              <template slot="prepend">FaceIdToken</template>
            </el-input>
          </div>
        </div>
      </el-tab-pane>

      <el-tab-pane lazy v-if="false && !isRestrictedRole" label="白云一级域名注册" name="registration">
        <domain-registration v-if="activeTab === 'registration'" :mobile="isMobileViewport"
          :verified-name="context.profile && Number(context.profile.realnameStatus) === 1 ? (context.profile.realNamePlain || '') : null">
          <template slot="payment" slot-scope="payment">
            <el-radio-group :value="payment.value" class="pay-type-group" @input="payment.choose">
              <el-radio-button v-if="payment.allowed.includes('alipay')" label="alipay"><span class="pay-option"><span class="pay-method-dot pay-method-alipay"><span class="pay-letter">支</span></span>支付宝</span></el-radio-button>
              <el-radio-button v-if="payment.allowed.includes('wxpay')" label="wxpay"><span class="pay-option"><span class="pay-method-dot pay-method-wxpay"><svg-icon icon-class="wechat" /></span>微信</span></el-radio-button>
              <el-radio-button v-if="payment.allowed.includes('qqpay')" label="qqpay">QQ钱包</el-radio-button>
            </el-radio-group>
          </template>
        </domain-registration>
      </el-tab-pane>
      <el-tab-pane lazy label="域名列表" name="domains">
        <div class="domain-catalog-panel">
          <div class="domain-catalog-head">
            <div class="domain-catalog-actions">
              <form class="domain-catalog-search" role="search" aria-label="域名筛选" @submit.prevent="handleDomainSearch">
                <el-input
                  v-model.trim="domainQuery.keyword"
                  clearable
                  placeholder="搜索主域名"
                  aria-label="搜索主域名"
                  enterkeyhint="search"
                  @clear="handleDomainSearch"
                />
                <el-button type="primary" native-type="submit" icon="el-icon-search">搜索</el-button>
              </form>
              <div v-if="activeTab === 'domains'" class="domain-view-switch" aria-label="域名列表视图切换">
                <button type="button" :class="{ active: domainCatalogMode === 'card' }" title="卡片视图" @click="setDomainCatalogMode('card')">
                  <i class="el-icon-s-grid" />
                  <span>卡片</span>
                </button>
                <button type="button" :class="{ active: domainCatalogMode === 'list' }" title="列表视图" @click="setDomainCatalogMode('list')">
                  <i class="el-icon-tickets" />
                  <span>列表</span>
                </button>
              </div>
              <el-button icon="el-icon-refresh" plain :loading="domainLoading" @click="loadDomains">刷新</el-button>
            </div>
          </div>
          <div v-if="domainList.length || domainQuery.groupType !== 'DEFAULT' || domainQuery.keyword" class="domain-filter-bar">
            <div class="domain-group-tabs" role="tablist" aria-label="域名分组筛选">
              <button
                v-for="g in domainGroupOptions()"
                :key="g.key"
                type="button"
                role="tab"
                class="domain-group-tab"
                :class="{ active: (domainQuery.groupType || 'DEFAULT') === g.key }"
                :aria-selected="(domainQuery.groupType || 'DEFAULT') === g.key"
                :title="g.desc"
                @click="selectDomainGroup(g.key)"
              >{{ g.label }}</button>
            </div>
            <div class="domain-sort-bar" aria-label="域名排序方式">
              <span class="domain-sort-label">排序</span>
              <button type="button" class="domain-sort-btn" :class="{ active: isDomainSortActive('sort') }" title="切换序号高低排序" @click="toggleDomainSort('sort')">{{ domainSortLabel('sort') }}</button>
              <button type="button" class="domain-sort-btn" :class="{ active: isDomainSortActive('price') }" title="切换月付价格高低排序" @click="toggleDomainSort('price')">{{ domainSortLabel('price') }}</button>
              <button type="button" class="domain-sort-btn" :class="{ active: isDomainSortActive('weight') }" title="切换权重高低排序" @click="toggleDomainSort('weight')">{{ domainSortLabel('weight') }}</button>
              <button type="button" class="domain-weight-help-btn" title="查看权重规则说明" @click="openWeightRuleDialog">
                <i class="el-icon-info" />
                <span>权重说明</span>
              </button>
            </div>
          </div>
          <div v-loading="domainLoading" class="domain-catalog-results">
          <div v-if="domainList.length" class="domain-catalog-grid" :class="'is-' + effectiveDomainCatalogMode">
            <div v-for="item in domainList" :key="item.id" class="domain-catalog-card" :class="{ 'is-disabled': Number(item.shared) !== 1 }">
              <div class="domain-card-main">
                <div>
                  <div class="domain-card-name">
                    <span class="domain-card-name-text">{{ item.domainName }}</span>
                    <el-popover
                      v-if="hasDomainWeight(item)"
                      placement="top"
                      width="320"
                      trigger="hover"
                      :open-delay="120"
                      popper-class="domain-weight-popover"
                    >
                      <div class="domain-weight-pop">
                        <div class="domain-weight-pop__head">
                          <span class="domain-weight-badge" :class="domainWeightBadgeClass(item.wxWeight)">
                            <span class="domain-weight-badge__label">权</span>
                            <span class="domain-weight-badge__num">{{ formatDomainWeight(item.wxWeight) }}</span>
                          </span>
                          <strong class="domain-weight-pop__title">{{ domainWeightMeta(item.wxWeight).title }}</strong>
                        </div>
                        <div v-if="domainWeightMeta(item.wxWeight).tags && domainWeightMeta(item.wxWeight).tags.length" class="domain-weight-pop__tags">
                          <span v-for="tg in domainWeightMeta(item.wxWeight).tags" :key="tg" class="domain-weight-rules__tag">{{ tg }}</span>
                        </div>
                        <p class="domain-weight-pop__desc">{{ domainWeightMeta(item.wxWeight).desc }}</p>
                        <p v-if="domainWeightMeta(item.wxWeight).negNote" class="domain-weight-pop__neg">{{ domainWeightMeta(item.wxWeight).negNote }}</p>
                        <div class="domain-weight-pop__foot">
                          <button type="button" class="domain-weight-pop__link" @click="openWeightRuleDialog">查看完整权重规则 →</button>
                        </div>
                      </div>
                      <span
                        slot="reference"
                        class="domain-weight-badge domain-weight-badge--ref"
                        :class="domainWeightBadgeClass(item.wxWeight)"
                        :title="domainWeightTitle(item.wxWeight)"
                        @click.stop="openWeightRuleDialog"
                      >
                        <span class="domain-weight-badge__label">权</span>
                        <span class="domain-weight-badge__num">{{ formatDomainWeight(item.wxWeight) }}</span>
                      </span>
                    </el-popover>
                  </div>
                  <div class="domain-card-meta">{{ item.groupName || '全部会员组' }}</div>
                </div>
                <span class="domain-chip" :class="domainStatusChipClass(item)">{{ domainStatusText(item) }}</span>
              </div>
              <div class="domain-list-details">
                <div class="domain-list-filing">
                  <span class="domain-chip" :class="domainToneChipClass(filingTagType(item))">{{ filingTagText(item) }}</span>
                  <div class="domain-list-field">
                    <span>{{ item.filingNumber ? '备案号' : '备案信息' }}</span>
                    <strong>{{ item.filingNumber || '—' }}</strong>
                  </div>
                </div>
                <div class="domain-list-field domain-list-price">
                  <span>月付价格</span>
                  <strong>{{ domainPriceText(item.monthlyPoints || item.basePoints) }}</strong>
                </div>
                <div class="domain-list-field domain-list-access">
                  <span>访问状态</span>
                  <div class="domain-access-chips">
                    <span class="domain-access-chip" :class="domainToneChipClass(blockStatusType(item.wxStatus))">微信 {{ blockStatusText(item.wxStatus) }}</span>
                    <span class="domain-access-chip" :class="domainToneChipClass(blockStatusType(item.qqStatus))">QQ {{ blockStatusText(item.qqStatus) }}</span>
                  </div>
                </div>
              </div>
              <div class="domain-filing-panel">
                <div class="domain-filing-item">
                  <span>域名类型</span>
                  <span class="domain-chip" :class="domainToneChipClass(filingTagType(item))">{{ filingTagText(item) }}</span>
                </div>
                <div class="domain-filing-item">
                  <span>备案信息</span>
                  <strong>{{ item.filingNumber || '—' }}</strong>
                </div>
                <div v-if="item.filingSubject" class="domain-filing-item">
                  <span>备案主体</span>
                  <strong>{{ item.filingSubject }}</strong>
                </div>
                <div v-if="item.filingCloudProvider" class="domain-filing-item">
                  <span>备案云厂商</span>
                  <strong>{{ item.filingCloudProvider }}</strong>
                </div>
                <div v-if="item.filingApprovalDate" class="domain-filing-item">
                  <span>备案审核日期</span>
                  <strong>{{ item.filingApprovalDate }}</strong>
                </div>
              </div>
              <div class="domain-price-grid">
                <div><span>月付</span><strong>{{ domainPriceText(item.monthlyPoints || item.basePoints) }}</strong></div>
                <div><span>季付</span><strong>{{ domainPriceText(item.quarterlyPoints) }}</strong></div>
                <div><span>半年</span><strong>{{ domainPriceText(item.semiannualPoints) }}</strong></div>
                <div><span>年付</span><strong>{{ domainPriceText(item.yearlyPoints) }}</strong></div>
              </div>
              <div class="domain-card-footer">
                <div class="domain-access-summary" :class="{ 'has-warning': hasDomainAccessWarning(item) }">
                  <i :class="hasDomainAccessWarning(item) ? 'el-icon-warning-outline' : 'el-icon-circle-check'" />
                  <span>{{ blockSummaryText(item) }}</span>
                </div>
                <el-button type="primary" icon="el-icon-plus" :disabled="Number(item.shared) !== 1" @click="createRecordForDomain(item)">新增解析</el-button>
              </div>
            </div>
          </div>
          <div v-else-if="!domainLoading" class="catalog-empty">
            <strong>{{ domainQuery.keyword ? '没有匹配的域名' : '暂无可用域名' }}</strong>
            <span v-if="domainQuery.keyword">换个关键词，或清空搜索条件。</span>
            <span v-else-if="domainQuery.groupType !== 'DEFAULT'">请切换到其他分组。</span>
            <span v-else>站点开放域名后，你就可以在这里创建解析。</span>
          </div>
          <pagination
            v-show="domainTotal > 0"
            :total="domainTotal"
            :page.sync="domainQuery.pageNum"
            :limit.sync="domainQuery.pageSize"
            :page-sizes="[10, 20, 30]"
            @pagination="loadDomains"
          />
          </div>
          <el-dialog
            title="域名权重规则说明"
            :visible.sync="weightRuleDialogVisible"
            width="660px"
            append-to-body
            custom-class="domain-weight-rule-dialog"
          >
            <div class="domain-weight-rules">
              <div class="domain-weight-rules__lead">域名右侧数字为平台基于实测经验整理的微信权重参考分级（非官方公开算法），用于直观区分备案识别、抗拦截能力与白名单层级。</div>
              <div class="domain-weight-rules__scroll">
                <div class="domain-weight-rules__section">
                  <div class="domain-weight-rules__sec-title">零权重（0 / -0）</div>
                  <div class="domain-weight-rules__cards">
                    <div v-for="r in domainWeightRuleList().filter(x => x.group === 'zero')" :key="r.code" class="domain-weight-rules__card">
                      <div class="domain-weight-rules__card-head">
                        <span class="domain-weight-badge" :class="domainWeightBadgeClass(r.code)">
                          <span class="domain-weight-badge__label">权</span>
                          <span class="domain-weight-badge__num">{{ r.code }}</span>
                        </span>
                        <span class="domain-weight-rules__title">{{ r.title }}</span>
                      </div>
                      <div v-if="r.tags && r.tags.length" class="domain-weight-rules__tags">
                        <span v-for="tg in r.tags" :key="tg" class="domain-weight-rules__tag">{{ tg }}</span>
                      </div>
                      <div class="domain-weight-rules__desc">{{ r.desc }}</div>
                    </div>
                  </div>
                </div>
                <div class="domain-weight-rules__section">
                  <div class="domain-weight-rules__sec-title">正向权重（1 – 9 级 · 微信无拦截，逐级递增）</div>
                  <div class="domain-weight-rules__cards">
                    <div v-for="r in domainWeightRuleList().filter(x => x.group === 'pos')" :key="r.code" class="domain-weight-rules__card">
                      <div class="domain-weight-rules__card-head">
                        <span class="domain-weight-badge" :class="domainWeightBadgeClass(r.code)">
                          <span class="domain-weight-badge__label">权</span>
                          <span class="domain-weight-badge__num">{{ r.code }}</span>
                        </span>
                        <span class="domain-weight-rules__title">{{ r.title }}</span>
                      </div>
                      <div v-if="r.tags && r.tags.length" class="domain-weight-rules__tags">
                        <span v-for="tg in r.tags" :key="tg" class="domain-weight-rules__tag">{{ tg }}</span>
                      </div>
                      <div class="domain-weight-rules__desc">{{ r.desc }}</div>
                    </div>
                  </div>
                </div>
                <div class="domain-weight-rules__neg">
                  <div class="domain-weight-rules__neg-title">负权重说明（-1 至 -9）</div>
                  <div class="domain-weight-rules__neg-desc">负号代表该域名当前已被微信拦截，数字绝对值表示其历史上曾达到的权重等级（如 -3 表示曾达 3 级权重）。通常历史权重越高、负值绝对值越大，后续解封难度越高。</div>
                </div>
              </div>
            </div>
          </el-dialog>
        </div>
      </el-tab-pane>

      <el-tab-pane lazy label="解析管理" name="records">
        <div class="toolbar-line">
          <div class="account-chip">
            <span class="account-label">账号</span>
            <span class="account-value">{{ currentAccount }}</span>
          </div>
          <div class="toolbar-actions">
            <el-button type="primary" icon="el-icon-plus" size="small" @click="openRecordCreate">创建解析</el-button>
            <el-button icon="el-icon-refresh" size="mini" @click="getRecords">刷新</el-button>
          </div>
        </div>
        <div v-if="recordNoticeHtml" ref="recordNotice" class="notice-html" v-html="recordNoticeHtml"></div>
        <el-table v-loading="recordLoading" :data="recordList">
          <el-table-column label="解析ID" prop="id" width="80" align="center" />
          <el-table-column label="完整域名" prop="fqdn" min-width="210" show-overflow-tooltip>
            <template slot-scope="scope">
              <button v-if="scope.row.fqdn" type="button" class="domain-open-link" @click.stop="openDomain(scope.row.fqdn)">
                <span>{{ scope.row.fqdn }}</span>
                <i class="el-icon-top-right" />
              </button>
              <span v-else>-</span>
            </template>
          </el-table-column>
          <el-table-column label="类型" prop="recordType" width="80" align="center" />
          <el-table-column label="解析值" prop="recordValue" :formatter="pagesValue" min-width="180" show-overflow-tooltip />
          <el-table-column label="状态" prop="status" width="130" align="center">
            <template slot-scope="scope">
              <div class="record-status-cell">
                <el-tag :type="optionType(statusOptions, scope.row.status)">{{ optionLabel(statusOptions, scope.row.status) }}</el-tag>
                <button
                  v-if="isRecordPaused(scope.row) && scope.row.pauseReason"
                  type="button"
                  class="pause-reason-button"
                  @click.stop="openPauseReason(scope.row)"
                >查看原因</button>
              </div>
            </template>
          </el-table-column>
          <el-table-column label="同步" prop="syncStatus" width="120" align="center">
            <template slot-scope="scope">
              <div class="record-status-cell">
                <span>{{ formatSyncStatus(scope.row.syncStatus) }}</span>
                <button
                  v-if="hasSyncError(scope.row)"
                  type="button"
                  class="pause-reason-button sync-error-button"
                  @click.stop="openSyncError(scope.row)"
                >查看原因</button>
              </div>
            </template>
          </el-table-column>
          <el-table-column label="到期时间" prop="expireTime" width="110" align="center">
            <template slot-scope="scope"><span :title="parseTime(scope.row.expireTime)">{{ parseTime(scope.row.expireTime, '{y}-{m}-{d}') }}</span></template>
          </el-table-column>
          <el-table-column label="操作" fixed="right" align="center" width="176" class-name="small-padding fixed-width">
            <template slot-scope="scope">
              <el-button size="mini" type="text" icon="el-icon-edit" @click="openRecordEdit(scope.row)">修改</el-button>
              <el-button size="mini" type="text" icon="el-icon-time" @click="openRenew(scope.row)">续费</el-button>
              <el-button class="is-danger-link" size="mini" type="text" icon="el-icon-delete" @click="deleteRecord(scope.row)">删除</el-button>
            </template>
          </el-table-column>
        </el-table>
        <pagination v-show="recordTotal > 0" :total="recordTotal" :page.sync="recordQuery.pageNum" :limit.sync="recordQuery.pageSize" @pagination="getRecords" />
      </el-tab-pane>

      <el-tab-pane lazy label="购买积分" name="recharge">
        <div class="storefront-head">
          <div>
            <div class="storefront-title-row">
              <div class="storefront-title">选择套餐</div>
              <div v-if="isAdmin" class="custom-points-switch">
                <span>自定义购买</span>
                <el-switch
                  v-model="customPointsEnabled"
                  active-value="1"
                  inactive-value="0"
                  :loading="customPointsSaving"
                  @change="saveCustomPointsSwitch"
                />
              </div>
            </div>
          </div>
          <div class="storefront-balance">
            <span>当前余额</span>
            <strong>{{ formatPoints(account.balance) }}</strong>
          </div>
        </div>
        <div v-if="rechargeNoticeHtml" ref="rechargeNotice" class="notice-html" v-html="rechargeNoticeHtml"></div>
        <div class="package-grid" v-loading="paymentRedirecting" element-loading-text="正在创建订单并跳转支付">
          <article
            v-for="item in packageList"
            :key="item.id"
            class="package-card"
            :class="{ 'has-bonus': packageBonusPoints(item) > 0, 'is-test-package': isPaymentTestPackage(item) }"
          >
            <span class="package-icon"><i class="el-icon-coin" /></span>
            <span class="package-name">{{ packageDisplayName(item) }}</span>
            <span class="package-credit">
              <strong v-if="!isPaymentTestPackage(item)">
                <small>实际到账</small>{{ formatPoints(item.points) }}<small>积分</small>
              </strong>
              <strong v-else class="package-test-result">{{ pointDeltaText(item) }}</strong>
              <span v-if="isPaymentTestPackage(item)" class="package-test-note">测试项，不增加积分余额</span>
              <span v-else-if="packageBonusPoints(item) > 0" class="package-included-value">
                平台补贴 {{ formatPoints(packageBonusPoints(item)) }} 积分
              </span>
            </span>
            <span class="package-amount"><small>支付金额</small><strong>¥{{ formatAmount(item.amount) }}</strong></span>
            <span class="package-pay-actions">
              <button v-if="isPaymentMethodEnabled('alipay')" type="button" aria-label="使用支付宝购买" class="pay-method-btn pay-method-alipay" :disabled="paymentRedirecting" @click.stop="buyPackage(item, 'alipay')">支付宝</button>
              <button v-if="isPaymentMethodEnabled('wxpay')" type="button" aria-label="使用微信支付购买" class="pay-method-btn pay-method-wxpay" :disabled="paymentRedirecting" @click.stop="buyPackage(item, 'wxpay')">微信支付</button>
              <button v-if="isPaymentMethodEnabled('qqpay')" type="button" aria-label="使用QQ钱包购买" class="pay-method-btn pay-method-qqpay" :disabled="paymentRedirecting" @click.stop="buyPackage(item, 'qqpay')">QQ钱包</button>
              <span v-if="!hasEnabledGatewayPayments" class="package-pay-disabled">暂无可用支付</span>
            </span>
          </article>

          <article v-if="canUseCustomPoints" class="package-card custom-package-card">
            <span class="package-icon"><i class="el-icon-magic-stick" /></span>
            <span class="package-name">自定义积分</span>
            <el-input-number v-model="customPurchase.points" :min="1" :max="100000" :precision="2" controls-position="right" class="custom-points-input" />
            <span class="package-amount"><small>支付金额</small><strong>¥{{ formatAmount(customPurchase.points || 0) }}</strong></span>
            <span class="package-pay-actions">
              <button v-if="isPaymentMethodEnabled('alipay')" type="button" aria-label="使用支付宝购买" class="pay-method-btn pay-method-alipay" :disabled="paymentRedirecting" @click.stop="buyCustomPoints('alipay')">支付宝</button>
              <button v-if="isPaymentMethodEnabled('wxpay')" type="button" aria-label="使用微信支付购买" class="pay-method-btn pay-method-wxpay" :disabled="paymentRedirecting" @click.stop="buyCustomPoints('wxpay')">微信支付</button>
              <button v-if="isPaymentMethodEnabled('qqpay')" type="button" aria-label="使用QQ钱包购买" class="pay-method-btn pay-method-qqpay" :disabled="paymentRedirecting" @click.stop="buyCustomPoints('qqpay')">QQ钱包</button>
              <span v-if="!hasEnabledGatewayPayments" class="package-pay-disabled">暂无可用支付</span>
            </span>
          </article>
        </div>
      </el-tab-pane>

      <el-tab-pane lazy v-if="exchangeCenterEnabled" label="兑换积分" name="rewards">
        <rainyun-reward-center @balance-changed="getBalance" />
      </el-tab-pane>

      <el-tab-pane lazy v-if="false && !isRestrictedRole" label="静态托管" name="pages">
        <whiteyun-pages v-if="activeTab === 'pages'" :mobile="isMobileViewport" @balance-changed="getBalance" />
      </el-tab-pane>


      <el-tab-pane lazy v-if="!isRestrictedRole" label="使用记录" name="ledger">
        <el-table v-loading="ledgerLoading" :data="ledgerList">
          <el-table-column label="流水号" prop="ledgerNo" min-width="170" show-overflow-tooltip />
          <el-table-column label="业务类型" prop="bizType" width="130">
            <template slot-scope="scope">{{ formatBizType(scope.row.bizType) }}</template>
          </el-table-column>
          <el-table-column label="方向" prop="direction" width="90" align="center">
            <template slot-scope="scope"><el-tag :type="optionType(directionOptions, scope.row.direction)">{{ optionLabel(directionOptions, scope.row.direction) }}</el-tag></template>
          </el-table-column>
          <el-table-column label="变动积分" prop="changePoints" width="120"><template slot-scope="scope">{{ formatPoints(scope.row.changePoints) }}</template></el-table-column>
          <el-table-column label="变动后" prop="balanceAfter" width="120"><template slot-scope="scope">{{ formatPoints(scope.row.balanceAfter) }}</template></el-table-column>
          <el-table-column label="说明" prop="description" min-width="200" show-overflow-tooltip />
          <el-table-column label="时间" prop="createTime" width="170" align="center"><template slot-scope="scope">{{ parseTime(scope.row.createTime) }}</template></el-table-column>
        </el-table>
        <pagination v-show="ledgerTotal > 0" :total="ledgerTotal" :page.sync="ledgerQuery.pageNum" :limit.sync="ledgerQuery.pageSize" @pagination="getLedger" />
      </el-tab-pane>

      <el-tab-pane lazy label="消息通知" name="message">
        <el-table v-loading="messageLoading" :data="messageList">
          <el-table-column label="标题" prop="msgTitle" min-width="180" show-overflow-tooltip />
          <el-table-column label="类型" prop="msgType" width="100" />
          <el-table-column label="状态" prop="readStatus" width="90" align="center">
            <template slot-scope="scope"><el-tag :type="scope.row.readStatus === 1 ? 'success' : 'warning'">{{ scope.row.readStatus === 1 ? '已读' : '未读' }}</el-tag></template>
          </el-table-column>
          <el-table-column label="内容" prop="msgContent" min-width="240" show-overflow-tooltip />
          <el-table-column label="时间" prop="createTime" width="170" align="center"><template slot-scope="scope">{{ parseTime(scope.row.createTime) }}</template></el-table-column>
          <el-table-column label="操作" width="90" align="center"><template slot-scope="scope"><el-button v-if="scope.row.readStatus !== 1" type="text" size="mini" @click="readMessage(scope.row)">已读</el-button></template></el-table-column>
        </el-table>
      </el-tab-pane>
    </el-tabs>

    <el-dialog :title="recordTitle" :visible.sync="recordOpen" width="660px" append-to-body>
      <el-alert
        v-if="showEditRecordCostPrompt"
        :title="editRecordCostAlertTitle"
        :type="editRecordCostNeedMore > 0 ? 'error' : 'warning'"
        show-icon
        :closable="false"
        class="record-edit-cost-alert"
      />
      <div v-if="showEditRecordQuickPay" class="record-edit-quick-pay">
        <span>{{ editRecordQuickPayText }}</span>
        <div v-if="canUseCustomPoints && hasEnabledGatewayPayments" class="record-edit-quick-pay-actions">
          <button v-if="isPaymentMethodEnabled('alipay')" type="button" class="record-edit-pay-btn" @click="quickBuyForEditCost('alipay')">
            <span class="pay-method-dot pay-method-alipay"><span class="pay-letter">支</span></span>
            <span>支付宝</span>
          </button>
          <button v-if="isPaymentMethodEnabled('wxpay')" type="button" class="record-edit-pay-btn" @click="quickBuyForEditCost('wxpay')">
            <span class="pay-method-dot pay-method-wxpay"><svg-icon icon-class="wechat" /></span>
            <span>微信</span>
          </button>
          <button v-if="isPaymentMethodEnabled('qqpay')" type="button" class="record-edit-pay-btn" @click="quickBuyForEditCost('qqpay')">
            <span class="pay-method-dot pay-method-qqpay"><span class="pay-letter">Q</span></span>
            <span>QQ钱包</span>
          </button>
        </div>
      </div>
      <el-form ref="recordForm" :model="recordForm" :rules="recordRules" label-width="110px">
        <el-row :gutter="16">
          <el-col :span="12">
            <el-form-item label="主域名" prop="domainId">
              <el-select
                v-model="recordForm.domainId"
                filterable
                remote
                reserve-keyword
                :remote-method="searchRecordDomains"
                :loading="recordDomainLoading"
                loading-text="正在加载域名…"
                no-match-text="没有匹配的可解析域名"
                no-data-text="暂无可解析域名"
                placeholder="输入域名搜索"
                style="width:100%"
                :disabled="recordMode === 'edit'"
                @visible-change="handleRecordDomainVisible"
                @change="loadPlans"
              >
                <el-option-group v-for="group in domainGroups" :key="group.label" :label="group.label">
                  <el-option
                    v-for="item in group.options"
                    :key="item.id"
                    :label="domainOptionLabel(item)"
                    :value="item.id"
                    :disabled="domainOptionDisabled(item)"
                  />
                </el-option-group>
              </el-select>
            </el-form-item>
          </el-col>
          <el-col v-if="recordForm.domainId" :span="12">
            <el-form-item label="解析有效期" :prop="recordMode === 'create' ? 'planId' : ''">
              <template v-if="recordMode === 'create'">
                <el-select v-model="recordForm.planId" class="cycle-select" placeholder="请选择解析有效期" style="width:100%" @change="handlePlanChange">
                  <el-option v-for="item in planList" :key="planValue(item)" :label="cycleLabel(item, false)" :value="planValue(item)" />
                </el-select>
                <div v-if="selectedPlan" class="plan-price-line">
                  <span>{{ formatPoints(selectedPlan.soldPoints) }} 积分 / {{ selectedPlan.days }} 天</span><span>余额 {{ formatPoints(account.balance) }} 积分</span>
                </div>
              </template>
              <template v-else>
                <el-input :value="recordEditExpireText" disabled />
                <div class="field-tip">修改解析不会改变有效期；如需延长有效期，请在解析列表点击续费。</div>
              </template>
            </el-form-item>
          </el-col>
          <el-col v-if="recordMode === 'create' && recordForm.domainId && canUseCustomPoints && !pagesMode" :span="24">
            <el-form-item label="支付方式">
              <el-radio-group v-model="recordForm.paymentType" class="pay-type-group">
                <el-radio-button label="balance">余额支付</el-radio-button>
                <el-radio-button v-if="isPaymentMethodEnabled('alipay')" label="alipay"><span class="pay-option"><span class="pay-method-dot pay-method-alipay"><span class="pay-letter">支</span></span>支付宝</span></el-radio-button>
                <el-radio-button v-if="isPaymentMethodEnabled('wxpay')" label="wxpay"><span class="pay-option"><span class="pay-method-dot pay-method-wxpay"><svg-icon icon-class="wechat" /></span>微信</span></el-radio-button>
                <el-radio-button v-if="isPaymentMethodEnabled('qqpay')" label="qqpay">QQ钱包</el-radio-button>
              </el-radio-group>
              <div v-if="!hasEnabledGatewayPayments" class="field-tip">当前未启用第三方支付，只能使用余额支付。</div>
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="解析前缀" prop="hostRecord">
              <el-input v-model="recordForm.hostRecord" :disabled="recordMode === 'edit'" placeholder="只填写主域名前面的前缀" />
              <div class="field-tip">提交后系统会自动拼接完整域名，请勿填写主域名本身。</div>
            </el-form-item>
          </el-col>
          <el-col v-if="false && pagesEligible" :span="24">
            <el-form-item label="解析方式" class="wyp-method">
              <el-radio-group v-model="pagesMode" :disabled="pagesLoading">
                <el-radio :label="false">自有解析</el-radio>
                <el-radio :label="true" :disabled="!pagesCatalog.enabled">白云 Pages</el-radio>
              </el-radio-group>
              <div v-if="wasHosted && !pagesMode" class="field-tip">切换后停止公开访问。已发布文件长期保留，仍计入账号的 100 MB 空间。</div>
            </el-form-item>
          </el-col>
          <el-col v-if="!pagesMode" :span="12">
            <el-form-item label="记录类型" prop="recordType">
              <el-select v-model="recordForm.recordType" style="width:100%">
                <el-option v-for="item in recordTypeList" :key="item.typeCode || item.recordType" :label="item.typeCode || item.recordType" :value="item.typeCode || item.recordType" />
              </el-select>
            </el-form-item>
          </el-col>
          <el-col :span="12"><el-form-item label="TTL"><el-input-number v-model="recordForm.ttl" :min="60" controls-position="right" style="width:100%" /></el-form-item></el-col>
          <el-col v-if="!pagesMode" :span="24">
            <div class="record-type-help">
              <div class="record-type-help-title">{{ selectedRecordTypeTitle }}</div>
              <div class="record-type-help-text">{{ selectedRecordTypeRemark }}</div>
            </div>
          </el-col>
          <el-col v-if="pagesMode" :span="24">
            <el-form-item label="解析值" class="wyp-consent">
              <el-checkbox v-model="pagesConsent">确认使用白云 Pages 公开测试</el-checkbox>
              <div class="field-tip">{{ recordForm.domainId ? pagesRegion + '节点 · ' : '' }}CDN 加速 · HTTPS。保存后到「静态托管」发布网站。请勿上传隐私或密钥。</div>
            </el-form-item>
          </el-col>
          <el-col v-else :span="24">
            <el-form-item label="解析值" prop="recordValue">
              <el-input v-model="recordForm.recordValue" />
              <div class="field-tip">{{ recordValueTip }}</div>
            </el-form-item>
          </el-col>
        </el-row>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" :loading="recordSubmitting" :disabled="recordSubmitting" @click="submitRecord">确 定</el-button>
        <el-button @click="recordOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="续费解析" :visible.sync="renewOpen" width="520px" append-to-body>
      <el-form ref="renewForm" :model="renewForm" :rules="renewRules" label-width="100px">
        <el-form-item label="完整域名"><el-input v-model="renewForm.fqdn" disabled /></el-form-item>
        <el-form-item label="解析有效期" prop="planId">
          <el-select v-model="renewForm.planId" style="width:100%">
            <el-option v-for="item in renewPlanList" :key="planValue(item)" :label="cycleLabel(item, true)" :value="planValue(item)" />
          </el-select>
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitRenew">确 定</el-button>
        <el-button @click="renewOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog title="暂停说明" :visible.sync="pauseReasonOpen" width="min(620px, calc(100vw - 24px))" append-to-body>
      <div v-loading="pauseEvidenceLoading" style="white-space: pre-line; overflow-wrap: anywhere">{{ pauseEvidenceError || pauseEvidence.pauseReason || pauseReasonDetail.pauseReason }}</div>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="pauseReasonOpen = false">关 闭</el-button>
      </div>
    </el-dialog>

    <el-dialog title="DNS同步失败" :visible.sync="syncErrorOpen" width="560px" append-to-body>
      <div class="pause-reason-dialog">
        <div class="pause-reason-domain">{{ syncErrorDetail.fqdn || '-' }}</div>
        <div class="pause-reason-body">{{ syncErrorDetail.syncError || '暂无同步错误详情' }}</div>
      </div>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="syncErrorOpen = false">关 闭</el-button>
      </div>
    </el-dialog>

    <el-dialog
      :title="activeNotice.noticeTitle || '平台公告'"
      :visible.sync="noticeReadOpen"
      width="640px"
      append-to-body
      custom-class="dnsr1-notice-popup"
      :show-close="noticeReadMode !== 'backend'"
      :close-on-click-modal="noticeReadMode !== 'backend'"
      :close-on-press-escape="noticeReadMode !== 'backend'"
    >
      <div class="announcement-popup-meta">
        <el-tag v-if="Number(activeNotice.topFlag) === 1" size="mini" type="danger">置顶</el-tag>
        <el-tag v-if="noticeReadMode === 'backend'" size="mini" type="warning">后台弹窗</el-tag>
        <span>{{ parseTime(activeNotice.publishTime || activeNotice.updateTime || activeNotice.createTime) }}</span>
      </div>
      <div class="announcement-popup-content" v-html="activeNotice.noticeContent || '暂无内容'"></div>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="confirmNoticeRead">{{ noticeReadMode === 'backend' ? '我已知晓' : '关 闭' }}</el-button>
      </div>
    </el-dialog>

    <el-dialog
      title="欢迎使用本平台"
      :visible.sync="newUserGuideOpen"
      width="560px"
      append-to-body
      :close-on-click-modal="false"
      custom-class="dnsr1-new-user-guide"
      @closed="handleNewUserGuideClosed"
    >
      <div class="new-user-guide">
        <div v-if="false && exchangeCenterEnabled" class="guide-section guide-section-reward">
          <div class="guide-title"><i class="el-icon-present" />先免费领取积分</div>
          <p>进入“兑换积分”完成可用任务，领取兑换码并兑换为平台积分。积分到账后，就能用于创建和续费域名解析。</p>
        </div>
        <div class="guide-section">
          <div class="guide-title"><i class="el-icon-s-grid" />解析域名入口</div>
          <p>进入控制台的“域名列表”，选择可解析主域名后点击“新增解析”；也可以在“解析管理”里点击“创建解析”。</p>
        </div>
        <div class="guide-section">
          <div class="guide-title"><i class="el-icon-connection" />站点解析方式</div>
          <p>选择主域名和有效期，只填写主域名前面的解析前缀。A 记录填写服务器 IPv4 地址，CNAME 记录填写目标域名，提交后系统会自动拼接完整域名。</p>
        </div>
      </div>
      <div slot="footer" class="dialog-footer guide-footer">
        <el-button type="text" @click="neverShowNewUserGuide">不再提示</el-button>
        <div class="guide-primary-actions">
          <el-button v-if="false && exchangeCenterEnabled" plain icon="el-icon-present" @click="goGuideRewards">先去领积分</el-button>
          <el-button type="primary" icon="el-icon-plus" @click="goGuideDomains">去新增解析</el-button>
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import ConsoleShortcuts from '@/components/ConsoleShortcuts'
import { isFeatureEnabled } from '@/utils/featureFlags'
import { dismissExchangeSpotlight, dismissNewUserGuide, getUserContext, latestUserRealname, listUserMessage, queryUserRealname, readUserMessage, startUserRealname } from '@/api/dnsr1/userTenant'
import { listUserPackages, createPaymentOrder } from '@/api/dnsr1/payment'
import { getPointBalance, listUserPointLedger } from '@/api/dnsr1/points'
import {
  listAvailableDomain,
  listActiveDomainPlan,
  listRecordType,
  listUserDnsRecord,
  addUserDnsRecord,
  updateUserDnsRecord,
  renewUserDnsRecord,
  delUserDnsRecord
} from '@/api/dnsr1/domain'
import { getUserPauseEvidence, listUserRiskTask, pollUserRiskModel, queueUserRiskTask } from '@/api/dnsr1/risk'
import { getUserSystemConfig, saveSystemConfig } from '@/api/dnsr1/systemConfig'
import { getPopupNotice, listUserNotice, markNoticeRead } from '@/api/system/notice'
import { optionLabel, optionType, recordStatusOptions, riskLevelOptions, ledgerDirectionOptions, blockStatusOptions, filingTypeOptions } from '../components/options'
import { formatAmount, formatBizType, formatPoints, sanitizeLegacyText } from '@/utils/dnsr1Format'
import { markIntentionalNavigation } from '@/utils/request'
import QRCode from 'qrcode'
import RainyunRewardCenter from './components/RainyunRewardCenter.vue'
import '@/assets/styles/whiteyun-pages.css'
import { pagesRecordMixin } from '@/api/dnsr1/pages'
import DomainRegistration from '../components/DomainRegistration.vue'
import WhiteyunPages from './components/WhiteyunPages.vue'

export default {
  name: 'Dnsr1UserCenter',
  mixins: [pagesRecordMixin],
  components: { ConsoleShortcuts, RainyunRewardCenter, WhiteyunPages, DomainRegistration },
  data() {
    return {
      activeTab: 'records',
      context: {},
      account: {},
      domainList: [],
      domainLoading: false,
      domainTotal: 0,
      domainQuery: { pageNum: 1, pageSize: 10, keyword: '', groupType: 'DEFAULT', sortBy: 'SORT_DESC' },
      weightRuleDialogVisible: false,
      recordDomainOptions: [],
      recordDomainLoading: false,
      recordDomainRequestId: 0,
      domainCatalogMode: 'card',
      domainCatalogTouched: false,
      isMobileViewport: false,
      planList: [],
      renewPlanList: [],
      recordTypeList: [],
      packageList: [],
      recordList: [],
      ledgerList: [],
      messageList: [],
      userNoticeList: [],
      noticeListExpanded: false,
      activeNotice: {},
      noticeReadMode: 'manual',
      newUserGuideOpen: false,
      newUserGuideChecked: false,
      newUserGuidePreviewMode: false,
      guidePreviewEnabled: false,
      guideContextReady: false,
      guideConfigReady: false,
      exchangeSpotlightVisible: true,
      exchangeSpotlightCloseOpen: false,
      exchangeSpotlightSaving: false,
      riskTaskList: [],
      tabDataRequests: {},
      centerReady: false,
      realnameError: '',
      realnameResult: {},
      realnameQrDataUrl: '',
      realnameForm: { realName: '', idCard: '' },
      userConfig: {},
      customPointsEnabled: '0',
      customPointsSaving: false,
      customPurchase: { points: 100 },
      paymentMethodOptions: [
        { value: 'alipay', label: '支付宝' },
        { value: 'wxpay', label: '微信支付' },
        { value: 'qqpay', label: 'QQ钱包' }
      ],
      paymentRedirecting: false,
      riskSelfForm: { sourceType: 'AUTO', targetUrl: '', contentSnapshot: '', screenshotUrl: '' },
      realnameSubmitting: false,
      realnameQuerying: false,
      realnameTimer: null,
      realnameRequestId: 0,
      realnameInactive: false,
      riskSubmitting: false,
      riskDescriptionOpen: false,
      riskDescriptionDetail: {},
      recordLoading: true,
      recordRequestId: 0,
      ledgerLoading: true,
      messageLoading: true,
      noticeLoading: true,
      noticeReadOpen: false,
      riskLoading: true,
      recordTotal: 0,
      ledgerTotal: 0,
      recordQuery: { pageNum: 1, pageSize: 10 },
      ledgerQuery: { pageNum: 1, pageSize: 10 },
      statusOptions: recordStatusOptions,
      riskOptions: riskLevelOptions,
      directionOptions: ledgerDirectionOptions,
      recordOpen: false,
      renewOpen: false,
      pauseReasonOpen: false,
      pauseEvidenceLoading: false,
      pauseEvidenceError: '',
      pauseEvidence: {},
      syncErrorOpen: false,
      recordSubmitting: false,
      recordMode: 'create',
      recordTitle: '创建解析',
      recordForm: {},
      recordOriginalForm: {},
      renewForm: {},
      pauseReasonDetail: {},
      syncErrorDetail: {},
      recordRules: {
        domainId: [{ required: true, message: '主域名不能为空', trigger: 'change' }],
        planId: [{
          validator: (rule, value, callback) => {
            if (this.recordMode === 'edit' || value) {
              callback()
              return
            }
            callback(new Error('有效期不能为空'))
          },
          trigger: 'change'
        }],
        hostRecord: [{ required: true, message: '解析前缀不能为空', trigger: 'blur' }],
        recordType: [{ required: true, message: '记录类型不能为空', trigger: 'change' }],
        recordValue: [{ required: true, message: '解析值不能为空', trigger: 'blur' }]
      },
      renewRules: {
        planId: [{ required: true, message: '续费有效期不能为空', trigger: 'change' }]
      },
      realnameRules: {
        realName: [{ required: true, message: '姓名不能为空', trigger: 'blur' }],
        idCard: [
          { required: true, message: '身份证号不能为空', trigger: 'blur' },
          { pattern: /^[0-9A-Za-z]{15,18}$/, message: '身份证号格式不正确', trigger: 'blur' }
        ]
      },
      riskSelfRules: {
        AUTO: { targetUrl: [{ required: true, message: 'URL不能为空', trigger: 'blur' }] },
        URL: { targetUrl: [{ required: true, message: 'URL不能为空', trigger: 'blur' }] },
        TEXT: { contentSnapshot: [{ required: true, message: '文本内容不能为空', trigger: 'blur' }] },
        IMAGE: { screenshotUrl: [{ required: true, message: '图片地址不能为空', trigger: 'blur' }] }
      },
      consoleActions: [
        { tab: 'domains', title: '选择域名', desc: '选择主域名并创建解析', icon: 'el-icon-s-grid' },
        { tab: 'records', title: '解析列表', desc: '创建、修改、续费解析', icon: 'el-icon-connection' },
        { tab: 'pages', title: '静态托管', desc: '管理静态测试页和发布状态', icon: 'el-icon-cloudy' },
        { tab: 'realname', title: '实名认证', desc: '发起或查询认证', icon: 'el-icon-user-solid' },
        { tab: 'rewards', title: '兑换积分', desc: '使用兑换码领取积分', icon: 'el-icon-present' },
        { tab: 'recharge', title: '购买积分', desc: '选择套餐并发起支付', icon: 'el-icon-wallet' },
        { tab: 'ledger', title: '使用记录', desc: '查看充值和消费流水', icon: 'el-icon-document' },
        { tab: 'message', title: '消息通知', desc: '查看平台提醒和公告', icon: 'el-icon-message' }
      ]
    }
  },
  computed: {
    currentAccount() {
      const profile = this.context.profile || {}
      return profile.userName || this.$store.getters.name || profile.nickName || this.$store.getters.nickName || '当前用户'
    },
    effectiveDomainCatalogMode() {
      return this.domainCatalogMode
    },
    realnameText() {
      const profile = this.context.profile || {}
      if (this.realnameResult.autoQuery && !this.isRealnamePassed) return '认证中'
      return profile.realnameStatus === 1 ? '已实名' : profile.realnameStatus === 2 ? '已驳回' : '未实名'
    },
    isRealnamePassed() {
      const profile = this.context.profile || {}
      return profile.realnameStatus === 1
    },
    realnameConfig() {
      return this.context.realnameConfig || {}
    },
    realnameEnabled() {
      return Number(this.realnameConfig.enabled || 0) === 1 && this.realnameConfig.status === '0'
    },
    realnameProviderText() {
      const map = {
        MANUAL: '手动审核',
        ALIPAY: '幻影接口',
        HUANYING: '幻影接口',
        HUANYING_ALIPAY: '幻影接口',
        TENCENT: '腾讯云人脸核身',
        TENCENT_FACEID: '腾讯云人脸核身'
      }
      return map[this.realnameConfig.providerCode] || this.realnameConfig.providerCode || '-'
    },
    realnameStatusClass() {
      const status = Number((this.context.profile || {}).realnameStatus || this.realnameResult.status || 0)
      if (status === 1) return 'passed'
      if (status === 2) return 'rejected'
      return 'pending'
    },
    realnameStatusIcon() {
      if (this.realnameStatusClass === 'passed') return 'el-icon-success'
      if (this.realnameStatusClass === 'rejected') return 'el-icon-warning'
      return 'el-icon-user-solid'
    },
    realnameStatusHint() {
      if (this.realnameStatusClass === 'passed') return '当前账号已完成实名认证，可直接使用需要实名的解析服务。'
      if (this.realnameResult.autoQuery) return '完成核验后，系统会自动查询结果，关闭页面也不影响认证。'
      if (this.realnameStatusClass === 'rejected') return '认证未通过，请核对姓名和证件号码后重新提交。'
      if (!this.realnameEnabled) return '实名认证入口暂未开启，请留意平台后续通知。'
      return '提交姓名和证件号码后，根据所选接口完成身份核验。'
    },
    realnameRemarkText() {
      const remark = this.realnameConfig.remark || ''
      return remark.trim() || '全站部分域名暂未强制要求实名认证；如域名、会员组或平台策略要求实名，请先完成认证后再创建解析。'
    },
    realnameMaskedName() {
      return this.realnameResult.realNameMasked || (this.context.profile && this.context.profile.realNameMasked) || '-'
    },
    realnameMaskedId() {
      return this.realnameResult.idcardMasked || (this.context.profile && this.context.profile.idcardMasked) || '-'
    },
    realnameAuthUrl() {
      return this.realnameResult.authUrl || ''
    },
    isAlipayRealnameProvider() {
      return ['ALIPAY', 'HUANYING', 'HUANYING_ALIPAY'].indexOf(this.realnameConfig.providerCode) > -1
    },
    alipayCertifyUrl() {
      if (!this.realnameAuthUrl) return ''
      return 'alipays://platformapi/startapp?appId=20000067&url=' + encodeURIComponent(this.realnameAuthUrl)
    },
    realnameActionTitle() {
      return this.isAlipayRealnameProvider ? '支付宝端内认证' : '继续完成认证'
    },
    realnameAlertType() {
      const status = Number(this.realnameResult.status)
      if (status === 1) return 'success'
      if (status === 2) return 'error'
      return 'info'
    },
    selectedPlan() {
      return this.planList.find(item => this.planValue(item) === String(this.recordForm.planId))
    },
    recordEditExpireText() {
      const text = this.parseTime(this.recordForm && this.recordForm.expireTime)
      return text || '未设置到期时间'
    },
    selectedDomain() {
      return this.recordDomainOptions.concat(this.domainList).find(item => String(item.id) === String(this.recordForm.domainId))
    },
    domainGroups() {
      const shared = []
      const disabled = []
      ;(this.recordDomainOptions || []).forEach(item => {
        if (Number(item.shared) === 1) {
          shared.push(item)
        } else {
          disabled.push(item)
        }
      })
      const groups = []
      if (shared.length) groups.push({ label: '可解析域名', options: shared })
      if (disabled.length) groups.push({ label: '暂停共享解析', options: disabled })
      return groups
    },
    selectedRecordType() {
      return (this.recordTypeList || []).find(item => String(item.typeCode || item.recordType) === String(this.recordForm.recordType))
    },
    selectedRecordTypeTitle() {
      const type = this.recordForm.recordType || 'A'
      return type + ' 记录怎么填'
    },
    selectedRecordTypeRemark() {
      const row = this.selectedRecordType || {}
      if (row.remark) return row.remark
      const fallback = {
        A: '把域名指向一个 IPv4 地址。解析值填写 IP，例如 1.2.3.4。',
        CNAME: '把域名指向另一个域名。解析值填写目标域名。',
        AAAA: '把域名指向一个 IPv6 地址。解析值填写 IPv6 地址，例如 2400:3200::1。'
      }
      return fallback[this.recordForm.recordType] || '请选择解析类型后填写对应解析值。'
    },
    recordValueTip() {
      const type = String(this.recordForm.recordType || 'A').toUpperCase()
      if (type === 'CNAME') {
        return '填要跳转到的目标域名'
      }
      if (type === 'AAAA') {
        return '填 IPv6 地址，例如 2400:3200::1'
      }
      return '填服务器 IP 地址，例如 1.2.3.4'
    },
    needMorePoints() {
      if (!this.selectedPlan) return 0
      const cost = Number(this.selectedPlan.soldPoints || 0)
      const balance = Number(this.account.balance || 0)
      return Math.max(0, Math.ceil(Math.round((cost - balance) * 10000) / 100) / 100)
    },
    editRecordCost() {
      return this.positivePointConfig(this.userConfig['points.editRecordCost'])
    },
    showEditRecordCostPrompt() {
      return this.recordMode === 'edit' && this.editRecordCost > 0
    },
    editRecordCostNeedMore() {
      if (!this.showEditRecordCostPrompt) return 0
      const balance = Number(this.account.balance || 0)
      return Math.max(0, Math.ceil(Math.round((this.editRecordCost - balance) * 10000) / 100) / 100)
    },
    editRecordCostAlertTitle() {
      const cost = this.formatPoints(this.editRecordCost)
      const balance = this.formatPoints(this.account.balance)
      if (this.editRecordCostNeedMore > 0) {
        return '修改解析内容将消耗 ' + cost + ' 积分，当前余额 ' + balance + ' 积分，请先购买积分'
      }
      return '修改解析内容将消耗 ' + cost + ' 积分，当前余额 ' + balance + ' 积分'
    },
    showEditRecordQuickPay() {
      return this.recordMode === 'edit' && this.editRecordCostNeedMore > 0
    },
    editRecordQuickPayText() {
      const need = this.formatPoints(this.editRecordCostNeedMore)
      if (!this.hasEnabledGatewayPayments) {
        return '余额不足，当前暂无可用第三方支付方式，请联系管理员或等待支付恢复。'
      }
      return this.canUseCustomPoints
        ? '余额不足，可使用' + this.enabledGatewayPaymentText + '快捷支付补齐 ' + need + ' 积分后再提交。'
        : '余额不足，请先到积分商城购买积分后再提交。'
    },
    isAdmin() {
      const roles = this.$store.getters.roles || []
      const permissions = this.$store.getters.permissions || []
      return roles.indexOf('admin') !== -1 || permissions.indexOf('*:*:*') !== -1
    },
    isRestrictedRole() {
      const roles = this.$store.getters.roles || []
      return Array.isArray(roles) && roles.indexOf('restricted') !== -1
    },
    restrictedAllowedTabs() {
      return ['dashboard', 'domains', 'records', 'realname', 'recharge', 'rewards', 'message']
    },
    visibleConsoleActions() {
      return this.consoleActions.filter(item => {
        if (['pages', 'registration', 'risk'].includes(item.tab)) return false
        if (item.tab === 'rewards' && !this.exchangeCenterEnabled) return false
        return !this.isRestrictedRole || this.restrictedAllowedTabs.indexOf(item.tab) > -1
      })
    },
    displayedUserNotices() {
      return this.noticeListExpanded ? this.userNoticeList : this.userNoticeList.slice(0, 3)
    },
    canUseCustomPoints() {
      return this.customPointsEnabled === '1'
    },
    enabledPaymentMethods() {
      return this.normalizePaymentMethods(this.userConfig['epay.enabledMethods'])
    },
    enabledGatewayPaymentOptions() {
      return this.paymentMethodOptions.filter(item => this.enabledPaymentMethods.indexOf(item.value) !== -1)
    },
    hasEnabledGatewayPayments() {
      return this.enabledGatewayPaymentOptions.length > 0
    },
    enabledGatewayPaymentText() {
      return this.enabledGatewayPaymentOptions.map(item => item.label).join('、') || '第三方支付'
    },
    recordNoticeHtml() {
      return this.normalizeNoticeHtml(this.userConfig['record.manageNotice'], 'dnsr1-record-notice')
    },
    rechargeNoticeHtml() {
      return this.normalizeNoticeHtml(this.userConfig['payment.notice'], 'dnsr1-payment-notice')
    },
    isLocalUserAi() {
      return this.userConfig['ai.enabled'] === '1' && this.userConfig['ai.provider'] === 'LOCAL'
    },
    currentRiskSelfRules() {
      if (!this.isLocalUserAi) {
        return this.riskSelfRules.URL
      }
      return this.riskSelfRules[this.riskSelfForm.sourceType] || this.riskSelfRules.URL
    },
    newUserGuideEnabled() {
      return this.userConfig['site.newUserGuideEnabled'] !== '0'
    },
    exchangeCenterEnabled() {
      return !this.isAdmin && !(this.$store.getters.permissions || []).includes('dnsr1:exchange:code:add')
    },
    shouldShowExchangeSpotlight() {
      if (!isFeatureEnabled('rainyunRewards')) return false
      const profile = this.context.profile || {}
      return this.activeTab === 'dashboard' &&
        this.exchangeCenterEnabled &&
        this.exchangeSpotlightVisible &&
        Number(profile.exchangeSpotlightDismissed || 0) !== 1
    },
    shouldShowNewUserGuide() {
      const profile = this.context.profile || {}
      return this.newUserGuideEnabled && Number(profile.newUserGuideDismissed || 0) !== 1
    }
  },
  created() {
    this.syncActiveTabFromRoute()
    this.bootstrap()
  },
  mounted() {
    this.syncDomainViewport()
    window.addEventListener('resize', this.syncDomainViewport)
    document.addEventListener('visibilitychange', this.resumeRealname)
  },
  activated() {
    if (!this.realnameInactive) return
    this.realnameInactive = false
    this.resumeRealname()
  },
  deactivated() {
    this.realnameInactive = true
    this.stopRealnameTimer()
  },
  beforeDestroy() {
    this.realnameInactive = true
    this.stopRealnameTimer()
    document.removeEventListener('visibilitychange', this.resumeRealname)
    window.removeEventListener('resize', this.syncDomainViewport)
  },
  watch: {
    activeTab(tab) {
      this.stopRealnameTimer()
      if (this.centerReady) this.loadTabData(tab)
    },
    '$route.fullPath'() {
      this.syncActiveTabFromRoute()
    },
    realnameAuthUrl() {
      this.refreshRealnameQr()
    },
    recordNoticeHtml() {
      this.$nextTick(() => this.runNoticeScripts('recordNotice'))
    },
    rechargeNoticeHtml() {
      this.$nextTick(() => this.runNoticeScripts('rechargeNotice'))
    }
  },
  methods: {
    optionLabel,
    optionType,
    formatAmount,
    formatBizType,
    formatPoints,
    sanitizeLegacyText,
    positivePointConfig(value) {
      const points = Number(value || 0)
      return Number.isFinite(points) && points > 0 ? Math.round(points) : 0
    },
    normalizedRecordEditValue(value, upper) {
      const text = value === undefined || value === null ? '' : String(value).trim()
      return upper ? text.toUpperCase() : text
    },
    recordEditWillCharge() {
      if (this.recordMode !== 'edit' || !this.recordOriginalForm || !this.recordOriginalForm.id) return false
      const original = this.recordOriginalForm
      return this.normalizedRecordEditValue(original.recordType, true) !== this.normalizedRecordEditValue(this.recordForm.recordType, true) ||
        this.normalizedRecordEditValue(original.recordValue, false) !== this.normalizedRecordEditValue(this.recordForm.recordValue, false) ||
        Number(original.ttl || 600) !== Number(this.recordForm.ttl || 600)
    },
    normalizeNoticeHtml(value, className) {
      let html = String(value || '').trim()
      if (!html) return ''
      if (html.indexOf('.' + className + '{') === 0) {
        const strongIndex = html.indexOf('<strong')
        const divIndex = html.indexOf('<div')
        const start = divIndex > -1 ? divIndex : strongIndex
        html = start > -1 ? html.slice(start) : ''
      }
      if (!html) return ''
      return html.indexOf(className) > -1 ? html : `<div class="${className}">${html}</div>`
    },
    clearRiskSelfValidation() {
      this.$nextTick(() => {
        if (this.$refs.riskSelfForm) {
          this.$refs.riskSelfForm.clearValidate()
        }
      })
    },
    formatSyncStatus(value) {
      const map = { LOCAL_ONLY: '本地保存', PENDING: '待同步', QUEUED: '队列中', RUNNING: '同步中', SYNCED: '已完成', FAILED: '同步失败', SKIPPED: '未启用' }
      return map[value] || value
    },
    hasSyncError(row) {
      return String(row && row.syncStatus) === 'FAILED' && !!(row && row.syncError)
    },
    openSyncError(row) {
      this.syncErrorDetail = {
        fqdn: row && row.fqdn,
        syncError: row && row.syncError
      }
      this.syncErrorOpen = true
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
    isRecordPaused(row) {
      return Number(row && row.status) === 1
    },
    openPauseReason(row) {
      this.pauseReasonDetail = {
        fqdn: row && row.fqdn,
        pauseReason: row && row.pauseReason
      }
      this.pauseEvidence = {}
      this.pauseEvidenceError = ''
      this.pauseReasonOpen = true
      if (!isFeatureEnabled('riskControl')) return
      if (!row || !row.id) return
      this.pauseEvidenceLoading = true
      getUserPauseEvidence(row.id).then(response => {
        this.pauseEvidence = (response && response.data) || {}
      }).catch(error => {
        this.pauseEvidenceError = (error && error.msg) || '请稍后重试，暂停原因仍可正常查看。'
      }).finally(() => {
        this.pauseEvidenceLoading = false
      })
    },
    syncActiveTabFromRoute() {
      const { tab: legacyTab, grant, help } = this.$route.query
      if (isFeatureEnabled('pagesHosting') && legacyTab === 'api' && !this.isRestrictedRole) {
        this.$router.replace({ path: '/account/profile', query: { tab: 'api', section: 'cli', grant, help } }).catch(() => {})
        return
      }
      const tab = this.$route.meta.service || this.$route.query.tab
      const tabs = this.isRestrictedRole
        ? this.restrictedAllowedTabs
        : ['dashboard', 'domains', 'records', 'registration', 'pages', 'realname', 'recharge', 'rewards', 'ledger', 'message']
      const fallback = 'dashboard'
      this.activeTab = !['pages', 'registration', 'risk'].includes(tab) && tabs.indexOf(tab) > -1 ? tab : fallback
    },
    tabPath(tab) {
      const map = {
        dashboard: '/account/console',
        domains: '/account/records/domains',
        records: '/account/records/list',
        registration: '/account/registration/search',
        pages: '/account/pages/sites',
        realname: '/account/realname',
        recharge: '/account/points',
        rewards: '/account/rewards',
        ledger: '/account/ledger',
        message: '/account/notifications'
      }
      return map[tab] || this.$route.path
    },
    refreshRealnameQr() {
      const content = this.alipayCertifyUrl || this.realnameAuthUrl
      if (!content) {
        this.realnameQrDataUrl = ''
        return
      }
      QRCode.toDataURL(content, {
        width: 168,
        margin: 1,
        color: { dark: '#172033', light: '#ffffff' }
      }).then(url => {
        this.realnameQrDataUrl = url
      }).catch(() => {
        this.realnameQrDataUrl = ''
      })
    },
    isMobileClient() {
      return /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent) || window.innerWidth <= 768
    },
    openAlipayCertify() {
      const url = this.alipayCertifyUrl || this.realnameAuthUrl
      if (!url) return
      if (this.alipayCertifyUrl) {
        markIntentionalNavigation()
        window.location.href = this.alipayCertifyUrl
        return
      }
      this.openAuthUrl()
    },
    openAuthUrl() {
      if (!this.realnameAuthUrl) return
      const win = window.open(this.realnameAuthUrl, '_blank')
      if (win) {
        win.opener = null
      }
    },
    syncDomainViewport() {
      const mobile = window.innerWidth <= 768
      this.isMobileViewport = mobile
      if (!this.domainCatalogTouched) {
        this.domainCatalogMode = mobile ? 'list' : 'card'
      }
    },
    setDomainCatalogMode(mode) {
      this.domainCatalogTouched = true
      this.domainCatalogMode = mode === 'card' ? 'card' : 'list'
    },
    domainPriceText(value) {
      if (value === undefined || value === null || value === '') return '-'
      return this.formatPoints(value) + ' 积分'
    },
    domainStatusText(item) {
      if (Number(item.shared) !== 1) return '暂停共享'
      return Number(item.status) === 0 ? '可解析' : '已停用'
    },
    domainStatusType(item) {
      if (Number(item.shared) !== 1) return 'warning'
      return Number(item.status) === 0 ? 'success' : 'info'
    },
    domainStatusChipClass(item) {
      return this.domainToneChipClass(this.domainStatusType(item))
    },
    domainToneChipClass(type) {
      const normalized = ['success', 'warning', 'danger', 'info'].indexOf(type) !== -1 ? type : 'info'
      return 'domain-chip--' + normalized
    },
    filingTagText(item) {
      return (item && item.filingTypeName) || optionLabel(filingTypeOptions, item && item.filingType) || '未标备案'
    },
    filingTagType(item) {
      return optionType(filingTypeOptions, item && item.filingType) || 'info'
    },
    blockStatusText(value) {
      return optionLabel(blockStatusOptions, value) || '未设置'
    },
    blockStatusType(value) {
      return optionType(blockStatusOptions, value) || 'info'
    },
    blockSummaryText(item) {
      return '微信' + this.blockStatusText(item && item.wxStatus) + ' / QQ' + this.blockStatusText(item && item.qqStatus)
    },
    hasDomainAccessWarning(item) {
      return Number(item && item.wxStatus || 0) !== 0 || Number(item && item.qqStatus || 0) !== 0
    },
    domainRemarkText(item) {
      return sanitizeLegacyText(item && item.remark)
    },
    domainGroupOptions() {
      return [
        { key: 'DEFAULT', label: '默认分组', desc: '显示全部域名' },
        { key: 'BLOCKED', label: '拦截分组', desc: '筛选全部微信拦截域名' },
        { key: 'WEIGHT', label: '权重分组', desc: '筛选全部微信未拦截域名' }
      ]
    },
    domainWeightRuleList() {
      return [
        { code: '0', group: 'zero', title: '无权重（当前未拦截）', tags: ['微信无拦截', '可能按未备案对待'], desc: '暂无权重积累，目前微信内可正常打开，但系统可能仍按未备案域名处理，抗拦截能力较弱。' },
        { code: '-0', group: 'zero', title: '无权重（当前已拦截）', tags: ['微信已拦截', '原因不明'], desc: '原本无权重积累，但当前已触发微信拦截（具体原因不明），可能被识别为未备案域名。' },
        { code: '1', group: 'pos', title: '基础备案识别', tags: ['微信无拦截', '已识别备案'], desc: '已被微信识别为备案域名，日常正常点击不易误触拦截，适合常规合规访问。' },
        { code: '2', group: 'pos', title: '少量正规微信流量', tags: ['微信无拦截', '约 100–1000 独立微信'], desc: '已识别备案，并积累过约 100–1,000 个不同微信号的正规业务访问，稳定性高于 1 级。' },
        { code: '3', group: 'pos', title: '大量正规微信流量', tags: ['微信无拦截', '约 1000–9999 独立微信', '概率二级不死'], desc: '积累过约 1,000–9,999 个不同微信号的正规业务访问，开始有概率出现「二级不死」（单个子域名异常时不牵连其他二级域名）。' },
        { code: '4', group: 'pos', title: '稳定二级不死', tags: ['微信无拦截', '稳定二级不死', '概率目录级拦截'], desc: '稳定具备二级不死特性，且触发风控时有概率仅拦截到指定目录或参数路径，不影响整域。' },
        { code: '5', group: 'pos', title: '概率进入微信白名单', tags: ['微信无拦截', '稳定目录级拦截', '概率微信白名单'], desc: '稳定具备二级不死与仅拦截指定目录/参数特性，并开始有概率进入微信白名单。' },
        { code: '6', group: 'pos', title: '微信白名单', tags: ['微信无拦截', '微信白名单', '一定二级不死'], desc: '稳定处于微信白名单中。注：二级不死不一定是白名单，但白名单一定具备二级不死特性。' },
        { code: '7', group: 'pos', title: '腾讯安全白名单（概率）', tags: ['备案 1 年+', '子域更耐磨', '概率 tix.qq.com 白名单'], desc: '在微信白名单基础上，通常拥有 1 年以上备案年限与一定传播热力，子域名更耐磨损，概率出现腾讯漏洞中心 tix.qq.com 白名单标识（例如子比主题官网、刀客源码网）。' },
        { code: '8', group: 'pos', title: '知名高热力白名单', tags: ['备案 2 年+', '稳定 tix.qq.com 白名单', '大量热力'], desc: '通常拥有 2 年以上备案年限与大量传播热力，子域名更耐磨损，稳定出现在 tix.qq.com 白名单标识中（例如知名站点、站长工具等）。' },
        { code: '9', group: 'pos', title: '顶级超大规模站点', tags: ['大陆/海外分区策略', '极难封主域', '超大热力量级'], desc: '通常备案年限更久或属国际超大型站点，微信拦截区分中国大陆区与海外区（同域在不同地区结果可能不同）；主域名极难被封（需微信安全高级决策），子域名极难受影响，稳定在 tix.qq.com 标识白名单（例如淘宝、京东、抖音、拼多多及海外超大型站点等）。' }
      ]
    },
    hasDomainWeight(item) {
      return item != null && item.wxWeight != null && String(item.wxWeight).trim() !== ''
    },
    formatDomainWeight(value) {
      return value == null ? '' : String(value).trim()
    },
    domainWeightBadgeClass(value) {
      const s = this.formatDomainWeight(value)
      if (s === '-0') return 'is-neg-zero'
      if (s === '0') return 'is-zero'
      if (s.indexOf('-') === 0) {
        const n = Math.abs(parseInt(s, 10) || 0)
        return n >= 4 ? 'is-neg-heavy' : 'is-neg'
      }
      const p = parseInt(s, 10) || 0
      if (p >= 7) return 'is-pos-gold'
      if (p >= 5) return 'is-pos-purple'
      if (p >= 3) return 'is-pos-green'
      return 'is-pos-blue'
    },
    domainWeightMeta(value) {
      const s = this.formatDomainWeight(value)
      const rules = this.domainWeightRuleList()
      const neg = s.indexOf('-') === 0 && s !== '-0'
      const lookup = neg ? s.slice(1) : s
      const found = rules.find(r => r.code === lookup) || null
      if (s === '-0') {
        return { code: s, title: '权重 -0 · 无权重（当前已拦截）', tags: found ? found.tags : [], desc: found ? found.desc : '', negNote: '负权重说明：-0 表示原本无权重但当前已被拦截，可能被识别为未备案域名。' }
      }
      if (neg) {
        return {
          code: s,
          title: '权重 ' + s + ' · 历史 ' + lookup + ' 级（当前拦截）',
          tags: ['当前已拦截', '历史 ' + lookup + ' 级权重'],
          desc: found ? ('曾达 ' + lookup + ' 级权重（' + found.title + '）：' + found.desc) : '该域名曾经具备历史权重。',
          negNote: '负权重说明：负号代表当前已被拦截，历史权重越高（负值绝对值越大），后续解封难度越高。'
        }
      }
      return {
        code: s,
        title: '权重 ' + s + (found ? ' · ' + found.title : ''),
        tags: found ? found.tags : [],
        desc: found ? found.desc : '当前域名权重等级。',
        negNote: ''
      }
    },
    domainWeightTitle(value) {
      const m = this.domainWeightMeta(value)
      return m.title + '：' + m.desc + (m.negNote ? ' ' + m.negNote : '')
    },
    openWeightRuleDialog() {
      this.weightRuleDialogVisible = true
    },
    selectDomainGroup(groupKey) {
      if (this.domainQuery.groupType === groupKey) return
      this.$set(this.domainQuery, 'groupType', groupKey)
      this.$set(this.domainQuery, 'sortBy', groupKey === 'WEIGHT' ? 'WEIGHT_ASC' : groupKey === 'BLOCKED' ? 'WEIGHT_DESC' : 'SORT_DESC')
      this.domainQuery.pageNum = 1
      this.loadDomains()
    },
    toggleDomainSort(kind) {
      const cur = this.domainQuery.sortBy || 'SORT_DESC'
      let next = 'SORT_DESC'
      if (kind === 'sort') next = cur === 'SORT_DESC' ? 'SORT_ASC' : 'SORT_DESC'
      else if (kind === 'price') next = cur === 'PRICE_ASC' ? 'PRICE_DESC' : 'PRICE_ASC'
      else if (kind === 'weight') next = cur === 'WEIGHT_DESC' ? 'WEIGHT_ASC' : 'WEIGHT_DESC'
      this.$set(this.domainQuery, 'sortBy', next)
      this.domainQuery.pageNum = 1
      this.loadDomains()
    },
    domainSortLabel(kind) {
      const cur = this.domainQuery.sortBy || 'SORT_DESC'
      if (kind === 'sort') return cur === 'SORT_ASC' ? '序号 低→高' : cur === 'SORT_DESC' ? '序号 高→低' : '序号排序'
      if (kind === 'price') return cur === 'PRICE_DESC' ? '价格 高→低' : cur === 'PRICE_ASC' ? '价格 低→高' : '价格排序'
      if (kind === 'weight') return cur === 'WEIGHT_ASC' ? '权重 低→高' : cur === 'WEIGHT_DESC' ? '权重 高→低' : '权重排序'
      return ''
    },
    isDomainSortActive(kind) {
      const cur = this.domainQuery.sortBy || 'SORT_DESC'
      if (kind === 'sort') return cur === 'SORT_DESC' || cur === 'SORT_ASC'
      if (kind === 'price') return cur === 'PRICE_ASC' || cur === 'PRICE_DESC'
      if (kind === 'weight') return cur === 'WEIGHT_DESC' || cur === 'WEIGHT_ASC'
      return false
    },
    loadDomains() {
      this.domainLoading = true
      return listAvailableDomain(this.domainQuery).then(response => {
        this.domainList = response.rows || response.data || []
        this.domainTotal = Number(response.total || this.domainList.length || 0)
      }).finally(() => {
        this.domainLoading = false
      })
    },
    handleDomainSearch() {
      this.domainQuery.pageNum = 1
      this.loadDomains()
    },
    searchRecordDomains(keyword) {
      const requestId = ++this.recordDomainRequestId
      this.recordDomainLoading = true
      return listAvailableDomain({ pageNum: 1, pageSize: 500, keyword: String(keyword || '').trim() }).then(response => {
        if (requestId === this.recordDomainRequestId) {
          this.recordDomainOptions = response.rows || response.data || []
        }
      }).finally(() => {
        if (requestId === this.recordDomainRequestId) this.recordDomainLoading = false
      })
    },
    handleRecordDomainVisible(visible) {
      if (visible && !this.recordDomainLoading) this.searchRecordDomains('')
    },
    createRecordForDomain(item) {
      if (!item || Number(item.shared) !== 1) {
        this.$modal.msgWarning('该域名已关闭共享解析权限，暂不能创建解析')
        return
      }
      this.openRecordCreate(item)
    },
    cycleLabel(item, renew) {
      const days = Number(item && item.days || 0)
      const names = { 30: '1个月', 90: '3个月', 180: '半年', 365: '1年' }
      const name = names[days] || (days + '天')
      const points = renew ? (item.renewalPoints || item.soldPoints) : item.soldPoints
      return name + ' / ' + this.formatPoints(points) + '积分'
    },
    planValue(item) {
      return item && item.id !== undefined && item.id !== null ? String(item.id) : ''
    },
    normalizePlanList(list) {
      const fixedDays = [30, 90, 180, 365]
      const byDays = {}
      ;(list || []).forEach(item => {
        const days = Number(item && item.days || 0)
        if (fixedDays.indexOf(days) === -1 || byDays[days]) return
        byDays[days] = Object.assign({}, item, { id: this.planValue(item) })
      })
      return fixedDays.map(days => byDays[days]).filter(Boolean)
    },
    handlePlanChange(value) {
      this.$set(this.recordForm, 'planId', value)
      this.$nextTick(() => {
        if (this.$refs.recordForm) {
          this.$refs.recordForm.clearValidate('planId')
        }
      })
    },
    goConsoleTab(tab) {
      if (this.isRestrictedRole && this.restrictedAllowedTabs.indexOf(tab) === -1) {
        tab = 'records'
      }
      if (tab === 'rewards' && !this.exchangeCenterEnabled) {
        tab = 'dashboard'
      }
      this.activeTab = tab
      this.$router.push({ path: this.tabPath(tab), query: { tab }})
    },
    temporarilyDismissExchangeSpotlight() {
      this.exchangeSpotlightCloseOpen = false
      this.exchangeSpotlightVisible = false
    },
    permanentlyDismissExchangeSpotlight() {
      if (!isFeatureEnabled('rainyunRewards')) return
      if (this.exchangeSpotlightSaving) return
      this.exchangeSpotlightSaving = true
      dismissExchangeSpotlight().then(() => {
        if (!this.context.profile) {
          this.$set(this.context, 'profile', {})
        }
        this.$set(this.context.profile, 'exchangeSpotlightDismissed', 1)
        this.exchangeSpotlightCloseOpen = false
        this.exchangeSpotlightVisible = false
        this.$modal.msgSuccess('已永久关闭免费领积分提示')
      }).finally(() => {
        this.exchangeSpotlightSaving = false
      })
    },
    pointDeltaText(item) {
      const points = Number(item.points || 0)
      if (!this.isPaymentTestPackage(item)) {
        return this.formatPoints(points) + ' 积分'
      }
      if (points > 0) {
        return '实际增加 ' + this.formatPoints(points) + ' 积分'
      }
      if (points < 0) {
        return '实际扣减 ' + this.formatPoints(Math.abs(points)) + ' 积分'
      }
      return '仅测试支付链路'
    },
    compactAmount(value) {
      const amount = Number(value || 0)
      if (!Number.isFinite(amount)) return '0'
      return Number.isInteger(amount) ? String(amount) : amount.toFixed(2).replace(/0+$/, '').replace(/\.$/, '')
    },
    packageDisplayName(item) {
      if (!item) return '积分'
      if (this.isPaymentTestPackage(item)) return '支付测试'
      return this.compactAmount(item.amount) + '积分'
    },
    isPaymentTestPackage(item) {
      return !!item && (item.packageType === 'PAYMENT_TEST' || Number(item.points || 0) <= 0)
    },
    packageBonusPoints(item) {
      if (!item || this.isPaymentTestPackage(item)) return 0
      const points = Number(item.points || 0)
      const amount = Number(item.amount || 0)
      const difference = points - amount
      if (!Number.isFinite(difference) || difference <= 0) return 0
      return Math.round(difference * 100) / 100
    },
    bootstrap() {
      this.centerReady = true
      this.getRecords()
      this.refreshContext().catch(() => {})
      this.loadUserConfig().catch(() => {})
      this.getPopupNotice()
      this.loadTabData(this.activeTab)
      this.getBalance().catch(() => {})
    },
    loadTabData(tab) {
      const loaders = {
        dashboard: () => this.getUserNotices(),
        domains: () => this.loadDomains(),
        recharge: () => listUserPackages().then(response => { this.packageList = response.rows || response.data || [] }),
        ledger: () => this.isRestrictedRole ? Promise.resolve() : this.getLedger(),
        message: () => this.getMessages()
      }
      if (tab === 'realname') {
        this.getLatestRealname().catch(() => {})
        return
      }
      if (!loaders[tab] || this.tabDataRequests[tab]) return
      // Keep one request per tab; a failed load can be retried on the next visit.
      this.$set(this.tabDataRequests, tab, true)
      Promise.resolve().then(loaders[tab]).catch(() => {
        this.$delete(this.tabDataRequests, tab)
      })
    },
    loadRecordTypes() {
      if (this.recordTypeList.length) return
      listRecordType().then(response => {
        this.recordTypeList = (response.rows || response.data || []).filter(item => ['A', 'CNAME', 'AAAA'].indexOf(item.typeCode || item.recordType) > -1)
      }).catch(() => {})
    },
    refreshContext() {
      return getUserContext().then(response => {
        this.context = response.data || {}
        this.guideContextReady = true
        this.maybeShowNewUserGuide()
      })
    },
    stopRealnameTimer() {
      clearTimeout(this.realnameTimer)
      this.realnameTimer = null
      this.realnameRequestId++
    },
    resumeRealname() {
      if (document.hidden) {
        this.stopRealnameTimer()
      } else if (this.activeTab === 'realname' && !this.realnameInactive) {
        this.getLatestRealname().catch(() => {})
      }
    },
    scheduleRealname() {
      this.stopRealnameTimer()
      if (this.activeTab !== 'realname' || this.realnameInactive || document.hidden ||
          !this.realnameResult.autoQuery || this.isRealnamePassed) return
      this.realnameTimer = setTimeout(() => this.getLatestRealname().catch(() => {}), 5000)
    },
    applyRealnameResult(result) {
      const current = this.realnameResult
      const sameRequest = result.verifyId && result.verifyId === current.verifyId
      const authUrl = Number(result.status) === 0 && sameRequest ? current.authUrl : ''
      this.realnameResult = { ...result, authUrl: result.authUrl || authUrl }
    },
    getLatestRealname() {
      if (this.realnameSubmitting || this.realnameQuerying || this.realnameInactive) return Promise.resolve()
      this.stopRealnameTimer()
      const requestId = this.realnameRequestId
      return latestUserRealname().then(response => {
        if (requestId !== this.realnameRequestId) return
        const result = response.data || {}
        this.applyRealnameResult(result)
        if ([1, 2].includes(Number(result.status))) {
          this.realnameError = ''
          return this.refreshContext()
        }
      }).finally(() => {
        if (requestId === this.realnameRequestId) this.scheduleRealname()
      })
    },
    getBalance() {
      return getPointBalance().then(response => { this.account = response.data || {} })
    },
    getRecords() {
      const requestId = ++this.recordRequestId
      this.recordLoading = true
      return listUserDnsRecord(this.recordQuery).then(response => {
        if (requestId === this.recordRequestId) {
          this.recordList = response.rows || []
          this.recordTotal = response.total || 0
        }
      }).catch(() => {}).finally(() => {
        if (requestId === this.recordRequestId) this.recordLoading = false
      })
    },
    getLedger() {
      this.ledgerLoading = true
      return listUserPointLedger(this.ledgerQuery).then(response => {
        this.ledgerList = response.rows || []
        this.ledgerTotal = response.total || 0
        this.ledgerLoading = false
      }).catch(() => { this.ledgerLoading = false })
    },
    getMessages() {
      this.messageLoading = true
      return listUserMessage({ pageNum: 1, pageSize: 20 }).then(response => {
        this.messageList = response.rows || []
        this.messageLoading = false
      }).catch(() => { this.messageLoading = false })
    },
    getUserNotices() {
      this.noticeLoading = true
      return listUserNotice({ pageNum: 1, pageSize: 200 }).then(response => {
        this.userNoticeList = response.rows || []
      }).catch(() => {
        this.userNoticeList = []
      }).finally(() => {
        this.noticeLoading = false
      })
    },
    getPopupNotice() {
      getPopupNotice().then(response => {
        const notice = response.data || {}
        if (notice.noticeId && this.shouldShowBackendPopup(notice)) {
          this.activeNotice = notice
          this.noticeReadMode = 'backend'
          this.noticeReadOpen = true
        }
      }).catch(() => {})
    },
    shouldShowBackendPopup(notice) {
      if (Number(notice.popupDailyFlag) !== 1) return true
      try {
        const key = 'dnsr1_backend_notice_popup_' + notice.noticeId
        return window.localStorage.getItem(key) !== this.todayKey()
      } catch (e) {
        return true
      }
    },
    rememberBackendPopup(notice) {
      if (!notice || !notice.noticeId || Number(notice.popupDailyFlag) !== 1) return
      try {
        window.localStorage.setItem('dnsr1_backend_notice_popup_' + notice.noticeId, this.todayKey())
      } catch (e) {}
    },
    todayKey() {
      const d = new Date()
      const month = String(d.getMonth() + 1).padStart(2, '0')
      const day = String(d.getDate()).padStart(2, '0')
      return d.getFullYear() + '-' + month + '-' + day
    },
    toggleAllNotices() {
      this.noticeListExpanded = !this.noticeListExpanded
    },
    openUserNotice(item) {
      if (!item || !item.noticeId) return
      this.activeNotice = item
      this.noticeReadMode = 'manual'
      this.noticeReadOpen = true
      this.markUserNoticeRead(item)
    },
    markUserNoticeRead(item) {
      if (!item || !item.noticeId || item.isRead) return
      markNoticeRead(item.noticeId).then(() => {
        const index = this.userNoticeList.findIndex(row => row.noticeId === item.noticeId)
        if (index > -1) {
          this.$set(this.userNoticeList, index, Object.assign({}, this.userNoticeList[index], { isRead: true }))
        }
      }).catch(() => {})
    },
    confirmNoticeRead() {
      const notice = this.activeNotice || {}
      const noticeId = notice.noticeId
      if (!noticeId) {
        this.noticeReadOpen = false
        return
      }
      this.rememberBackendPopup(notice)
      markNoticeRead(noticeId).then(() => {
        this.noticeReadOpen = false
        this.activeNotice = {}
        const index = this.userNoticeList.findIndex(row => row.noticeId === noticeId)
        if (index > -1) {
          this.$set(this.userNoticeList, index, Object.assign({}, this.userNoticeList[index], { isRead: true }))
        }
      }).catch(() => {
        this.noticeReadOpen = false
      })
    },
    getRiskTasks(showSuccess) {
      if (!isFeatureEnabled('riskControl')) return
      this.riskLoading = true
      return listUserRiskTask({ pageNum: 1, pageSize: 20 }).then(response => {
        this.riskTaskList = response.rows || []
        if (showSuccess) {
          this.$modal.msgSuccess('队列已刷新')
        }
      }).catch(() => {}).finally(() => {
        this.riskLoading = false
      })
    },
    refreshRiskTasks() {
      this.getRiskTasks(true)
    },
    loadUserConfig() {
      return getUserSystemConfig().then(response => {
        const data = response.data || {}
        if (!Object.prototype.hasOwnProperty.call(data, 'epay.enabledMethods')) {
          data['epay.enabledMethods'] = 'alipay,wxpay,qqpay'
        }
        this.userConfig = data
        this.customPointsEnabled = data['payment.customPointsEnabled'] === '1' ? '1' : '0'
        if (!this.exchangeCenterEnabled && this.activeTab === 'rewards') {
          this.activeTab = 'dashboard'
          this.$router.replace({ path: this.tabPath('dashboard'), query: { tab: 'dashboard' }})
        }
        this.ensureAvailableRecordPaymentType()
        this.guideConfigReady = true
        this.maybeShowNewUserGuide()
        this.$nextTick(() => this.runAllNoticeScripts())
      })
    },
    maybeShowNewUserGuide() {
      if (this.newUserGuideChecked || this.newUserGuideOpen || !this.guideContextReady || !this.guideConfigReady) return
      if (this.shouldShowNewUserGuide) {
        this.newUserGuideOpen = true
        this.newUserGuideChecked = true
      }
    },
    handleGuidePreviewSwitch(value) {
      if (value) {
        this.newUserGuidePreviewMode = true
        this.newUserGuideOpen = true
        return
      }
      if (this.newUserGuidePreviewMode) {
        this.newUserGuideOpen = false
      }
    },
    handleNewUserGuideClosed() {
      if (this.newUserGuidePreviewMode || this.guidePreviewEnabled) {
        this.newUserGuidePreviewMode = false
        this.guidePreviewEnabled = false
      }
    },
    closeNewUserGuide() {
      this.newUserGuideOpen = false
    },
    goGuideDomains() {
      this.newUserGuideOpen = false
      this.goConsoleTab('domains')
    },
    goGuideRewards() {
      this.newUserGuideOpen = false
      this.goConsoleTab('rewards')
    },
    neverShowNewUserGuide() {
      if (this.newUserGuidePreviewMode) {
        this.newUserGuideOpen = false
        return
      }
      dismissNewUserGuide().then(() => {
        this.newUserGuideOpen = false
        this.newUserGuideChecked = true
        if (this.context.profile) {
          this.$set(this.context.profile, 'newUserGuideDismissed', 1)
        }
        this.$modal.msgSuccess('已设置不再提示')
      })
    },
    submitRealname() {
      if (this.realnameSubmitting || this.realnameQuerying) return
      this.$refs.realnameForm.validate(valid => {
        if (!valid) return
        this.realnameError = ''
        this.stopRealnameTimer()
        this.realnameSubmitting = true
        startUserRealname(this.realnameForm).then(response => {
          this.realnameResult = response.data || {}
          this.realnameForm = { realName: '', idCard: '' }
          this.refreshRealnameQr()
          this.$modal.msgSuccess(this.realnameResult.message || '实名认证已发起')
          this.refreshContext().catch(() => {})
        }).catch(error => {
          this.realnameError = this.realnameRequestError(error, false)
        }).finally(() => {
          this.realnameSubmitting = false
          this.scheduleRealname()
        })
      })
    },
    queryRealname() {
      if (this.realnameQuerying || this.realnameSubmitting) return
      this.realnameError = ''
      this.stopRealnameTimer()
      this.realnameQuerying = true
      queryUserRealname({
        verifyId: this.realnameResult.verifyId,
        faceIdToken: this.realnameResult.faceIdToken
      }).then(response => {
        const result = response.data || {}
        this.applyRealnameResult(result)
        if (Number(this.realnameResult.status) === 1) {
          this.$modal.msgSuccess('实名认证已通过')
        } else if (Number(this.realnameResult.status) === 2) {
          this.$modal.msgWarning(this.realnameResult.message || '实名认证未通过')
        } else {
          this.$modal.msg(this.realnameResult.message || '认证处理中')
        }
        this.refreshContext().catch(() => {})
      }).catch(error => {
        this.realnameError = this.realnameRequestError(error, true)
      }).finally(() => {
        this.realnameQuerying = false
        this.scheduleRealname()
      })
    },
    realnameRequestError(error, querying) {
      const message = String((error && (error.message || error.msg)) || '')
      if (/timeout|超时|Network Error|50[234]/i.test(message)) {
        return querying
          ? '查询暂未完成，认证入口已保留。请在支付宝完成认证后，稍后再次查询，无需重新发起。'
          : '认证服务暂未响应，请稍后查询结果确认是否已受理，避免连续提交。'
      }
      return message || '认证服务暂时不可用，请稍后再试。'
    },
    saveCustomPointsSwitch(value) {
      const previous = value === '1' ? '0' : '1'
      this.customPointsSaving = true
      saveSystemConfig({ 'payment.customPointsEnabled': value }).then(() => {
        this.$modal.msgSuccess(value === '1' ? '已开启自定义购买积分' : '已关闭自定义购买积分')
      }).catch(() => {
        this.customPointsEnabled = previous
      }).finally(() => {
        this.customPointsSaving = false
      })
    },
    runAllNoticeScripts() {
      ;['recordNotice', 'rechargeNotice'].forEach(refName => this.runNoticeScripts(refName))
    },
    runNoticeScripts(refName) {
      const container = this.$refs[refName]
      if (!container) return
      const scripts = container.querySelectorAll('script')
      scripts.forEach(oldScript => {
        const script = document.createElement('script')
        Array.from(oldScript.attributes || []).forEach(attr => script.setAttribute(attr.name, attr.value))
        script.text = oldScript.text || oldScript.textContent || ''
        oldScript.parentNode.replaceChild(script, oldScript)
      })
    },
    loadPlans(domainId) {
      this.$set(this.recordForm, 'planId', undefined)
      if (!domainId) {
        this.planList = []
        return
      }
      const domain = this.selectedDomain
      if (domain && Number(domain.shared) !== 1) {
        this.planList = []
        this.$modal.msgWarning('该域名已关闭共享解析权限，暂不能创建解析；已有解析仍可续费')
        return
      }
      listActiveDomainPlan(domainId).then(response => {
        this.planList = this.normalizePlanList(response.rows || response.data || [])
        if (this.planList.length && !this.recordForm.planId) {
          const monthPlan = this.planList.find(item => Number(item.days || 0) === 30)
          this.handlePlanChange(this.planValue(monthPlan || this.planList[0]))
        }
      })
    },
    domainOptionLabel(item) {
      return Number(item.shared) === 1 ? item.domainName : item.domainName + '（暂停共享解析）'
    },
    domainOptionDisabled(item) {
      return Number(item.shared) !== 1
    },
    normalizePaymentMethods(value) {
      const allowed = ['alipay', 'wxpay', 'qqpay']
      if (value === undefined || value === null) {
        return []
      }
      const raw = Array.isArray(value) ? value : String(value || '').split(/[,，\s;；|]+/)
      const result = []
      raw.forEach(item => {
        const type = String(item || '').trim().toLowerCase()
        if (allowed.indexOf(type) !== -1 && result.indexOf(type) === -1) {
          result.push(type)
        }
      })
      return result
    },
    isPaymentMethodEnabled(paymentType) {
      return this.enabledPaymentMethods.indexOf(String(paymentType || '').toLowerCase()) !== -1
    },
    firstEnabledPaymentType() {
      return this.enabledPaymentMethods[0] || ''
    },
    paymentMethodName(paymentType) {
      const item = this.paymentMethodOptions.find(option => option.value === String(paymentType || '').toLowerCase())
      return item ? item.label : String(paymentType || '该支付方式')
    },
    ensureAvailableRecordPaymentType() {
      if (!this.recordForm || !this.recordForm.paymentType || this.recordForm.paymentType === 'balance') return
      if (!this.isPaymentMethodEnabled(this.recordForm.paymentType)) {
        this.$set(this.recordForm, 'paymentType', 'balance')
      }
    },
    guardPaymentMethod(paymentType) {
      const type = String(paymentType || '').toLowerCase()
      if (!this.hasEnabledGatewayPayments) {
        this.$modal.msgWarning('当前暂无可用第三方支付方式，请联系管理员')
        return false
      }
      if (!this.isPaymentMethodEnabled(type)) {
        this.$modal.msgWarning(this.paymentMethodName(type) + '暂未启用，请选择其他支付方式')
        return false
      }
      return true
    },
    openRecordCreate(domain) {
      this.loadRecordTypes()
      this.recordMode = 'create'
      this.recordTitle = '创建解析'
      this.recordOriginalForm = {}
      this.recordForm = {
        domainId: domain && domain.id ? domain.id : undefined,
        planId: undefined,
        hostRecord: '',
        recordType: 'A',
        recordLine: '默认',
        ttl: 600,
        recordValue: '',
        paymentType: 'balance'
      }
      this.ensureAvailableRecordPaymentType()
      this.planList = []
      this.recordOpen = true
      this.recordDomainOptions = domain && domain.id ? [domain] : []
      this.searchRecordDomains('')
      if (this.recordForm.domainId) {
        this.loadPlans(this.recordForm.domainId)
      }
      this.$nextTick(() => {
        if (this.$refs.recordForm) {
          this.$refs.recordForm.clearValidate()
        }
      })
    },
    openRecordEdit(row) {
      this.loadRecordTypes()
      this.recordMode = 'edit'
      this.recordTitle = '修改解析'
      this.recordOriginalForm = Object.assign({}, row)
      this.recordForm = Object.assign({}, row)
      this.recordDomainOptions = [{
        id: row.domainId,
        domainName: row.domainName || row.mainDomain || String(row.domainId || ''),
        shared: 1
      }]
      this.recordOpen = true
      this.$nextTick(() => {
        if (this.$refs.recordForm) {
          this.$refs.recordForm.clearValidate()
        }
      })
    },
    submitRecord() {
      if (this.recordSubmitting || this.pagesLoading) return
      this.$refs.recordForm.validate(valid => {
        if (!valid) return
        if (this.pagesMode || this.wasHosted) return this.savePagesTarget()
        this.recordForm.recordLine = '默认'
        if (this.recordMode === 'create' && this.recordForm.paymentType === 'balance' && this.needMorePoints > 0) {
          this.$modal.msgWarning('积分余额不足，请先购买积分')
          return
        }
        if (this.recordMode === 'edit' && this.editRecordCost > 0 && this.recordEditWillCharge() && this.editRecordCostNeedMore > 0) {
          this.$modal.msgWarning('修改解析需要消耗 ' + this.formatPoints(this.editRecordCost) + ' 积分，当前余额不足，可使用已启用的支付方式快捷补齐')
          return
        }
        if (this.recordMode === 'create' && this.recordForm.paymentType !== 'balance') {
          if (!this.guardPaymentMethod(this.recordForm.paymentType)) {
            return
          }
          this.quickBuyForSelectedPlan(this.recordForm.paymentType)
          return
        }
        this.recordSubmitting = true
        const request = this.recordMode === 'edit'
          ? updateUserDnsRecord(this.recordForm.id, this.recordForm)
          : addUserDnsRecord(this.recordForm)
        request.then(() => {
          this.$modal.msgSuccess('保存成功')
          this.recordOpen = false
          this.getRecords()
          this.getBalance()
          if (this.recordMode === 'create') {
            this.goConsoleTab('records')
          }
        }).finally(() => {
          this.recordSubmitting = false
        })
      })
    },
    openRenew(row) {
      this.renewForm = { id: row.id, fqdn: row.fqdn, planId: row.planId }
      listActiveDomainPlan(row.domainId).then(response => {
        this.renewPlanList = this.normalizePlanList(response.rows || response.data || [])
        this.renewForm.planId = this.planValue(this.renewPlanList.find(item => String(item.id) === String(row.planId)) || this.renewPlanList[0])
        this.renewOpen = true
      })
    },
    submitRenew() {
      this.$refs.renewForm.validate(valid => {
        if (!valid) return
        renewUserDnsRecord(this.renewForm.id, { planId: this.renewForm.planId }).then(() => {
          this.$modal.msgSuccess('续费成功')
          this.renewOpen = false
          this.getRecords()
          this.getBalance()
        })
      })
    },
    deleteRecord(row) {
      this.$modal.confirm('确认删除该解析吗？').then(() => delUserDnsRecord(row.id)).then(() => { this.$modal.msgSuccess('已删除，删除记录已完成'); this.getRecords() }).catch(() => {})
    },
    createRisk(row) {
      if (!isFeatureEnabled('riskControl')) return
      this.activeTab = 'risk'
      this.riskSelfForm = {
        sourceType: 'AUTO',
        targetUrl: row.fqdn && /^https?:\/\//i.test(row.fqdn) ? row.fqdn : 'http://' + row.fqdn,
        contentSnapshot: '',
        screenshotUrl: ''
      }
    },
    submitSelfCheck() {
      if (!isFeatureEnabled('riskControl')) return
      this.$refs.riskSelfForm.validate(valid => {
        if (!valid) return
        const sourceType = this.isLocalUserAi ? this.riskSelfForm.sourceType : 'URL'
        this.riskSubmitting = true
        queueUserRiskTask({
          targetUrl: sourceType === 'IMAGE' ? this.riskSelfForm.screenshotUrl : this.riskSelfForm.targetUrl,
          sourceType,
          contentSnapshot: this.riskSelfForm.contentSnapshot,
          screenshotUrl: this.riskSelfForm.screenshotUrl,
          runRuleEngine: 1,
          runModelDetection: 1,
          autoDispose: 0
        }).then(() => {
          this.$modal.msgSuccess('已加入检测队列，稍后刷新可查看结果')
          this.getRiskTasks()
          this.getRecords()
        }).finally(() => {
          this.riskSubmitting = false
        })
      })
    },
    riskDescriptionText(row) {
      if (!row) return ''
      const status = String(row.status || '').toUpperCase()
      const modelStatus = String(row.modelStatus || '').toUpperCase()
      if (status === 'PENDING' || status === 'SUBMITTED' || modelStatus === 'PENDING' || modelStatus === 'SUBMITTED') {
        return ''
      }
      return row.modelDescription || row.modelSummary || row.snapshotAiDescription || row.snapshotDescription || ''
    },
    shortRiskDescription(row) {
      const text = this.riskDescriptionText(row)
      if (!text) return '-'
      return text.length > 42 ? text.slice(0, 42) + '...' : text
    },
    openRiskDescription(row) {
      this.riskDescriptionDetail = row || {}
      this.riskDescriptionOpen = true
    },
    riskTaskStatusText(row) {
      const status = String((row && row.status) || '').toUpperCase()
      const modelStatus = String((row && row.modelStatus) || '').toUpperCase()
      if (modelStatus === 'PENDING' || (status === 'PENDING' && !modelStatus)) return '队列中'
      if (modelStatus === 'SUBMITTED') return '检测中'
      const map = {
        PENDING: '队列中',
        SUBMITTED: '检测中',
        SAFE: '正常',
        UNKNOWN: '未知',
        RISKY: '有风险',
        REVIEW: '待复核',
        FAILED: '失败',
        COMPLETED: '已完成'
      }
      return map[status] || status || '-'
    },
    riskTaskStatusType(row) {
      const status = String((row && row.status) || '').toUpperCase()
      if (status === 'SAFE' || status === 'COMPLETED') return 'success'
      if (status === 'UNKNOWN') return 'info'
      if (status === 'RISKY' || status === 'FAILED') return 'danger'
      if (status === 'REVIEW') return 'warning'
      return 'info'
    },
    riskModelStatusText(status) {
      const map = {
        PENDING: '排队中',
        SUBMITTED: '检测中',
        COMPLETED: '已完成',
        FAILED: '失败',
        DISABLED: '未启用'
      }
      const key = String(status || '').toUpperCase()
      return map[key] || key || '-'
    },
    pollRiskTask(row) {
      if (!isFeatureEnabled('riskControl')) return
      if (!row.modelTaskId) {
        this.getRiskTasks()
        this.$modal.msgSuccess('队列状态已刷新')
        return
      }
      pollUserRiskModel(row.id).then(() => {
        this.$modal.msgSuccess('检测结果已刷新')
        this.getRiskTasks()
        this.getRecords()
      })
    },
    buyPackage(item, paymentType) {
      this.submitPaymentOrder({ packageId: item.id, paymentType: paymentType || this.firstEnabledPaymentType() }, '充值订单已创建，正在跳转支付页面')
    },
    buyCustomPoints(paymentType) {
      if (!this.canUseCustomPoints) {
        this.$modal.msgWarning('自定义购买积分未开启')
        return
      }
      const points = Number(this.customPurchase.points || 0)
      if (!Number.isFinite(points) || points <= 0) {
        this.$modal.msgWarning('请填写购买积分')
        return
      }
      this.submitPaymentOrder({ points, paymentType: paymentType || this.firstEnabledPaymentType() }, '自定义积分订单已创建，正在跳转支付页面')
    },
    quickBuyForSelectedPlan(paymentType) {
      const need = this.needMorePoints
      if (need <= 0) return
      if (!this.canUseCustomPoints) {
        this.$modal.msgWarning('自定义购买积分未开启，请先到积分商城选择固定商品充值')
        return
      }
      this.submitPaymentOrder({ points: need, paymentType: paymentType || this.firstEnabledPaymentType() }, '已创建积分支付订单，正在跳转支付页面')
    },
    quickBuyForEditCost(paymentType) {
      const need = this.editRecordCostNeedMore
      if (need <= 0) return
      if (!this.canUseCustomPoints) {
        this.$modal.msgWarning('自定义购买积分未开启，请先到积分商城选择固定商品充值')
        return
      }
      this.submitPaymentOrder({ points: need, paymentType: paymentType || this.firstEnabledPaymentType() }, '已创建积分支付订单，正在跳转支付页面')
    },
    submitPaymentOrder(payload, successMessage) {
      if (this.paymentRedirecting) {
        return
      }
      const paymentType = String((payload && payload.paymentType) || this.firstEnabledPaymentType()).toLowerCase()
      if (!this.guardPaymentMethod(paymentType)) {
        return
      }
      this.paymentRedirecting = true
      createPaymentOrder({ ...payload, paymentType, device: this.paymentDevice() }).then(response => {
        const data = response.data || {}
        if (data.payUrl) {
          try {
            window.sessionStorage.setItem('dnsr1PendingPaymentOrder', JSON.stringify({
              orderNo: data.orderNo,
              payUrl: data.payUrl,
              createdAt: Date.now()
            }))
          } catch (e) {
            void e
          }
          markIntentionalNavigation()
          this.$modal.msgSuccess(successMessage || '订单已创建，正在跳转支付页面')
          window.location.assign(data.payUrl)
          return
        }
        this.paymentRedirecting = false
        this.$modal.msgError('订单已创建，但支付链接为空，请联系管理员检查支付配置')
      }).catch(() => {
        this.paymentRedirecting = false
      })
    },
    paymentDevice() {
      const ua = navigator.userAgent || ''
      return /MicroMessenger|QQ\/|MQQBrowser|iPhone|iPad|iPod|Android|Mobile/i.test(ua) ? 'mobile' : 'pc'
    },
    readMessage(row) {
      readUserMessage(row.id).then(() => {
        this.$modal.msgSuccess('已标记')
        this.getMessages()
      })
    }
  }
}
</script>

<style scoped>
.dnsr1-center .mb16 {
  margin-bottom: 14px;
}
.metric-card {
  min-height: 88px;
  border-radius: 6px;
  background: var(--brand-surface);
  border-color: var(--console-line);
  box-shadow: none;
  transition: transform .22s cubic-bezier(.2, .8, .2, 1), box-shadow .22s cubic-bezier(.2, .8, .2, 1), border-color .22s cubic-bezier(.2, .8, .2, 1);
}
.metric-card:hover {
  border-color: var(--console-line);
  box-shadow: none;
  transform: none;
}
.metric-card ::v-deep .el-card__body {
  padding: 14px 16px;
}
.metric-label {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.metric-value {
  margin-top: 6px;
  color: var(--brand-text);
  font-size: 22px;
  font-weight: 600;
  line-height: 1.2;
}
.metric-value.text {
  font-size: 17px;
}
.metric-value.muted {
  color: var(--brand-muted);
}
.toolbar-line {
  margin-bottom: 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}
.account-chip {
  display: inline-flex;
  align-items: center;
  max-width: 100%;
  min-height: 30px;
  padding: 0 11px;
  border-radius: 999px;
  background: var(--brand-surface);
  color: var(--brand-text);
  line-height: 30px;
  box-shadow: none;
}
.account-label {
  margin-right: 8px;
  color: var(--brand-muted);
  font-size: 12px;
}
.account-value {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  font-weight: 600;
}
.toolbar-actions {
  display: inline-flex;
  gap: 8px;
  flex-wrap: wrap;
}
.notice-html {
  margin: 0 0 14px;
}
.notice-html ::v-deep .dnsr1-record-notice,
.notice-html ::v-deep .dnsr1-payment-notice {
  padding: 12px 14px;
  border-radius: 6px;
  line-height: 1.7;
}
.notice-html ::v-deep .dnsr1-record-notice {
  border: 1px solid #f3d19e;
  background: #fdf6ec;
  color: #7a4b12;
}
.notice-html ::v-deep .dnsr1-payment-notice {
  border: 1px solid var(--console-line);
  background: var(--control-surface);
  color: var(--brand-text);
}
.notice-html ::v-deep .dnsr1-record-notice strong,
.notice-html ::v-deep .dnsr1-payment-notice strong {
  color: var(--brand-text);
}
.notice-html ::v-deep .dnsr1-record-notice a,
.notice-html ::v-deep .dnsr1-payment-notice a {
  color: var(--brand-text);
  font-weight: 600;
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

.record-status-cell {
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
}

.pause-reason-button {
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 1.35;
  cursor: pointer;
}

.pause-reason-button:hover {
  color: var(--brand-text);
}

.sync-error-button {
  color: #d94848;
}

.sync-error-button:hover {
  color: #b42318;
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
  border-radius: 6px;
  background: var(--control-surface);
  color: var(--brand-text);
  white-space: pre-wrap;
  word-break: break-word;
}
.new-user-guide {
  display: grid;
  gap: 14px;
}
.guide-section {
  border: 1px solid var(--console-line);
  border-radius: 6px;
  padding: 16px;
  background: var(--control-surface);
}
.guide-section-reward {
  border-color: var(--brand-border);
  background: var(--control-surface);
}
.guide-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-weight: 600;
  color: var(--brand-text);
  margin-bottom: 8px;
}
.guide-title i {
  color: var(--brand-text);
}
.guide-section p {
  margin: 0;
  color: var(--brand-muted);
  line-height: 1.7;
}
.guide-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.guide-primary-actions {
  display: flex;
  align-items: center;
  gap: 10px;
}
.storefront-head {
  min-height: 78px;
  margin-bottom: 16px;
  padding: 14px 16px;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 14px;
  border: 1px solid rgba(210, 219, 232, .9);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}
.storefront-kicker {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.storefront-title {
  color: var(--brand-text);
  font-size: 22px;
  font-weight: 600;
  line-height: 1.2;
}
.storefront-title-row {
  margin-top: 5px;
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}
.storefront-balance,
.custom-points-switch {
  min-height: 40px;
  padding: 6px 11px;
  display: inline-flex;
  align-items: center;
  gap: 10px;
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}
.custom-points-switch {
  min-height: 34px;
}
.storefront-balance span,
.custom-points-switch span {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.storefront-balance strong {
  color: var(--brand-text);
  font-size: 18px;
}
.package-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 10px;
}
.package-card {
  position: relative;
  min-width: 0;
  min-height: 82px;
  padding: 14px 16px;
  display: flex;
  align-items: center;
  gap: 14px;
  text-align: left;
  border: 1px solid rgba(210, 219, 232, .92);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
  color: inherit;
  cursor: default;
  transition: transform .22s cubic-bezier(.2, .8, .2, 1), box-shadow .22s cubic-bezier(.2, .8, .2, 1), border-color .22s cubic-bezier(.2, .8, .2, 1);
}
.package-card:hover {
  border-color: rgba(69, 73, 79, .38);
  box-shadow: none;
  transform: none;
}
.package-icon {
  width: 42px;
  height: 42px;
  flex: 0 0 42px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  background: var(--console-solid);
  color: var(--console-on-solid);
  font-size: 21px;
  box-shadow: none;
}
.package-name {
  width: 190px;
  min-width: 150px;
  color: var(--brand-text);
  font-size: 16px;
  font-weight: 600;
  line-height: 1.35;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.package-credit {
  width: 230px;
  min-width: 180px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  justify-content: center;
  gap: 4px;
}
.package-credit strong {
  min-width: 0;
  color: var(--brand-text);
  font-size: 18px;
  font-weight: 600;
  letter-spacing: 0;
  line-height: 1.2;
}
.package-credit strong small {
  margin-left: 4px;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0;
}
.package-credit strong small:first-child {
  margin-right: 5px;
  margin-left: 0;
  color: var(--brand-muted);
}
.package-test-result {
  color: #c2414d !important;
  font-size: 16px;
  font-weight: 600;
  line-height: 1.4;
}
.package-included-value,
.package-test-note {
  color: #8a6a2a;
  font-size: 12px;
  font-weight: 600;
  line-height: 1.25;
}
.package-amount {
  min-width: 118px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  color: var(--brand-muted);
  white-space: nowrap;
}
.package-amount small {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.package-amount strong {
  color: var(--brand-text);
  font-size: 15px;
  font-weight: 600;
}
.package-pay-actions {
  min-width: 0;
  margin-left: auto;
  display: inline-flex;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
  flex-wrap: wrap;
}
.package-pay-disabled {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
  white-space: nowrap;
}
.pay-method-btn {
  width: 34px;
  height: 34px;
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  border: 0;
  color: #fff;
  cursor: pointer;
  font-size: 13px;
  font-weight: 600;
  box-shadow: none;
}
.pay-method-btn:disabled {
  opacity: .55;
  pointer-events: none;
}
.pay-method-btn ::v-deep .svg-icon {
  width: 16px;
  height: 16px;
  fill: currentColor;
}
.pay-method-alipay {
  background: var(--console-solid);
}
.pay-method-wxpay {
  background: #07c160;
}
.pay-method-qqpay {
  background: var(--console-solid);
}
.custom-package-card {
  background: var(--control-surface);
}
.custom-points-input {
  width: 170px;
}
.realname-panel,
.domain-catalog-panel {
  padding: 24px;
  border: 1px solid rgba(210, 219, 232, .92);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}
.realname-hero {
  margin-bottom: 16px;
  padding: 20px;
  display: grid;
  grid-template-columns: 54px minmax(0, 1fr) auto;
  gap: 14px;
  align-items: center;
  border-radius: 6px;
  background: var(--brand-surface);
  border: 1px solid var(--console-line);
}
.realname-hero-icon {
  width: 54px;
  height: 54px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  color: var(--brand-text);
  background: var(--brand-primary-soft);
  font-size: 26px;
}
.realname-hero-copy {
  min-width: 0;
}
.realname-kicker {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.realname-hero h3 {
  margin: 4px 0 4px;
  color: var(--brand-text);
  font-size: 24px;
  line-height: 1.25;
}
.realname-hero p {
  margin: 0;
  color: var(--brand-muted);
  line-height: 1.7;
}
.realname-panel.status-passed .realname-hero {
  background: var(--brand-surface);
}
.realname-panel.status-passed .realname-hero-icon {
  color: #19b66a;
  background: #ddf8ea;
}
.realname-panel.status-rejected .realname-hero {
  background: var(--brand-surface);
}
.realname-panel.status-rejected .realname-hero-icon {
  color: #e45656;
  background: #fde5e5;
}
.realname-explain {
  margin-bottom: 14px;
  padding: 12px 14px;
  display: flex;
  gap: 10px;
  align-items: flex-start;
  border: 1px solid var(--brand-border);
  border-radius: 6px;
  background: var(--control-surface);
  color: var(--brand-text);
  line-height: 1.8;
}
.realname-explain i {
  margin-top: 4px;
  color: var(--brand-text);
}
.realname-summary {
  margin-bottom: 14px;
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}
.realname-summary-item {
  min-height: 58px;
  padding: 10px 12px;
  border: 1px solid rgba(220, 228, 238, .9);
  border-radius: 6px;
  background: var(--control-surface);
}
.realname-summary-item span {
  display: block;
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.realname-summary-item strong {
  display: block;
  margin-top: 6px;
  color: var(--brand-text);
  font-size: 16px;
  line-height: 1.3;
  word-break: break-all;
}
.realname-message {
  margin-bottom: 14px;
}
.realname-auth-card {
  margin-bottom: 16px;
  padding: 16px;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 16px;
  align-items: center;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
}
.auth-card-title {
  color: var(--brand-text);
  font-size: 18px;
  font-weight: 600;
}
.auth-card-desc {
  margin-top: 6px;
  color: var(--brand-muted);
  line-height: 1.7;
}
.auth-card-actions {
  margin-top: 12px;
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.auth-qr-button {
  width: 132px;
  padding: 10px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  color: var(--brand-muted);
  cursor: pointer;
  text-align: center;
}
.auth-qr-button img {
  width: 108px;
  height: 108px;
  display: block;
  margin: 0 auto 6px;
}
.auth-qr-button span {
  font-size: 12px;
  font-weight: 600;
}
.realname-form {
  margin-top: 16px;
}
.realname-form ::v-deep .el-form-item {
  margin-bottom: 12px;
}
.realname-actions {
  min-height: 40px;
  display: flex;
  align-items: flex-start;
  gap: 8px;
  flex-wrap: wrap;
}
.realname-result-line,
.realname-token-line {
  margin-top: 12px;
}
.domain-catalog-head {
  margin-bottom: 18px;
  padding: 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
}
.domain-catalog-title {
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 14px;
}
.domain-catalog-icon {
  width: 46px;
  height: 46px;
  flex: 0 0 46px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  color: var(--console-on-solid);
  background: var(--console-solid);
  box-shadow: none;
  font-size: 22px;
}
.domain-catalog-copy {
  min-width: 0;
}
.domain-catalog-actions {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}
.domain-catalog-search {
  display: flex;
  gap: 8px;
  width: 290px;
  min-width: 215px;
  margin: 0;
}
.domain-catalog-search .el-input {
  flex: 1;
  min-width: 0;
}
.domain-catalog-search .el-button {
  flex: none;
  padding: 0 16px;
}
.domain-catalog-search ::v-deep .el-input__inner {
  height: 40px;
  border-radius: 6px;
  font-size: 16px;
}
.domain-catalog-results {
  min-height: 160px;
}
.domain-view-switch {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 4px;
  border: 1px solid var(--console-line);
  border-radius: 999px;
  background: var(--brand-surface);
}
.domain-view-switch button {
  min-width: 68px;
  height: 30px;
  padding: 0 10px;
  border: 0;
  border-radius: 6px;
  color: var(--brand-muted);
  background: transparent;
  cursor: pointer;
  font-size: 12px;
  font-weight: 600;
}
.domain-view-switch button i {
  margin-right: 4px;
}
.domain-view-switch button.active {
  color: var(--console-on-solid);
  background: var(--console-solid);
  box-shadow: none;
}
.domain-catalog-kicker {
  color: var(--brand-text);
  font-size: 13px;
  font-weight: 600;
}
.domain-catalog-head h3 {
  margin: 4px 0;
  color: var(--brand-text);
  font-size: 28px;
  line-height: 1.15;
  font-weight: 600;
}
.domain-catalog-head p {
  margin: 0;
  color: var(--brand-muted);
  line-height: 1.7;
  font-size: 14px;
  font-weight: 600;
}
.domain-catalog-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 12px;
}
.domain-catalog-card {
  min-width: 0;
  padding: 15px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
  transition: border-color .2s ease, box-shadow .2s ease, transform .2s ease;
}
.domain-catalog-card:hover {
  border-color: var(--console-line);
  box-shadow: none;
  transform: none;
}
.domain-catalog-card.is-disabled {
  opacity: .72;
}
.domain-card-main {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 12px;
}
.domain-card-name {
  color: var(--brand-text);
  font-size: 18px;
  font-weight: 600;
  word-break: break-all;
}
.domain-card-meta {
  margin-top: 4px;
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.domain-list-details {
  display: none;
}
.domain-filing-panel {
  margin: 8px 0 10px;
  padding: 10px 0;
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px 16px;
  align-items: stretch;
  border-top: 1px solid var(--console-line);
  border-bottom: 1px solid var(--console-line);
}
.domain-filing-item {
  min-width: 0;
  display: grid;
  gap: 5px;
}
.domain-filing-item + .domain-filing-item {
  padding-top: 0;
  border-top: 0;
}
.domain-filing-item span {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.domain-filing-item strong {
  min-width: 0;
  color: var(--brand-text);
  font-size: 15px;
  line-height: 1.35;
  font-weight: 600;
  word-break: break-all;
}
.domain-price-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 6px;
  margin: 10px 0 12px;
}
.domain-price-grid > div {
  min-width: 0;
  padding: 9px 6px;
  border-radius: 6px;
  background: var(--control-surface);
  text-align: center;
}
.domain-price-grid span {
  display: block;
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.domain-price-grid strong {
  display: block;
  margin-top: 4px;
  color: var(--brand-text);
  font-size: 13px;
  white-space: nowrap;
}
.domain-card-tags {
  margin: 12px 0;
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.domain-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: fit-content;
  max-width: 100%;
  min-height: 28px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid rgba(100, 116, 139, .24);
  background: rgba(100, 116, 139, .08);
  color: var(--brand-muted);
  font-size: 13px;
  line-height: 1.3;
  font-weight: 600;
  white-space: nowrap;
}
.domain-chip--success {
  border-color: rgba(46, 125, 50, .26);
  background: rgba(46, 125, 50, .08);
  color: #2e7d32;
}
.domain-chip--warning {
  border-color: rgba(237, 108, 2, .28);
  background: rgba(237, 108, 2, .09);
  color: #b45309;
}
.domain-chip--danger {
  border-color: rgba(211, 47, 47, .28);
  background: rgba(211, 47, 47, .08);
  color: #c62828;
}
.domain-chip--info {
  border-color: rgba(69, 73, 79, .22);
  background: rgba(69, 73, 79, .08);
  color: var(--brand-text);
}
.domain-card-remark {
  margin-top: 10px;
  color: var(--brand-muted);
  line-height: 1.7;
}
.domain-card-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.domain-card-footer .el-button {
  flex: 0 0 auto;
}
.domain-access-summary {
  min-width: 0;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: #34834b;
  font-size: 12px;
  font-weight: 600;
}
.domain-access-summary.has-warning {
  color: #b45309;
}
.domain-access-summary span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.domain-catalog-grid.is-list {
  grid-template-columns: 1fr;
  gap: 8px;
}
.domain-catalog-grid.is-list .domain-catalog-card {
  display: grid;
  grid-template-columns: minmax(220px, 1.15fr) minmax(0, 2fr) auto;
  gap: 18px;
  align-items: center;
  padding: 13px 15px;
}
.domain-catalog-grid.is-list .domain-card-main {
  min-width: 0;
  margin: 0;
}
.domain-catalog-grid.is-list .domain-card-main > div {
  min-width: 0;
}
.domain-catalog-grid.is-list .domain-card-name {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.domain-catalog-grid.is-list .domain-list-details {
  min-width: 0;
  display: grid;
  grid-template-columns: minmax(220px, 1.25fr) minmax(110px, .55fr) minmax(230px, 1.2fr);
  align-items: center;
  gap: 18px;
}
.domain-list-filing {
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 10px;
}
.domain-list-filing .domain-chip {
  flex: 0 0 auto;
  min-height: 24px;
  padding: 0 10px;
  font-size: 12px;
}
.domain-list-field {
  min-width: 0;
  display: grid;
  gap: 3px;
}
.domain-list-field > span {
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 1.2;
  font-weight: 600;
}
.domain-list-field > strong {
  min-width: 0;
  color: var(--brand-text);
  font-size: 13px;
  line-height: 1.4;
  font-weight: 600;
  overflow-wrap: anywhere;
}
.domain-list-price strong {
  color: var(--brand-text);
  white-space: nowrap;
}
.domain-access-chips {
  min-width: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.domain-access-chip {
  display: inline-flex;
  align-items: center;
  min-height: 24px;
  padding: 0 9px;
  border: 1px solid;
  border-radius: 999px;
  font-size: 12px;
  line-height: 1.3;
  font-weight: 600;
  white-space: nowrap;
}
.domain-catalog-grid.is-list .domain-card-main > .domain-chip,
.domain-catalog-grid.is-list .domain-filing-panel,
.domain-catalog-grid.is-list .domain-price-grid,
.domain-catalog-grid.is-list .domain-card-remark {
  display: none;
}
.domain-catalog-grid.is-list .domain-card-footer {
  display: contents;
}
.domain-catalog-grid.is-list .domain-access-summary {
  display: none;
}
.domain-catalog-grid.is-list .domain-card-footer .el-button {
  justify-self: end;
  min-width: 108px;
}
.self-check-panel {
  margin-bottom: 16px;
  padding: 16px;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 16px;
  align-items: end;
  border: 1px solid rgba(210, 219, 232, .92);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}
.self-check-title {
  margin-bottom: 12px;
  color: var(--brand-text);
  font-size: 18px;
  font-weight: 600;
}
.self-check-form ::v-deep .el-form-item {
  margin-bottom: 12px;
}
.self-check-action {
  display: flex;
  gap: 8px;
  align-items: center;
  padding-bottom: 12px;
}
.self-check-action .el-button + .el-button {
  margin-left: 0;
}
.risk-description-link {
  max-width: 100%;
  padding: 0;
  color: var(--brand-text);
  font-weight: 600;
  text-align: left;
  white-space: normal;
  line-height: 1.5;
}
.risk-description-dialog {
  display: grid;
  gap: 14px;
}
.description-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.description-meta span {
  padding: 6px 10px;
  border: 1px solid var(--console-line);
  border-radius: 999px;
  background: var(--control-surface);
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
}
.description-full {
  min-height: 120px;
  max-height: 48vh;
  overflow: auto;
  padding: 14px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  color: var(--brand-text);
  line-height: 1.8;
  white-space: pre-wrap;
  word-break: break-word;
}
.pay-option {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}
.pay-method-dot {
  width: 18px;
  height: 18px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  color: #fff;
}
.pay-method-dot ::v-deep .svg-icon {
  width: 12px;
  height: 12px;
  fill: currentColor;
}
.pay-letter {
  display: inline-block;
  font-size: 13px;
  font-weight: 600;
  line-height: 1;
}
.plan-price-line {
  margin-top: 6px;
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 22px;
}
.record-domain-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 7px;
}
.field-tip {
  margin-top: 5px;
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 18px;
}
.record-edit-cost-alert {
  margin-bottom: 14px;
}
.record-edit-quick-pay {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin: -4px 0 16px;
  padding: 10px 12px;
  border: 1px solid #f5dab1;
  border-radius: 6px;
  background: #fdf6ec;
  color: #8a5a17;
  font-size: 13px;
  line-height: 1.5;
}
.record-edit-quick-pay-actions {
  display: flex;
  flex-shrink: 0;
  gap: 10px;
}
.record-edit-pay-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-width: 112px;
  height: 40px;
  padding: 0 16px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  color: var(--brand-text);
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
  transition: border-color .18s ease, box-shadow .18s ease, transform .18s ease;
}
.record-edit-pay-btn:hover {
  border-color: var(--console-line);
  box-shadow: none;
  transform: none;
}
.cycle-select {
  width: 100%;
}
.pay-type-group {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.pay-type-group ::v-deep .el-radio-button {
  margin: 0;
}
.pay-type-group ::v-deep .el-radio-button__inner {
  min-width: 72px;
  height: 34px;
  padding: 0 12px;
  border-left: 1px solid var(--console-line);
  border-radius: 6px !important;
  font-size: 13px;
  font-weight: 600;
  line-height: 32px;
}
.pay-type-group ::v-deep .el-radio-button.is-active .el-radio-button__inner {
  border-color: var(--brand-border);
}
.record-type-help {
  margin: -2px 0 14px 110px;
  padding: 10px 12px;
  border: 1px solid rgba(121, 139, 166, 0.18);
  border-radius: 6px;
  background: var(--brand-surface);
  color: var(--brand-muted);
}
.record-type-help-title {
  margin-bottom: 4px;
  color: var(--brand-text);
  font-weight: 600;
}
.record-type-help-text {
  font-size: 13px;
  line-height: 1.7;
}
.dnsr1-center ::v-deep .el-tabs--border-card {
  margin-top: 2px;
}
.dnsr1-center ::v-deep .el-tabs--border-card > .el-tabs__header {
  display: none;
}
.shortcut-heading {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 14px;
}
.shortcut-heading label { font-size: 13px; color: var(--brand-muted); }
.shortcut-heading .el-switch { margin-left: 6px; }
.exchange-spotlight {
  margin: 0 0 12px;
  padding: 10px 12px;
  display: grid;
  grid-template-columns: 36px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
  border: 1px solid rgba(69, 73, 79, .28);
  border-radius: 6px;
  background: var(--control-surface);
  box-shadow: none;
}
.exchange-spotlight-icon {
  width: 36px;
  height: 36px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  background: var(--console-solid);
  color: var(--console-on-solid);
  font-size: 18px;
}
.exchange-spotlight-copy {
  min-width: 0;
  display: flex;
  align-items: baseline;
  gap: 10px;
}
.exchange-spotlight-copy strong {
  color: var(--brand-text);
  font-size: 14px;
  line-height: 1.4;
  white-space: nowrap;
}
.exchange-spotlight-copy span {
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 1.5;
}
.exchange-spotlight-actions {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.exchange-spotlight-close {
  width: 30px;
  height: 30px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--brand-muted);
  cursor: pointer;
}
.exchange-spotlight-close:hover,
.exchange-spotlight-close:focus {
  outline: none;
  background: rgba(69, 73, 79, .1);
  color: var(--brand-text);
}
.exchange-close-title {
  color: var(--brand-text);
  font-size: 14px;
  font-weight: 600;
}
.exchange-close-desc {
  margin: 8px 0 12px;
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 1.6;
}
.exchange-close-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
.exchange-close-actions .el-button {
  margin-left: 0;
}
.console-panel {
  margin-bottom: 14px;
  border-radius: 6px;
}
.console-panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-weight: 600;
}
.announcement-panel ::v-deep .el-card__body {
  padding: 0;
}
.announcement-head {
  gap: 12px;
}
.announcement-actions {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}
.announcement-empty {
  padding: 18px;
  color: var(--brand-muted);
  text-align: center;
}
.announcement-list {
  display: flex;
  flex-direction: column;
}
.announcement-item {
  border-bottom: 1px solid var(--console-line);
}
.announcement-item:last-child {
  border-bottom: 0;
}
.announcement-row {
  width: 100%;
  min-height: 48px;
  padding: 12px 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  border: 0;
  background: var(--brand-surface);
  color: var(--brand-text);
  text-align: left;
  cursor: pointer;
}
.announcement-row:hover {
  background: var(--control-surface);
}
.announcement-title-wrap {
  min-width: 0;
  display: inline-flex;
  align-items: center;
  gap: 7px;
}
.announcement-title {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-weight: 600;
}
.announcement-item.is-read .announcement-title {
  color: var(--brand-muted);
}
.announcement-meta {
  flex: 0 0 auto;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--brand-muted);
  font-size: 12px;
}
.announcement-content {
  max-height: 420px;
  overflow: auto;
  margin: 0 16px 14px;
  padding: 12px 14px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--control-surface);
  color: var(--brand-text);
  line-height: 1.75;
  word-break: break-word;
}
.announcement-content ::v-deep p,
.announcement-popup-content ::v-deep p {
  margin: 0 0 8px;
}
.announcement-content ::v-deep img,
.announcement-popup-content ::v-deep img {
  max-width: 100%;
  height: auto;
}
.announcement-popup-meta {
  margin-bottom: 12px;
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--brand-muted);
  font-size: 12px;
}
.announcement-popup-content {
  max-height: 56vh;
  overflow: auto;
  padding: 14px 16px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--control-surface);
  color: var(--brand-text);
  line-height: 1.75;
  word-break: break-word;
}
.console-stat {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid var(--console-line);
}
.console-stat:last-child {
  border-bottom: 0;
}
.console-stat span {
  color: var(--brand-muted);
}
.console-stat strong {
  color: var(--brand-text);
  text-align: right;
  word-break: break-all;
}
.dnsr1-center ::v-deep .el-tabs__nav-wrap {
  max-width: 100%;
  overflow-x: auto;
}
.dnsr1-center ::v-deep .el-tabs__nav-wrap::-webkit-scrollbar {
  height: 0;
}
.dnsr1-center ::v-deep .el-table {
  font-size: 13px;
}
@media (max-width: 1280px) and (min-width: 641px) {
  .domain-catalog-grid.is-card {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
@media (max-width: 640px) {
  .account-overview-strip {
    margin: 0 0 16px !important;
    padding: 8px 16px;
    border: 1px solid var(--console-line);
    border-radius: 6px;
    background: var(--brand-surface);
    box-shadow: none;
  }
  .account-overview-strip ::v-deep .el-col {
    padding-left: 0 !important;
    padding-right: 0 !important;
  }
  .account-overview-strip .metric-card {
    min-height: 72px;
    margin: 0;
    border: 0;
    border-bottom: 1px solid var(--console-line);
    border-radius: 0;
    background: transparent;
    box-shadow: none;
  }
  .account-overview-strip ::v-deep .el-col:last-child .metric-card {
    border-bottom: 0;
  }
  .storefront-head,
  .self-check-panel {
    grid-template-columns: 1fr;
    align-items: stretch;
  }
  .realname-panel,
  .domain-catalog-panel {
    padding: 14px;
    border-radius: 6px;
  }
  .realname-hero,
  .realname-auth-card,
  .domain-catalog-head {
    grid-template-columns: 1fr;
  }
  .domain-catalog-head {
    display: grid;
    align-items: stretch;
  }
  .domain-catalog-actions {
    justify-content: space-between;
    flex-wrap: wrap;
  }
  .realname-hero {
    padding: 16px;
  }
  .realname-hero-icon {
    width: 46px;
    height: 46px;
    font-size: 22px;
  }
  .realname-hero h3 {
    font-size: 22px;
  }
  .realname-summary {
    grid-template-columns: 1fr;
  }
  .auth-card-actions .el-button,
  .domain-catalog-head .el-button,
  .domain-catalog-card .el-button {
    width: 100%;
    margin-left: 0;
  }
  .auth-qr-button {
    width: 100%;
  }
  .domain-catalog-grid {
    grid-template-columns: 1fr;
  }
  .domain-catalog-grid.is-card {
    gap: 10px;
  }
  .domain-catalog-grid.is-card .domain-catalog-card {
    padding: 12px;
    overflow: hidden;
  }
  .domain-catalog-grid.is-card .domain-card-main {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }
  .domain-catalog-grid.is-card .domain-card-main > div {
    min-width: 0;
  }
  .domain-catalog-grid.is-card .domain-card-main > .domain-chip {
    justify-self: start;
    white-space: normal;
    overflow-wrap: anywhere;
    text-align: left;
  }
  .domain-catalog-grid.is-card .domain-filing-panel {
    grid-template-columns: 1fr;
    padding: 10px 0;
  }
  .domain-catalog-grid.is-card .domain-price-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .domain-catalog-grid.is-card .domain-price-grid strong,
  .domain-catalog-grid.is-card .domain-card-remark {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .domain-catalog-grid.is-card .domain-card-footer {
    flex-wrap: wrap;
  }
  .domain-catalog-grid.is-list {
    gap: 8px;
  }
  .domain-catalog-grid.is-list .domain-catalog-card {
    padding: 12px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 12px;
    align-items: stretch;
  }
  .domain-catalog-grid.is-list .domain-card-main {
    min-width: 0;
    margin: 0;
  }
  .domain-catalog-grid.is-list .domain-card-main > div {
    min-width: 0;
  }
  .domain-catalog-grid.is-list .domain-card-name {
    font-size: 16px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .domain-catalog-grid.is-list .domain-list-details {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 10px 14px;
    padding: 11px 0;
    border-top: 1px solid var(--console-line);
    border-bottom: 1px solid var(--console-line);
  }
  .domain-catalog-grid.is-list .domain-list-filing {
    grid-column: 1 / -1;
    align-items: flex-start;
  }
  .domain-catalog-grid.is-list .domain-list-filing .domain-list-field {
    padding-top: 2px;
  }
  .domain-catalog-grid.is-list .domain-list-price {
    align-self: start;
  }
  .domain-catalog-grid.is-list .domain-list-access {
    justify-self: end;
  }
  .domain-catalog-grid.is-list .domain-list-access > span {
    text-align: right;
  }
  .domain-catalog-grid.is-list .domain-access-chips {
    justify-content: flex-end;
  }
  .domain-catalog-grid.is-list .domain-filing-panel,
  .domain-catalog-grid.is-list .domain-price-grid,
  .domain-catalog-grid.is-list .domain-access-summary,
  .domain-catalog-grid.is-list .domain-card-remark {
    display: none;
  }
  .domain-catalog-grid.is-list .domain-catalog-card .el-button {
    width: 100%;
    min-height: 40px;
    grid-column: 1;
    grid-row: auto;
  }
  .domain-catalog-grid.is-list .domain-card-main > .domain-chip {
    display: none;
  }
  .storefront-balance,
  .custom-points-switch {
    justify-content: space-between;
  }
  .storefront-head {
    padding: 14px;
    border-radius: 6px;
  }
  .storefront-title-row {
    align-items: stretch;
  }
  .storefront-title {
    font-size: 20px;
  }
  .storefront-balance {
    width: 100%;
  }
  .package-grid {
    grid-template-columns: 1fr;
    gap: 11px;
  }
  .package-card {
    min-height: 0;
    padding: 14px;
    display: grid;
    grid-template-columns: 42px minmax(0, 1fr) auto;
    gap: 11px 12px;
    border-radius: 6px;
  }
  .package-icon {
    grid-column: 1;
    grid-row: 1 / 3;
  }
  .package-name {
    grid-column: 2;
    grid-row: 1;
    width: auto;
    min-width: 0;
    font-size: 15px;
  }
  .package-credit {
    grid-column: 2;
    grid-row: 2;
    width: auto;
    min-width: 0;
  }
  .package-credit strong {
    font-size: 16px;
    white-space: nowrap;
  }
  .package-credit .package-test-result {
    font-size: 15px;
    white-space: nowrap;
  }
  .package-included-value,
  .package-test-note {
    font-size: 12px;
  }
  .package-amount {
    grid-column: 3;
    grid-row: 1;
    justify-self: end;
    min-width: 0;
    align-items: flex-end;
  }
  .package-amount strong {
    font-size: 14px;
  }
  .package-pay-actions {
    grid-column: 3;
    grid-row: 2;
    width: auto;
    margin-left: 0;
    justify-content: flex-end;
  }
  .pay-method-btn {
    width: 36px;
    height: 36px;
  }
  .custom-package-card {
    grid-template-columns: 42px minmax(0, 1fr) auto;
  }
  .custom-package-card .package-icon {
    grid-row: 1 / 4;
  }
  .custom-points-input {
    grid-column: 2 / -1;
    grid-row: 2;
    width: 100%;
  }
  .custom-package-card .package-amount {
    grid-column: 3;
    grid-row: 1;
    justify-self: end;
  }
  .custom-package-card .package-pay-actions {
    grid-column: 2 / -1;
    grid-row: 3;
    width: auto;
    justify-content: flex-start;
  }
  .self-check-action {
    flex-direction: column;
    align-items: stretch;
    padding-bottom: 0;
  }
  .self-check-action .el-button {
    width: 100%;
  }
  .toolbar-line {
    align-items: stretch;
  }
  .toolbar-actions,
  .toolbar-actions .el-button {
    width: 100%;
  }
  .toolbar-actions .el-button {
    margin-left: 0;
  }
  .metric-card {
    min-height: 76px;
  }
  .metric-value {
    font-size: 20px;
  }
  .record-type-help {
    margin-left: 0;
  }
  .record-edit-quick-pay {
    flex-direction: column;
    align-items: stretch;
  }
  .record-edit-quick-pay-actions,
  .record-edit-pay-btn {
    width: 100%;
  }
}
.api-key-panel {
  max-width: 900px;
  padding: 30px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  box-shadow: none;
}
.api-key-heading {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 20px;
}
.api-key-eyebrow { display: block; margin-bottom: 5px; color: var(--brand-muted); font-size: 12px; font-weight: 600; letter-spacing: 0; }
.api-key-heading h3 { margin: 0 0 6px; font-size: 24px; }
.api-key-heading p { margin: 0 0 18px; color: var(--brand-muted); }
.api-key-switch { display: flex; align-items: center; gap: 11px; padding: 10px 13px; border-radius: 6px; background: var(--control-surface); color: var(--brand-text); font-size: 13px; font-weight: 600; white-space: nowrap; }
.api-key-guide { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; margin: 4px 0 20px; }
.api-key-guide > div { display: flex; align-items: center; gap: 11px; min-width: 0; padding: 14px; border: 1px solid var(--console-line); border-radius: 6px; background: var(--control-surface); }
.api-key-guide i { display: grid; place-items: center; flex: 0 0 34px; width: 34px; height: 34px; border-radius: 6px; background: var(--control-surface); color: var(--brand-muted); font-size: 16px; }
.api-key-guide b, .api-key-guide small { display: block; }
.api-key-guide b { color: var(--brand-text); font-size: 14px; }
.api-key-guide small { overflow: hidden; color: var(--brand-muted); font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }
.api-key-value { margin-top: 16px; }
.api-key-meta { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin: 12px 0; }
.api-key-meta span { padding: 14px; border-radius: 6px; background: var(--control-surface); color: var(--brand-muted); }
.api-key-meta b { display: block; margin-bottom: 3px; color: var(--brand-text); font-size: 12px; }
.api-key-empty { display: flex; align-items: center; gap: 13px; margin: 12px 0; padding: 16px; border-radius: 6px; background: var(--control-surface); color: var(--brand-muted); }
.api-key-empty > i { color: var(--brand-muted); font-size: 25px; }
.api-key-empty b { color: var(--brand-text); }
.api-key-empty p { margin: 3px 0 0; color: var(--brand-muted); font-size: 13px; }
.api-key-actions { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 18px; }
.api-key-actions .el-button { margin-left: 0; }
.api-docs-button { margin-left: auto !important; }
@media (max-width: 768px) {
  .exchange-spotlight {
    grid-template-columns: 34px minmax(0, 1fr) auto;
    padding: 9px 10px;
  }
  .exchange-spotlight-icon {
    width: 34px;
    height: 34px;
  }
  .exchange-spotlight-copy {
    display: grid;
    gap: 2px;
  }
  .exchange-spotlight-copy strong {
    white-space: normal;
  }
  .exchange-spotlight-copy span {
    display: none;
  }
  .exchange-spotlight-actions {
    gap: 2px;
  }
  .exchange-spotlight-actions > .el-button {
    padding: 7px 9px;
  }
  .guide-footer {
    align-items: stretch;
    flex-direction: column;
  }
  .guide-footer > .el-button {
    align-self: flex-start;
    margin-left: 0;
  }
  .guide-primary-actions {
    width: 100%;
  }
  .guide-primary-actions .el-button {
    flex: 1;
    margin-left: 0;
  }
  .api-key-panel { padding: 20px 16px; }
  .api-key-heading { display: block; }
  .api-key-switch { justify-content: space-between; width: 100%; margin-bottom: 18px; }
  .api-key-guide { grid-template-columns: 1fr; gap: 8px; }
  .api-key-guide > div { padding: 11px 12px; }
  .api-key-meta { grid-template-columns: 1fr; }
  .api-key-actions .el-button { width: 100%; }
  .api-docs-button { margin-left: 0 !important; }
}
.domain-catalog-panel {
  padding: 4px 2px 2px;
  border: 0;
  border-radius: 0;
  background: transparent;
  box-shadow: none;
}
.domain-catalog-head {
  margin-bottom: 14px;
  padding: 2px 2px 14px;
  border: 0;
  border-bottom: 1px solid var(--console-line);
  border-radius: 0;
  background: transparent;
  box-shadow: none;
}
.domain-catalog-head h3 { font-size: 22px; line-height: 1.2; }
.domain-catalog-head p { font-size: 13px; line-height: 1.5; }
.domain-filter-bar {
  margin: 0 0 14px;
  padding: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px 14px;
  border: 0;
  border-radius: 0;
  background: transparent;
}
.domain-group-tabs {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  padding: 3px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--control-surface);
}
@media (max-width: 1320px) and (min-width: 769px) {
  .domain-catalog-grid.is-card { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .domain-catalog-grid.is-list .domain-catalog-card { grid-template-columns: minmax(185px, 1fr) minmax(0, 2fr) auto; gap: 12px; }
  .domain-catalog-grid.is-list .domain-list-details { grid-template-columns: minmax(175px, 1.2fr) minmax(88px, .5fr) minmax(185px, 1.15fr); gap: 12px; }
}
@media (max-width: 768px) {
  .dnsr1-center { padding: 10px 10px 22px !important; }
  .dnsr1-center ::v-deep .el-tabs--border-card { border-radius: 6px; border-color: var(--console-line); background: var(--brand-surface); box-shadow: none; }
  .dnsr1-center ::v-deep .el-tabs--border-card > .el-tabs__content { padding: 12px 10px 14px !important; }
  .account-overview-strip { margin: 0 0 12px !important; padding: 4px 10px !important; display: grid !important; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0; border-radius: 6px; }
  .account-overview-strip::before, .account-overview-strip::after { display: none !important; }
  .account-overview-strip ::v-deep .el-col { width: 100% !important; float: none !important; padding: 0 !important; }
  .account-overview-strip .metric-card { min-height: 0 !important; border: 0 !important; border-radius: 0 !important; background: transparent !important; box-shadow: none !important; }
  .account-overview-strip .metric-card ::v-deep .el-card__body { padding: 9px 8px !important; }
  .account-overview-strip ::v-deep .el-col:nth-child(1) .metric-card { border-right: 1px solid var(--console-line) !important; border-bottom: 1px solid var(--console-line) !important; }
  .account-overview-strip ::v-deep .el-col:nth-child(2) .metric-card { border-bottom: 1px solid var(--console-line) !important; }
  .account-overview-strip ::v-deep .el-col:nth-child(3) .metric-card { border-right: 1px solid var(--console-line) !important; }
  .domain-catalog-panel { padding: 0 !important; border: 0 !important; background: transparent !important; box-shadow: none !important; }
  .domain-catalog-head { margin-bottom: 10px !important; padding: 0 0 10px !important; gap: 10px !important; border: 0 !important; border-bottom: 1px solid var(--console-line) !important; background: transparent !important; }
  .domain-catalog-icon { width: 38px !important; height: 38px !important; border-radius: 6px !important; font-size: 18px !important; }
  .domain-catalog-head h3 { margin: 1px 0 2px; font-size: 18px !important; line-height: 1.2; }
  .domain-catalog-head p { font-size: 12px !important; line-height: 1.45 !important; }
  .domain-catalog-actions { display: grid !important; grid-template-columns: 1fr auto; gap: 8px !important; align-items: center; }
  .domain-catalog-search { grid-column: 1 / -1; width: 100%; min-width: 0; }
  .domain-view-switch { justify-self: start; width: fit-content; }
  .domain-catalog-head .el-button { width: auto !important; padding: 8px 12px !important; margin-left: 0 !important; }
  .domain-filter-bar { margin: 0 0 10px !important; padding: 0 !important; gap: 8px !important; border: 0 !important; background: transparent !important; }
  .domain-group-tabs { width: 100%; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .domain-group-tab { height: 31px; padding: 0 6px; font-size: 12.5px; }
  .domain-sort-bar { width: 100%; justify-content: flex-start; gap: 6px; }
  .domain-sort-label { display: none; }
  .domain-sort-btn, .domain-weight-help-btn { height: 28px; padding: 0 9px; font-size: 11.5px; }
  .domain-catalog-results ::v-deep .pagination-container { margin-top: 8px !important; padding: 10px 0 2px !important; background: transparent !important; text-align: center !important; overflow: visible !important; }
  .domain-catalog-results ::v-deep .el-pagination { display: flex !important; flex-wrap: wrap !important; justify-content: center !important; align-items: center !important; gap: 6px 2px !important; white-space: normal !important; padding: 0 !important; width: 100% !important; }
  .domain-catalog-results ::v-deep .el-pagination__sizes, .domain-catalog-results ::v-deep .el-pagination__jump { display: none !important; }
  .domain-catalog-results ::v-deep .el-pager li, .domain-catalog-results ::v-deep .btn-prev, .domain-catalog-results ::v-deep .btn-next { min-width: 28px !important; height: 28px !important; line-height: 28px !important; margin: 0 2px !important; }
}
.domain-group-tab {
  height: 32px;
  padding: 0 14px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--brand-muted);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: all .18s ease;
  white-space: nowrap;
}
.domain-group-tab:hover { color: var(--brand-text); }
.domain-group-tab.active {
  color: var(--console-on-solid);
  background: var(--console-solid);
  box-shadow: none;
}
.domain-sort-bar {
  display: inline-flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}
.domain-sort-label {
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
  margin-right: 2px;
}
.domain-sort-btn {
  height: 30px;
  padding: 0 11px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--brand-surface);
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: all .18s ease;
  white-space: nowrap;
}
.domain-sort-btn:hover { border-color: var(--console-line); color: var(--brand-text); }
.domain-sort-btn.active {
  border-color: var(--brand-border);
  background: var(--control-surface);
  color: var(--brand-text);
  box-shadow: none;
}
.domain-weight-help-btn {
  height: 30px;
  padding: 0 10px;
  border: 1px dashed var(--console-line);
  border-radius: 6px;
  background: transparent;
  color: var(--brand-muted);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  transition: all .18s ease;
  white-space: nowrap;
}
.domain-weight-help-btn:hover { border-color: var(--brand-border); color: var(--brand-text); background: var(--brand-surface); }
.domain-card-name {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  max-width: 100%;
  min-width: 0;
  flex-wrap: nowrap;
}
.domain-card-name-text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.domain-catalog-grid.is-card .domain-card-name { flex-wrap: wrap; row-gap: 4px; }
.domain-catalog-grid.is-card .domain-card-name-text { white-space: normal; word-break: break-all; }
@media (max-width: 768px) {
  .domain-filter-bar { padding: 9px 10px; gap: 8px; }
  .domain-group-tabs { width: 100%; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .domain-group-tab { padding: 0 6px; font-size: 12px; }
  .domain-sort-bar { width: 100%; justify-content: flex-start; }
}
</style>

<style>
.domain-weight-badge {
  flex: 0 0 auto;
  display: inline-flex;
  align-items: center;
  height: 22px;
  border-radius: 6px;
  border: 1px solid var(--console-line);
  background: var(--control-surface);
  color: var(--brand-muted);
  font-size: 12px;
  line-height: 1;
  font-weight: 600;
  overflow: hidden;
  cursor: pointer;
  user-select: none;
  transition: transform .15s ease, box-shadow .15s ease;
}
.domain-weight-badge:hover { transform: none; box-shadow: none; }
.domain-weight-badge__label {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 0 5px;
  background: rgba(24, 27, 32, .06);
  font-size: 12px;
  font-weight: 600;
}
.domain-weight-badge__num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 100%;
  padding: 0 6px;
  font-size: 12px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
.domain-weight-badge.is-zero { border-color: var(--console-line); background: var(--control-surface); color: var(--brand-muted); }
.domain-weight-badge.is-pos-blue { border-color: var(--console-line); background: var(--control-surface); color: var(--brand-text); }
.domain-weight-badge.is-pos-blue .domain-weight-badge__label { background: var(--brand-primary-soft); color: var(--brand-text); }
.domain-weight-badge.is-pos-green { border-color: #6ee7b7; background: #ecfdf5; color: #047857; }
.domain-weight-badge.is-pos-green .domain-weight-badge__label { background: #d1fae5; color: #065f46; }
.domain-weight-badge.is-pos-purple { border-color: var(--console-line); background: var(--control-surface); color: var(--brand-text); }
.domain-weight-badge.is-pos-purple .domain-weight-badge__label { background: var(--brand-primary-soft); color: var(--brand-text); }
.domain-weight-badge.is-pos-gold { border-color: #f59e0b; background: #fffbeb; color: #b45309; }
.domain-weight-badge.is-pos-gold .domain-weight-badge__label { background: #fde68a; color: #92400e; }
.domain-weight-badge.is-neg-zero { border-color: #fdba74; background: #fff7ed; color: #c2410c; }
.domain-weight-badge.is-neg-zero .domain-weight-badge__label { background: #ffedd5; color: #9a3412; }
.domain-weight-badge.is-neg { border-color: #fca5a5; background: #fef2f2; color: #dc2626; }
.domain-weight-badge.is-neg .domain-weight-badge__label { background: #fee2e2; color: #b91c1c; }
.domain-weight-badge.is-neg-heavy { border-color: #fb7185; background: #fff1f2; color: #9f1239; }
.domain-weight-badge.is-neg-heavy .domain-weight-badge__label { background: #ffe4e6; color: #881337; }
.domain-weight-pop__head { display: flex; align-items: center; gap: 8px; margin-bottom: 8px; }
.domain-weight-pop__title { color: var(--brand-text); font-size: 13px; font-weight: 600; line-height: 1.35; }
.domain-weight-pop__desc { margin: 0; color: var(--brand-muted); font-size: 12px; line-height: 1.65; }
.domain-weight-pop__neg { margin: 8px 0 0; padding: 7px 9px; border-radius: 6px; background: #fef2f2; color: #b91c1c; font-size: 12px; line-height: 1.55; font-weight: 600; }
.domain-weight-pop__foot { margin-top: 8px; padding-top: 8px; border-top: 1px solid var(--console-line); text-align: right; }
.domain-weight-pop__link { border: 0; background: transparent; color: var(--brand-text); font-size: 12px; font-weight: 600; cursor: pointer; padding: 0; }
.domain-weight-pop__link:hover { text-decoration: underline; }
.domain-weight-pop__tags { display: flex; flex-wrap: wrap; gap: 5px; margin-bottom: 8px; }
.domain-weight-rules__lead { margin-bottom: 12px; padding: 9px 11px; border-radius: 6px; background: var(--control-surface); color: var(--brand-muted); font-size: 12.5px; line-height: 1.6; }
.domain-weight-rules__scroll { max-height: 60vh; overflow-y: auto; padding-right: 4px; display: grid; gap: 14px; }
.domain-weight-rules__section { display: grid; gap: 8px; }
.domain-weight-rules__sec-title { color: var(--brand-text); font-size: 12.5px; font-weight: 600; letter-spacing: 0; padding-left: 2px; }
.domain-weight-rules__cards { display: grid; gap: 8px; }
.domain-weight-rules__card { padding: 11px 12px; border: 1px solid var(--console-line); border-radius: 6px; background: var(--brand-surface); box-shadow: none; display: grid; gap: 7px; }
.domain-weight-rules__card-head { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.domain-weight-rules__title { color: var(--brand-text); font-size: 13.5px; font-weight: 600; line-height: 1.35; }
.domain-weight-rules__tags { display: flex; flex-wrap: wrap; gap: 5px; }
.domain-weight-rules__tag { display: inline-flex; align-items: center; padding: 2px 8px; border-radius: 999px; background: var(--control-surface); border: 1px solid var(--console-line); color: var(--brand-text); font-size: 12px; font-weight: 600; line-height: 1.35; white-space: nowrap; }
.domain-weight-rules__desc { margin-top: 0; color: var(--brand-muted); font-size: 12.5px; line-height: 1.65; word-break: normal; overflow-wrap: break-word; }
.domain-weight-rules__neg { margin-top: 2px; padding: 11px 12px; border: 1px solid #fecaca; border-radius: 6px; background: #fef2f2; color: #991b1b; display: grid; gap: 4px; }
.domain-weight-rules__neg-title { font-size: 13px; font-weight: 600; color: #991b1b; }
.domain-weight-rules__neg-desc { font-size: 12.5px; line-height: 1.65; color: #7f1d1d; word-break: normal; overflow-wrap: break-word; }
@media (max-width: 768px) {
  .domain-weight-rule-dialog { width: 94vw !important; margin-top: 6vh !important; }
  .domain-weight-rule-dialog .el-dialog__body { padding: 12px 14px 16px !important; }
  .domain-weight-rules__scroll { max-height: 66vh; }
}
</style>
