<template>
  <div class="svc-panel no-card-table" :class="{ 'svc-admin': admin }">
    <service-operations v-if="ops" :section="ops" :date="date" />
    <domain-dns v-if="!admin && dnsOrder" :order="dnsOrder" :mobile="mobile" @close="dnsOrder = null" />
    <template v-if="adminQueue">
      <div class="svc-heading">
        <div><h2>注册订单</h2><p>先核对收款和上游受理情况。展开订单可查看通知和办理记录。</p></div>
        <el-button icon="el-icon-refresh" size="small" :loading="busy" @click="load()">刷新</el-button>
      </div>
      <div class="svc-stats">
        <button v-for="stat in worklist" :key="stat[0]" :class="{selected: filter === stat[0]}" @click="filter = stat[0]; load(1)">
          {{ stat[1] }}<b>{{ summary[stat[0]] || 0 }}</b>
        </button>
      </div>
      <form class="ops-query" @submit.prevent="load(1)">
        <el-input v-model.trim="keyword" placeholder="域名、订单号或用户 ID" clearable prefix-icon="el-icon-search" @clear="load(1)" />
        <el-select v-model="filter" @change="load(1)">
          <el-option label="全部待办" value="open" />
          <el-option v-for="stat in worklist" :key="stat[0]" :label="stat[1]" :value="stat[0]" />
          <el-option label="已完成" value="done" />
          <el-option label="全部订单" value="all" />
        </el-select>
        <el-button type="primary" native-type="submit">查询</el-button>
        <el-button v-if="!ops" icon="el-icon-setting" @click="showPrices">后缀定价</el-button>
      </form>
      <el-alert v-if="loaded && !ready" title="注册服务未启用，请检查上游配置和运行环境。" type="warning" show-icon :closable="false" class="mb8" />
    </template>
    <template v-else-if="!admin">
      <account-service-nav service="registration" />
      <el-alert v-if="loadError" :closable="false" type="error" show-icon :title="loadError">
        <el-button type="text" size="small" @click="init">重新加载</el-button>
      </el-alert>
      <el-alert v-else-if="loaded && !available && ['search','prices'].includes(section)" :title="!ready || !offers.some(o => o.saleState === 'OPEN') ? '暂无可购买的后缀，可输入完整域名查询 WHOIS。' : '暂无可用的支付方式，仍可查询域名。'" type="warning" show-icon :closable="false" />
      <registration-search v-if="section === 'search'" :offers="offers" :summary="summary" :results="results"
        :available="available" :message="searchMessage" :retry="retry" :term-price="termPrice" :hit-text="hitText"
        :busy="busy" :mobile="mobile" @search="search" @reset="resetResults" @whois="whois" @buy="open" />
      <registration-prices v-else-if="section === 'prices'" v-loading="busy" :busy="busy" :mobile="mobile"
        :offers="offers" :term-price="termPrice" @choose="pickSuffix" @refresh="load()" />
      <template v-else-if="section === 'whois'">
        <section class="svc-sky">
          <h2>WHOIS 查询</h2>
          <p>从注册局查询公开资料。公开记录不代表域名可以注册。</p>
          <form class="svc-query" @submit.prevent="lookupQuery">
            <input v-model.trim="query" placeholder="输入完整域名，如 example.com" aria-label="WHOIS 查询" maxlength="253"
              autocapitalize="off" autocomplete="off" spellcheck="false" :disabled="busy" @input="record = null" />
            <button class="svc-submit" :disabled="busy || !query"><i :class="busy ? 'el-icon-loading' : 'el-icon-search'" /> 查询</button>
          </form>
        </section>
        <section v-if="record" aria-live="polite">
          <div class="svc-heading"><h3>{{ record.title }}</h3></div>
          <el-alert v-if="record.message" :title="record.message" type="info" show-icon :closable="false" />
          <dl v-else class="svc-facts"><div v-for="line in record.lines" :key="line[0]"><dt>{{ line[0] }}</dt><dd>{{ line[1] || '—' }}</dd></div></dl>
        </section>
        <div v-else class="svc-guide-grid">
          <div><i class="el-icon-office-building" /><h3>注册信息</h3><p>查看注册商、注册时间与到期时间。</p></div>
          <div><i class="el-icon-lock" /><h3>域名状态</h3><p>核对注册局公布的转移、更新等状态。</p></div>
          <div><i class="el-icon-connection" /><h3>DNS 服务器</h3><p>核对域名当前委派给哪些服务器。</p></div>
        </div>
      </template>
      <registration-templates v-else-if="section === 'template'" v-loading="busy && !purchaseOpen"
        :items="templates" :reviews="reviews" :ready="contactReady" :busy="busy || !loaded || purchaseOpen" :load="call" :date="date"
        @contact="setContactStatus" @edit="editTemplate" @remove="removeTemplate" @reviews="reviews = $event" />
      <template v-else>
        <div class="svc-heading">
          <div><h2>{{ portfolio ? '我的域名' : '注册订单' }}</h2>
            <p v-if="portfolio">已注册 {{ summary.active || 0 }} 个，未来 30 天内到期 {{ summary.expiring || 0 }} 个</p>
            <p v-else>共 {{ summary.orders || 0 }} 笔，待支付 {{ summary.unpaid || 0 }} 笔，注册中 {{ summary.processing || 0 }} 笔</p>
          </div>
          <el-button type="text" icon="el-icon-refresh" :loading="busy" @click="load()">刷新</el-button>
        </div>
        <el-alert v-if="!portfolio && loaded && tip" :title="tip" type="info" show-icon :closable="false" />
        <form class="svc-filters svc-order-filters" @submit.prevent="load(1)">
          <el-input v-model.trim="keyword" clearable prefix-icon="el-icon-search" size="small" maxlength="253"
            :disabled="busy" placeholder="域名或订单号" aria-label="域名或订单号" @clear="load(1)" />
          <el-select v-model="filter" :disabled="busy" size="small" aria-label="筛选订单" @change="load(1)">
            <el-option v-for="[key,title] in filters" :key="key" :label="title" :value="key" />
          </el-select>
          <el-button type="primary" icon="el-icon-search" size="small" native-type="submit" :disabled="busy">搜索</el-button>
          <el-button type="text" size="small" :disabled="busy" @click="resetFilters">重置</el-button>
        </form>
        <div v-if="loaded && !orders.length && !loadError" class="svc-empty">
          <i :class="portfolio ? 'el-icon-connection' : 'el-icon-tickets'" />
          <h3>{{ keyword || filter !== filters[0][0] ? '没有符合条件的记录' : portfolio ? '还没有已注册的域名' : '还没有注册订单' }}</h3>
          <p>{{ portfolio ? '注册成功后，在这里查看域名详情、管理 DNS 和核对到期时间。' : '下单后可在这里继续支付或查看注册进度。' }}</p>
          <router-link to="/account/registration/search">查询并注册域名 <i class="el-icon-right" /></router-link>
        </div>
      </template>
    </template>

    <el-table v-if="adminQueue || (isList && orders.length)" class="svc-table" :key="mobile ? 'mobile' : 'desktop'" v-loading="busy && !purchaseOpen && !pricing" :data="orders" empty-text="暂无一级域名注册订单">
      <el-table-column v-if="admin" type="expand">
        <template slot-scope="{ row }">
          <el-form label-width="100px" size="small">
            <el-form-item label="订单号">{{ row.order_no }}</el-form-item>
            <el-form-item label="用户 ID">{{ row.user_id }}</el-form-item>
            <el-form-item v-if="mobile" label="采购金额">{{ row.cost_usd }} 美元</el-form-item>
            <el-form-item label="收款邮件">{{ mailStates[row.mail_state] || '暂无记录' }}</el-form-item>
            <el-form-item label="自动办理">{{ autoStates[row.auto_state] || '暂无记录' }}</el-form-item>
            <el-form-item label="通道结算">¥{{ formatAmount(row.gateway_amount) }}，费率 {{ row.fee }}%，汇率 {{ row.fx }}</el-form-item>
            <el-form-item v-if="row.trustee_usd" label="当地代理">采购总价含 {{ row.trustee_usd }} 美元代理费</el-form-item>
            <el-form-item v-if="row.documents" label="补充材料">请核对注册商的材料要求并联系持有人</el-form-item>
            <el-form-item label="交易号">{{ row.trade_no || '—' }}</el-form-item>
            <el-form-item label="支付时间">{{ row.paid_at ? date(row.paid_at) : '—' }}</el-form-item>
            <el-form-item label="上游编号">{{ row.upstream_id || '—' }}</el-form-item>
            <el-form-item v-if="row.refund_ref" label="退款流水">{{ row.refund_ref }}</el-form-item>
            <el-form-item label="处理说明">{{ row.detail || '—' }}</el-form-item>
          </el-form>
        </template>
      </el-table-column>
      <el-table-column v-if="!mobile && !admin && !portfolio" label="订单号 / 创建时间" min-width="225">
        <template slot-scope="{row}">
          <button type="button" class="svc-order-code" @click="orderProgress(row)">{{ row.order_no }}</button>
          <small>{{ date(row.created_at) }}</small>
        </template>
      </el-table-column>
      <el-table-column v-if="admin && !mobile" prop="user_id" label="用户ID" align="center" width="72" />
      <el-table-column label="域名" align="left" :min-width="admin && mobile ? 105 : 140">
        <template slot-scope="{ row }">
          <strong>{{ row.domain_name }}</strong>
          <small v-if="admin">{{ mobile ? '用户 ' + row.user_id : row.order_no }}</small>
          <small v-if="admin && row.paid_at">收款 {{ date(row.paid_at) }}</small>
          <button v-if="!admin && mobile && !portfolio" type="button" class="svc-order-code" @click="orderProgress(row)">{{ row.order_no }}</button>
          <small v-if="!admin && mobile && !portfolio">{{ row.paid_at ? '支付 ' + date(row.paid_at) : '创建 ' + date(row.created_at) }}</small>
          <small v-if="portfolio">下单于 {{ date(row.created_at).slice(0,10) }}</small>
          <div v-if="mobile">{{ termPrice(row.amount, row.years_count) }}</div>
          <div v-if="mobile && row.due_at && processing(row)">预计 {{ date(row.due_at) }} 前</div>
          <div v-if="mobile && row.expires_on">{{ row.expires_on.slice(0, 10) }} 到期</div>
        </template>
      </el-table-column>
      <el-table-column v-if="!mobile && !portfolio" :label="admin ? '实付总价' : '订单金额'" align="center" width="144">
        <template slot-scope="{ row }">{{ termPrice(row.amount, row.years_count) }}</template>
      </el-table-column>
      <el-table-column v-if="admin && !mobile" label="采购（美元）" align="center" width="112" prop="cost_usd" />
      <el-table-column label="状态" align="center" :width="mobile ? 108 : 116">
        <template slot-scope="{ row }">
          <el-tag :type="tag(row)">{{ status(row) }}</el-tag>
          <div v-if="admin && row.state === 'QUEUED' && ['WAIT','CHECK'].includes(row.auto_state)">自动办理中</div>
          <div v-if="admin && mobile" class="ops-mobile">
            <el-button v-if="row.state === 'QUEUED' && ['WAIT','CHECK'].includes(row.auto_state)" type="text" size="mini" :disabled="busy" @click="takeOver(row)">转人工</el-button>
            <el-button v-else-if="row.state === 'QUEUED'" type="text" size="mini" :disabled="busy || !ready" @click="submit(row)">发起注册</el-button>
            <el-button v-if="['PENDING', 'REVIEW', 'SUBMITTING'].includes(row.state)" type="text" size="mini" :disabled="busy || !ready" @click="act(row, 'sync')">核对结果</el-button>
            <el-button v-if="row.state === 'LATE' || (row.state === 'QUEUED' && !['WAIT','CHECK'].includes(row.auto_state))" type="text" size="mini" :disabled="busy" @click="refund(row)">登记退款</el-button>
          </div>
          <div v-if="admin && row.detail && !mobile"><el-tooltip :content="row.detail"><el-button type="text" size="mini">查看说明</el-button></el-tooltip></div>
          <div v-if="!admin && row.documents && processing(row)">请留意补件通知</div>
          <div v-if="isLate(row)">{{ admin ? '已超时' : '请联系客服' }}</div>
          <div v-if="mobile && !portfolio && !admin"><el-button type="text" size="mini" @click="orderProgress(row)">订单进度</el-button></div>
          <template v-if="mobile && !admin && row.state === 'ACTIVE'">
            <div><el-button type="text" size="mini" @click="dnsOrder = row">DNS 管理</el-button></div>
            <div><el-button type="text" size="mini" @click="domainInfo(row)">域名详情</el-button></div>
          </template>
          <div v-if="mobile && row.state === 'UNPAID'"><el-button type="text" size="mini" :disabled="!canResume(row)" @click="resume(row)">{{ allowed.includes(row.payment_type) ? '继续支付' : '渠道已关闭' }}</el-button></div>
        </template>
      </el-table-column>
      <el-table-column v-if="!mobile && portfolio" label="到期时间" width="158" align="center">
        <template slot-scope="{row}">{{ row.expires_on ? row.expires_on.slice(0,10) : '查看域名详情' }}</template>
      </el-table-column>
      <el-table-column v-if="!mobile && !admin && !portfolio" label="支付时间" align="center" width="158">
        <template slot-scope="{ row }">{{ row.paid_at ? date(row.paid_at) : '—' }}</template>
      </el-table-column>
      <el-table-column v-if="!mobile && !portfolio" label="办理时限" align="center" width="158">
        <template slot-scope="{ row }">{{ processing(row) ? date(row.due_at) : '—' }}</template>
      </el-table-column>
      <el-table-column v-if="!mobile" label="操作" align="center" :width="admin ? 166 : 158" class-name="small-padding fixed-width">
        <template slot-scope="{ row }">
          <template v-if="admin">
            <el-button v-if="row.state === 'QUEUED' && ['WAIT','CHECK'].includes(row.auto_state)" type="text" size="mini" :disabled="busy" @click="takeOver(row)">转人工</el-button>
            <el-button v-else-if="row.state === 'QUEUED'" type="text" size="mini" :disabled="busy || !ready" @click="submit(row)">发起注册</el-button>
            <el-button v-if="['PENDING', 'REVIEW', 'SUBMITTING'].includes(row.state)" type="text" size="mini" :disabled="busy || !ready" @click="act(row, 'sync')">核对结果</el-button>
            <el-button v-if="row.state === 'LATE' || (row.state === 'QUEUED' && !['WAIT','CHECK'].includes(row.auto_state))" type="text" size="mini" :disabled="busy" @click="refund(row)">登记退款</el-button>
          </template>
          <el-button v-else-if="row.state === 'UNPAID'" type="text" size="mini" :disabled="!canResume(row)" @click="resume(row)">{{ allowed.includes(row.payment_type) ? '继续支付' : '渠道已关闭' }}</el-button>
          <template v-else-if="row.state === 'ACTIVE'">
            <el-button type="text" size="mini" @click="dnsOrder = row">DNS 管理</el-button>
            <el-button type="text" size="mini" @click="domainInfo(row)">域名详情</el-button>
          </template>
          <el-button v-else type="text" size="mini" @click="orderProgress(row)">订单进度</el-button>
        </template>
      </el-table-column>
    </el-table>
    <pagination v-if="(adminQueue || isList) && total > 0" class="svc-pagination" :total="total" :page="page" :limit="limit"
      :pager-count="mobile ? 5 : 7" :disabled="busy" @pagination="paginate" />

    <el-dialog v-if="!admin && (quote || purchaseOpen)" :title="quote ? '白云一级域名注册' : saved ? '编辑注册模板' : '新增注册模板'"
      :width="mobile ? '94%' : '660px'" :visible.sync="purchaseOpen" append-to-body :close-on-click-modal="false"
      custom-class="reg-dialog" top="5vh" @closed="clear">
      <el-form v-if="purchaseOpen" label-position="top" @submit.native.prevent>
        <div v-if="quote" class="reg-order">
          <strong>{{ quote.domain }}</strong> · 注册 {{ termPrice(quote.amount, quote.years) }}，续费参考 {{ termPrice(quote.renewal, quote.renewalYears) }}
          <p v-if="quote.trustee">使用注册商提供的当地代理联系人，注册价已包含代理费。</p>
          <el-alert v-if="quote.documents" title="注册商可能要求补交身份证明或资质文件，请留意邮箱并配合客服。审核可能超过 24 小时。" type="warning" :closable="false" />
        </div>
        <div v-if="quote && templates.length" class="reg-picker">
          <div class="reg-label"><b>注册模板</b><el-button v-if="saved" type="text" @click="selectTemplate('')">手动填写</el-button></div>
          <registration-picker :value="saved ? saved.id : ''" label="注册模板" :items="templateOptions"
            placeholder="选择已保存的模板" @change="selectTemplate" />
        </div>
        <p v-if="quote && boundTemplate && sameContact" class="reg-muted">
          {{ quote.trustee ? '此后缀需要当地代理，将随订单提交持有人资料。' : '将复用已同步的注册商联系人 ' + saved.sync.reference + '。' }}
        </p>
        <div v-if="compactContact" class="reg-summary">
          {{ contact.email }} · {{ contact.city }}
          <el-button type="text" @click="compactContact = false">查看或修改</el-button>
        </div>
        <template v-else>
          <el-input v-if="!quote" v-model.trim="templateName" placeholder="模板名称，如 个人常用" maxlength="32" prefix-icon="el-icon-postcard" />
          <p v-if="!quote && boundTemplate" class="reg-muted">
            {{ sameContact ? '仅改模板名称会保留同步状态。' : '保存后请重新提交新资料。已有域名和订单不会被修改。' }}
          </p>
          <registrant-fields :key="saved ? saved.id : 'new'" ref="holder" :value="contact" :account="account" :verified="!!identity" :manual-name="verifiedName !== null && !identity" @input="onContact" />
          <div v-if="quote" class="reg-save">
            <el-input v-model.trim="templateName" maxlength="32" placeholder="模板名称（选填）" />
            <el-button type="text" :disabled="busy" @click="saveTemplate">{{ saved ? '更新注册模板' : '保存为注册模板' }}</el-button>
          </div>
          <p v-if="quote && saved && !sameContact" class="reg-muted">修改仅用于本次订单。更新模板后可在模板页跟进审核。</p>
        </template>
        <template v-if="quote">
          <template v-for="(field,index) in quote.fields">
            <el-alert v-if="field.type === 'Label'" :key="index" :title="field.label" type="info" :closable="false" />
            <el-form-item v-else :key="field.key" :label="field.label" :required="field.required">
              <registration-picker v-if="field.options.length" :value="attributes[field.key]" :label="field.label"
                :items="attributeOptions(field)" placeholder="请选择" @change="$set(attributes,field.key,$event)" />
              <el-input v-else v-model.trim="attributes[field.key]" maxlength="256" placeholder="请按该后缀要求填写" />
            </el-form-item>
          </template>
          <el-form-item label="支付方式">
            <slot v-if="allowed.length" name="payment" :value="method" :choose="choose" :allowed="allowed" />
            <span v-else>暂无可用的支付方式</span>
          </el-form-item>
          <el-form-item label="注册确认">
            <el-checkbox v-model="consent">确认资料真实并同意提交</el-checkbox>
            <div>由 Domain Name API 办理，账单、技术和管理联系人同持有人。付款后预计 24 小时内办理，生效时间取决于注册商审核。查询不锁定域名，如被抢注将联系退款。</div>
          </el-form-item>
        </template>
      </el-form>
      <div v-if="purchaseOpen" slot="footer" class="dialog-footer">
        <el-button v-if="!quote" key="save-template" type="primary" :loading="busy" @click="saveTemplate">保存模板</el-button>
        <el-button v-else key="checkout" type="primary" :loading="busy" :disabled="!consent || !method" @click="buy">立即购买 ¥{{ formatAmount(quote.amount) }}</el-button>
        <el-button :disabled="busy" @click="purchaseOpen = false">取 消</el-button>
      </div>
    </el-dialog>

    <el-dialog v-if="detail" :title="detail.title" :visible="true" :width="mobile ? '94%' : '560px'" append-to-body custom-class="svc-detail" @close="detail = null">
      <el-alert v-if="detail.message" type="info" :title="detail.message" :closable="false" show-icon class="mb8" />
      <el-form label-width="105px" size="small">
        <el-form-item v-for="line in detail.lines" :key="line[0]" :label="line[0]">{{ line[1] || '—' }}</el-form-item>
      </el-form>
      <el-timeline v-if="detail.progress">
        <el-timeline-item v-for="step in detail.progress" :key="step[0]" :type="step[2]" :timestamp="step[1]">{{ step[0] }}</el-timeline-item>
      </el-timeline>
      <div slot="footer" class="dialog-footer"><el-button @click="detail = null">关 闭</el-button></div>
    </el-dialog>
    <component v-if="adminQueue || ops === 'catalog'" :is="ops === 'catalog' ? 'section' : 'el-dialog'"
      v-bind="ops === 'catalog' ? {} : { title:'一级域名后缀定价', visible:pricing, width:'min(94%, 820px)', top:'6vh', appendToBody:true }" @close="pricing = false">
      <template v-if="pricing || ops === 'catalog'">
        <el-alert v-if="admin" class="mb8" :closable="false" type="info" :title="catalogueTip" />
        <el-form size="small" :inline="true" @submit.native.prevent>
          <el-form-item>
            <el-input v-model.trim="suffixFilter" clearable prefix-icon="el-icon-search" placeholder="查找后缀，如 com 或 co.uk" @input="offerPage = 1" />
          </el-form-item>
          <el-form-item v-if="admin"><el-button icon="el-icon-refresh" :loading="busy" @click="syncCatalogue">同步目录与汇率</el-button></el-form-item>
          <el-form-item>共 {{ matches.length }} 项</el-form-item>
        </el-form>
        <el-table :data="visibleOffers" size="small" empty-text="没有匹配的后缀" :max-height="pricing ? 420 : null">
          <el-table-column label="后缀" min-width="85">
            <template slot-scope="{row}">
              <div>.{{ row.label || row.suffix }}</div>
              <div v-if="mobile && row.retail">{{ termPrice(row.retail, row.years) }}</div>
              <div v-if="mobile && row.maxUsd">采购 {{ row.maxUsd }} 美元</div>
              <div v-if="mobile && row.retail">续费参考 {{ termPrice(row.renewal, row.renewalYears) }}</div>
            </template>
          </el-table-column>
          <el-table-column v-if="!mobile" label="注册总价" align="center" min-width="133">
            <template slot-scope="{row}">{{ row.retail ? termPrice(row.retail, row.years) : '—' }}</template>
          </el-table-column>
          <el-table-column v-if="!mobile" label="续费参考" align="center" min-width="133">
            <template slot-scope="{row}">{{ row.retail ? termPrice(row.renewal, row.renewalYears) : '—' }}</template>
          </el-table-column>
          <el-table-column v-if="admin && !mobile" label="采购（美元）" align="center" width="120">
            <template slot-scope="{row}">{{ row.maxUsd || '—' }}</template>
          </el-table-column>
          <el-table-column label="操作" align="center" width="96">
            <template slot-scope="{row}">
              <span v-if="row.saleState !== 'OPEN'">{{ row.saleState === 'CLOSED' ? '上游停售' : '暂无报价' }}</span>
              <el-button v-else-if="admin" type="text" size="mini" :disabled="busy" @click="toggleOffer(row)">{{ row.enabled ? '下架' : '上架' }}</el-button>

            </template>
          </el-table-column>
        </el-table>
        <pagination v-if="matches.length" class="svc-pagination" :page.sync="offerPage" :limit.sync="offerLimit" :total="matches.length" :auto-scroll="false" />
      </template>
    </component>
  </div>
</template>

<script>
import request, { markIntentionalNavigation } from '@/utils/request'
import { formatAmount } from '@/utils/dnsr1Format'
import { holderName } from '@/utils/registrationAddress'
import ServiceOperations from './ServiceOperations'
import DomainDns from './DomainDns'
import AccountServiceNav from './AccountServiceNav'
import RegistrationPrices from './RegistrationPrices'
import RegistrationSearch from './RegistrationSearch'

import RegistrationTemplates from './RegistrationTemplates'
import RegistrationPicker from './RegistrationPicker'
import RegistrantFields from './RegistrantFields'

const states = { UNPAID: '待支付', QUEUED: '待发起注册', PENDING: '上游处理中', SUBMITTING: '提交中', REVIEW: '待核对', ACTIVE: '已注册', LATE: '付款待处理', REFUNDED: '已退款', EXPIRED: '订单已关闭' }
const availability = { UNAVAILABLE: '不可注册', UNKNOWN: '待确认', UNLISTED: '暂未上架', UNSUPPORTED: '暂不支持', HELD: '已有订单', DOCUMENTS: '需额外文件', PREMIUM: '溢价域名' }
function call(path, data, params, verb) {
  return request({ url: '/dnsr1/registration' + path, method: verb || (data ? 'post' : 'get'),
    data, params, timeout: 50000, headers: { repeatSubmit: false }, hideErrorMessage: true }).then(r => r.data)
}

export default {
  name: 'DomainRegistration',
  components: { ServiceOperations, RegistrationPicker, RegistrationTemplates, RegistrantFields, DomainDns, AccountServiceNav, RegistrationSearch, RegistrationPrices },
  props: { admin: Boolean, mobile: Boolean, verifiedName: { type: String, default: null } },
  data() {
    return { templates: [], reviews: [], templateName: '', contactReady: false, ready: false, loaded: false, busy: false, purchaseOpen: false, pricing: false, quote: null,
      query: '', results: [], searchMessage: '', retry: 0, timer: null, allowed: [], attributes: {}, detail: null,
      suggestions: null, identity: null, saved: null, compactContact: false, dnsOrder: null,
      contact: {}, method: '', consent: false, offers: [], orders: [], total: 0, page: 1, filter: 'open',
      now: 0, suffixFilter: '', offerPage: 1, offerLimit: 10, limit: 20,
      worklist: [['queued','待发起'], ['processing','受理中'], ['attention','需核对'], ['active','已注册']],
      mailStates: { WAIT:'等待发送或重试', SENT:'已发送', FAILED:'发送失败，请检查邮箱设置', OFF:'未启用' },
      autoStates: { WAIT:'等待发起', CHECK:'正在核对，请勿重复提交', MANUAL:'人工办理', SENT:'已发起' },
      record: null, summary: {}, loadError: '', keyword: '' }
  },
  watch: {
    verifiedName() { if (this.suggestions) this.prepareName() },
    // The account context can arrive after the dialog opens. Preserve saved and edited names.
    account(next, previous) {
      if (!this.purchaseOpen || this.saved || this.contact.firstName !== previous.firstName ||
          this.contact.lastName !== previous.lastName) return
      this.onContact({ ...this.contact, firstName: next.firstName, lastName: next.lastName })
    }
  },
  computed: {
    account() {
      const account = { ...this.suggestions }
      if (this.verifiedName === null) return account
      delete account.firstName
      delete account.lastName
      return { ...account, ...this.identity }
    },
    templateOptions() {
      return this.templates.map(t => ({ label: t.title + ' · ' + t.contact.lastName + ' ' + t.contact.firstName, value: t.id }))
    },
    ops() { return this.admin && this.$route.meta.ops },
    adminQueue() { return this.admin && (!this.ops || this.ops === 'queue') },
    section() { return this.admin ? 'admin' : (this.$route.meta.servicePage || 'search') },
    portfolio() { return this.section === 'domains' },
    isList() { return this.portfolio || this.section === 'orders' },
    returned() { return this.$route.query.registrationOrder },
    filters() {
      return this.portfolio ? [['ACTIVE', '全部域名'], ['expiring', '30 天内到期']]
        : [['all', '全部状态'], ['UNPAID', '待支付'], ['processing', '注册中'], ['ACTIVE', '已注册'],
          ['LATE', '付款待处理'], ['REFUNDED', '已退款'], ['EXPIRED', '订单已关闭']]
    },
    matches() {
      const term = this.suffixFilter.toLowerCase().replace(/^\./, '')
      if (!term) return this.offers
      const exact = o => o.suffix === term || o.label === term
      return this.offers.filter(o => o.suffix.includes(term) || (o.label && o.label.includes(term)))
        .sort((a, b) => Number(exact(b)) - Number(exact(a)))
    },
    visibleOffers() { return this.matches.slice((this.offerPage - 1) * this.offerLimit, this.offerPage * this.offerLimit) },
    catalogueTip() {
      const info = this.offers[0]
      return info ? '按 25% 毛利率定价，含通道费。美元汇率 ' + info.fx + '，费率 ' + info.fee + '%。上次同步 ' + this.date(info.syncedAt)
        : '暂无目录，请同步注册商报价。'
    },
    available() { return this.ready && this.offers.some(o => o.saleState === 'OPEN') && !!this.allowed.length },
    tip() {
      if (this.returned === 'pending') return '暂未确认本次付款，请刷新核对订单状态，勿重复支付。'
      if (this.returned && this.keyword === this.returned && this.filter === 'all' && !this.orders.some(r => r.order_no === this.returned && r.paid_at)) return '正在确认付款，请稍后刷新订单，勿重复支付。'
      if (this.orders.some(this.processing)) return '注册中，预计付款后 24 小时内完成。请留意邮箱并及时完成验证。'
      if (this.orders.some(r => r.state === 'LATE')) return '有订单在关闭后收到付款，请联系客服处理。'
      if (this.returned && this.orders.some(r => r.order_no === this.returned && r.state === 'ACTIVE')) return '域名已注册，请查收并完成注册商邮件验证。'
      return ''
    },
    boundTemplate() { return this.saved && this.saved.sync && this.saved.sync.status === 'SYNCED' },
    sameContact() { return this.saved && Object.keys(this.saved.contact).every(k => this.saved.contact[k] === this.contact[k]) }
  },
  created() {
    this.init()
    if (this.ops === 'queue') this.timer = setInterval(() => {
      if (this.loaded && !this.busy && !document.hidden && this.$el.isConnected &&
          !this.$el.querySelector('.el-table__expanded-cell, input:focus') && !document.querySelector('.el-message-box__wrapper')) this.load()
    }, 30000)
  },
  beforeDestroy() { clearInterval(this.timer) },
  methods: {
    call, formatAmount,
    tag(r) {
      if (r.state === 'ACTIVE') return 'success'
      if (r.state === 'LATE' || this.isLate(r)) return 'danger'
      if (this.processing(r) || r.state === 'UNPAID') return 'warning'
      return 'info'
    },
    showPrices() { this.suffixFilter = ''; this.offerPage = 1; this.pricing = true },
    termPrice(amount, years) { return amount == null ? '暂无报价' : '¥' + formatAmount(amount) + ' / ' + years + ' 年' },
    init() {
      this.loadError = ''
      if (this.admin && !this.adminQueue && this.ops !== 'catalog') return
      if (this.section === 'whois') return
      if (this.section === 'template') return this.run(() => this.profile())
      if (!this.admin) {
        const status = this.$route.query.status
        this.filter = this.filters.some(f => f[0] === status) ? status : this.filters[0][0]
        if (this.section === 'orders' && /^REG[A-Za-z0-9]+$/.test(this.returned)) this.keyword = this.returned
      }
      this.load()
    },
    pickSuffix(row) {
      this.$router.push({ path: '/account/registration/search', query: { suffix: row.suffix } })
    },
    async prepareName() {
      const name = this.verifiedName
      this.identity = null
      if (name === null) return
      let result
      try { result = await holderName(name) } catch (_) { result = null }
      if (this.verifiedName !== name || this._isDestroyed) return
      this.identity = result
    },
    async profile() {
      const data = await call('/profile')
      this.suggestions = data.account || {}
      await this.prepareName()
      this.contactReady = data.contactReady === true
      this.templates = data.templates || []
      this.reviews = data.reviews || []
      if (this.quote) {
        const selected = this.$route.query.template
        this.selectTemplate(selected || (this.templates.length === 1 ? this.templates[0].id : ''))
        this.purchaseOpen = true
      }
      this.loaded = true
    },
    setContactStatus({ id, version, sync }) {
      const current = this.templates.find(t => t.id === id && t.version === version)
      if (current) this.$set(current, 'sync', sync)
    },
    editTemplate(item) {
      this.selectTemplate(item ? item.id : '')
      this.purchaseOpen = true
    },
    attributeOptions(field) {
      return [{ label: '清空选择', value: '' }, ...field.options.map(value => ({ label: value, value }))]
    },
    selectTemplate(id) {
      this.saved = this.templates.find(t => t.id === id) || null
      this.templateName = this.saved ? this.saved.title : ''
      this.contact = { ...(this.saved ? this.saved.contact : this.account) }
      this.compactContact = !!this.quote && !!this.saved
      this.consent = false
    },
    onContact(next) {
      if (Object.keys(next).some(k => next[k] !== this.contact[k])) this.consent = false
      this.contact = next
    },
    async saveTemplate() {
      const contact = this.$refs.holder.validate()
      if (!contact) return
      const title = this.templateName || (contact.lastName + ' ' + contact.firstName + ' · ' + contact.country).slice(0,32)
      return this.run(async () => {
        const previous = this.saved
        // The API binds version to a primitive long, including on first save.
        const ref = previous ? { id: previous.id, version: previous.version } : { version: 0 }
        const item = await call('/profile/templates', { ...ref, title, contact }).catch(error => {
          if (error && error.response && error.response.status === 400) {
            throw new Error('模板未保存，提交格式有误。请先保留已填资料，再刷新页面重试。')
          }
          throw error
        })
        this.templates = [item, ...this.templates.filter(t => t.id !== item.id)]
        if (previous && Object.keys(contact).every(k => previous.contact[k] === contact[k])) {
          this.reviews = this.reviews.map(r => r.id === item.id && r.version === previous.version ? { ...r, version: item.version } : r)
        }
        if (this.quote) this.selectTemplate(item.id)
        else this.purchaseOpen = false
        this.$message.success('注册模板已保存')
      })
    },
    async removeTemplate(item) {
      try { await this.$confirm('删除「' + item.title + '」只会删除本站模板，不会删除注册商已有的联系人，也不会影响域名或订单。', '删除注册模板', { type: 'warning', confirmButtonText: '确认删除' }) } catch (_) { return }
      return this.run(async () => {
        await call('/profile/templates/' + item.id, null, { version: item.version }, 'delete')
        this.templates = this.templates.filter(t => t.id !== item.id)
        this.reviews = this.reviews.filter(r => r.id !== item.id)
        this.$message.success('注册模板已删除')
      })
    },
    clear() {
      this.contact = {}
      if (this.quote) { this.suggestions = null; this.identity = null; this.templates = []; this.reviews = [] }
      this.saved = null
      this.quote = null
      this.attributes = {}
      this.consent = false
      this.compactContact = false
    },
    applyMethods(list) {
      this.allowed = ['alipay', 'wxpay', 'qqpay'].filter(m => Array.isArray(list) && list.includes(m))
      if (!this.allowed.includes(this.method)) this.method = this.allowed[0] || ''
    },
    canResume(r) { return !this.busy && this.ready && this.allowed.includes(r.payment_type) },
    choose(method) { if (this.allowed.includes(method)) this.method = method },
    date(ms) { return new Date(Number(ms) + 28800000).toISOString().slice(0, 16).replace('T', ' ') },
    processing(r) { return ['QUEUED', 'SUBMITTING', 'PENDING', 'REVIEW'].includes(r.state) },
    isLate(r) { return this.processing(r) && r.due_at <= this.now },
    status(r) { return !this.admin && this.processing(r) ? '注册中' : states[r.state] },
    async run(fn) {
      if (this.busy) return
      this.busy = true
      try { await fn() } catch (e) {
        const message = typeof e === 'string' ? e : (e && e.message && !e.config ? e.message : '操作未确认，请刷新后重试。')
        if (!this.admin && !this.loaded && this.section !== 'whois') this.loadError = message
        else this.$message.error(message)
      } finally { this.busy = false }
    },
    async read(page, limit = this.limit) {
      const params = { page, filter: this.filter, pageSize: limit, keyword: this.keyword }
      params.view = this.admin ? ({ queue:'orders', catalog:'prices' })[this.ops] || 'all' : this.section
      const data = await call(this.admin ? '/admin' : '/me', null, params)
      Object.assign(this, { page, limit, orders: data.orders, offers: data.offers, ready: data.ready, total: data.total,
        now: data.now, loaded: true, summary: data.summary || {}, loadError: '' })
      this.applyMethods(data.paymentMethods)
    },
    load(page = this.page, limit = this.limit) { return this.run(() => this.read(page, limit)) },
    paginate({page, limit}) { return this.load(limit === this.limit ? page : 1, limit) },
    resetFilters() { this.keyword = ''; this.filter = this.filters[0][0]; this.load(1) },
    resetResults() { this.results = []; this.searchMessage = '' },
    hitText(row) {
      if (row.state === 'AVAILABLE') return row.exact ? '可注册' : '推荐注册'
      return availability[row.state] || '待确认'
    },
    search({ query, batch }) {
      if (this.busy || !query || this.retry) return
      this.resetResults()
      return this.run(async () => {
        let data
        try { data = await call('/search', null, { query, batch }) } catch (e) {
          this.searchMessage = e && e.message && !e.config ? e.message : '查询暂不可用，请稍后重试'
          return
        }
        this.results = data.results
        if (data.retrySeconds > 0) {
          this.retry = data.retrySeconds
          this.searchMessage = '上游查询频繁，请稍后重试。'
          clearInterval(this.timer)
          this.timer = setInterval(() => {
            if (--this.retry <= 0) clearInterval(this.timer)
          }, 1000)
        } else if (this.results.some(r => r.state === 'UNKNOWN')) {
          this.searchMessage = '部分域名暂未取得结果，请稍后重试。'
        } else if (!this.results.length) this.searchMessage = '暂无上架后缀，可输入完整域名查询 WHOIS。'
      })
    },
    lookupQuery() {
      const name = this.query.toLowerCase().replace(/\.$/, '')
      if (!name.includes('.')) {
        return this.$message.info('请填写完整域名，如 example.com')
      }
      return this.whois(name)
    },
    whois(domain) {
      return this.run(async () => {
        const data = await call('/whois', null, { domain })
        const message = data.state === 'NOT_FOUND' ? '未查询到公开注册记录，能否购买以注册商实时查询为准。'
          : data.state === 'UNSUPPORTED' ? '暂不支持此后缀的在线 WHOIS 查询。' : ''
        const record = { title: 'WHOIS · ' + domain, message, lines: message ? [] : [
          ['注册商', data.registrar], ['注册时间', data.registered], ['到期时间', data.expires],
          ['域名状态', data.statuses.join('、')], ['DNS 服务器', data.nameservers.join('、')]
        ] }
        if (this.section === 'whois') this.record = record
        else this.detail = record
      })
    },
    orderProgress(row) {
      const progress = [['订单已创建', this.date(row.created_at), 'success']]
      if (row.paid_at) progress.push(['已确认付款', this.date(row.paid_at), 'success'])
      const notes = {
        UNPAID: '请在下单后 30 分钟内完成支付。',
        EXPIRED: '支付期限已过，如需注册请重新查询。',
        ACTIVE: '请查收注册商邮件并完成验证。',
        LATE: '付款时订单已关闭，请联系客服核对。', REFUNDED: '已核对退款。'
      }
      const expected = this.processing(row) && row.due_at ? '预计 ' + this.date(row.due_at) + ' 前完成' : ''
      progress.push([this.status(row), row.completed_at ? this.date(row.completed_at) : expected, this.tag(row)])
      this.detail = { title: '订单进度 · ' + row.domain_name, progress,
        message: notes[row.state] || (this.isLate(row) ? '已超出预计时间，请联系客服。'
          : row.documents ? '注册商可能需要补充材料，请留意邮件。' : '请留意注册商邮件，完成注册后即可管理 DNS。'),
        lines: [['订单号', row.order_no], ['订单金额', this.termPrice(row.amount, row.years_count)]] }
    },
    domainInfo(row) {
      return this.run(async () => {
        const d = await call('/orders/' + row.order_no + '/info')
        const flag = v => v == null ? '—' : v ? '已开启' : '已关闭'
        this.detail = { title: '域名详情 · ' + d.name, lines: [
          ['注册状态', d.status], ['到期时间', d.expiration], ['DNS 服务器', d.nameservers.join('、')],
          ['转移锁', flag(d.locked)], ['隐私保护', flag(d.privacy)], ['续费模式', d.renewalMode]
        ] }
      })
    },
    open(row) {
      if (!row.amount || !this.available) return
      return this.run(async () => {
        let quote
        try { quote = await call('/quote', null, { domain: row.domain }) } catch (e) {
          this.resetResults()
          this.searchMessage = e && e.message && !e.config ? e.message : '未能确认注册要求，请稍后重试'
          return
        }
        this.applyMethods(quote.paymentMethods)
        if (!this.allowed.length) throw new Error('暂时没有可用支付方式')
        this.quote = quote
        this.consent = false
        this.attributes = {}
        await this.profile()
      })
    },
    pay(result) {
      if (!/^https?:\/\//i.test(result.payUrl)) throw new Error('支付地址异常，请联系平台')
      markIntentionalNavigation()
      window.location.assign(result.payUrl)
    },
    async buy() {
      const contact = this.compactContact ? this.contact : this.$refs.holder.validate()
      if (!contact) return
      return this.run(async () => {
        if (!this.quote || !this.consent || !this.allowed.includes(this.method)) return
        const { domain, amount, renewal, fields, years, trustee, documents } = this.quote
        const missing = fields.find(f => f.required && !this.attributes[f.key])
        if (missing) return this.$message.warning('请补充' + missing.label)
        this.pay(await call('/orders', { domain, amount, renewal, years, trustee, documents, contact,
          template: this.sameContact ? { id: this.saved.id, version: this.saved.version } : null,
          attributes: this.attributes, consent: true, paymentType: this.method }))
      })
    },
    resume(r) {
      if (!this.canResume(r)) return
      return this.run(async () => this.pay(await call('/orders/' + r.order_no + '/pay', {})))
    },
    syncCatalogue() {
      return this.run(async () => {
        const message = await call('/admin/sync-catalogue', {})
        await this.read(this.page)
        this.offerPage = 1
        this.$message.success(message)
      })
    },
    async toggleOffer(row) {
      const action = row.enabled ? '下架' : '上架'
      try {
        await this.$confirm('确认' + action + ' .' + row.suffix + ' ？后续同步会保留本次设置。', '后缀定价', { confirmButtonText: '确认' + action, type: 'warning' })
      } catch (_) { return }
      return this.run(async () => {
        await call('/admin/offer', { suffix: row.suffix, enabled: !row.enabled })
        await this.read(this.page)
        this.$message.success('后缀商品已保存')
      })
    },
    async takeOver(row) {
      try {
        await this.$confirm('将 ' + row.domain_name + ' 转交人工办理。确认接手成功后才能另行安排退款或注册。','暂停本单自动办理',{ confirmButtonText:'确认接手',type:'warning' })
      } catch (_) { return }
      return this.act(row, 'manual')
    },
    async submit(r) {
      try {
        await this.$confirm('将向上游提交 ' + r.domain_name + ' 的 ' + r.years_count + ' 年注册，预计扣款 ' + r.cost_usd + ' 美元。请确认上游余额充足。', '确认发起注册', { confirmButtonText: '提交注册', type: 'warning' })
      } catch (_) { return }
      return this.act(r, 'submit')
    },
    async refund(r) {
      try {
        const { value } = await this.$prompt('仅在上游未注册且已通过原渠道退款后填写。此操作不会发起转账。', '登记实际退款流水号', { inputPattern: /^[A-Za-z0-9._-]{4,100}$/, inputErrorMessage: '请输入有效的流水号' })
        return this.act(r, 'refund-record', { reference: value })
      } catch (_) {}
    },
    act(r, action, data = {}) {
      return this.run(async () => {
        let msg
        try { msg = await call('/admin/' + r.order_no + '/' + action, data) } finally { await this.read(this.page) }
        this.$message.success(msg)
      })
    }
  }
}
</script>
