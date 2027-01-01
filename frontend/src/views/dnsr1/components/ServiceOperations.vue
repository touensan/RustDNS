<template>
  <div class="svc-ops">
    <nav class="svc-nav" :class="'ops-' + group.path" :aria-label="group.label">
      <router-link v-for="tab in group.items" :key="tab[0]" :to="'/' + group.path + '/' + tab[0]" :class="{'is-current': tab[0] === section}">
        <i :class="'el-icon-' + tab[3]" /> {{ tab[1] }}
      </router-link>
    </nav>
    <div v-if="section !== 'queue'" class="svc-heading">
      <div><h2>{{ title }}</h2><p>{{ intro[section] }}</p></div>
      <el-button v-if="['supplier','nodes','projects'].includes(section)" size="small" icon="el-icon-refresh" :loading="busy" @click="load()">刷新</el-button>
    </div>
    <el-alert v-if="error" :title="error" type="error" show-icon :closable="false" />
    <template v-if="section === 'projects' && loaded">
      <div class="svc-stats">
        <button v-for="stat in stats" :key="stat[0]" :class="{selected: filter === stat[0]}" @click="filter = stat[0]; load(1)">
          {{ stat[1] }}<b>{{ summary[stat[2] || stat[0]] || 0 }}</b>
        </button>
      </div>
      <form class="ops-query" @submit.prevent="load(1)">
        <el-input v-model.trim="keyword" placeholder="域名、用户名或用户 ID" clearable prefix-icon="el-icon-search" @clear="load(1)" />
        <el-select v-model="area" @change="load(1)">
          <el-option label="全部区域" value="" /><el-option label="国内节点" value="cn" /><el-option label="海外节点" value="de" />
        </el-select>
        <el-select v-model="filter" @change="load(1)"><el-option v-for="s in stats" :key="s[0]" :label="s[1]" :value="s[0]" /></el-select>
        <el-button type="primary" native-type="submit">查询</el-button>
      </form>
      <div v-loading="busy">
        <div v-for="row in items" :key="row.id" class="ops-site">
          <div>
            <strong>{{ row.fqdn }}</strong>
            <p>{{ row.user_name || '账号' }} · ID {{ row.user_id }} · {{ row.region === 'cn' ? '国内' : '海外' }} · {{ size(row.live_size) }}</p>
            <p v-if="row.reason">暂停原因　{{ row.reason }}</p>
            <p v-if="row.last_error" class="reg-warn">{{ row.last_error }} · 已重试 {{ row.attempts }} 次</p>
          </div>
          <div>
            <el-tag :type="tone(row)" size="small">{{ stage(row) }}</el-tag>
            <p>{{ date(row.updated_at) }}</p>
          </div>
          <div class="ops-buttons">
            <template v-if="row.held_at">
              <el-button v-if="row.state === 'SAVED' && row.has_index && !Number(row.detached)" type="text" @click="ask(row,'restore')">恢复发布</el-button>
              <el-button type="text" :disabled="row.state === 'SUSPENDING'" @click="ask(row,'release')">解除限制</el-button>
            </template>
            <el-button v-else-if="!Number(row.detached) && ['LIVE','SAVED','READY','FAILED','STOPPED','REJECTED'].includes(row.state)" type="text" class="reg-danger" @click="ask(row,'hold')">暂停托管</el-button>
            <el-button v-if="!['OFFLINE','STORED'].includes(row.state)" type="text" @click="ask(row,'retry')">立即核对</el-button>
            <el-button type="text" @click="history(row)">操作记录</el-button>
          </div>
        </div>
        <div v-if="!items.length" class="svc-empty">没有匹配的托管站点</div>
      </div>
      <pagination v-if="total" class="svc-pagination" :total="total" :page="page" :limit="limit" @pagination="paginate" />
    </template>
    <template v-if="loaded && (section === 'supplier' || section === 'nodes')">
      <el-alert v-if="!writable" type="warning" title="应用尚无专用配置目录，请按搭建指南完成初始化。现有私有配置仍可读取。" :closable="false" />
      <el-alert v-if="paused" type="warning" :closable="false" title="服务环境未就绪，请检查运行模式和外部调用开关。" />
    </template>
    <div v-if="section === 'supplier' && loaded" class="ops-config">
      <el-form label-position="top" autocomplete="off" @submit.native.prevent>
        <div class="svc-row"><h3>Domain Name API</h3><el-tag :type="settings.configured ? 'success':'info'" size="small">{{ settings.configured ? '已配置' : '待配置' }}</el-tag></div>
        <el-form-item label="经销商编号"><el-input v-model.trim="settings.resellerId" placeholder="Reseller ID" /></el-form-item>
        <el-form-item label="注册商 API 密钥"><el-input v-model.trim="settings.apiKey" type="password" autocomplete="new-password" :placeholder="settings.configured ? '已设置，留空保留原密钥' : '仅用于服务器对接注册商'" /></el-form-item>
        <el-form-item label="主站地址"><el-input v-model.trim="settings.publicUrl" placeholder="https://dns.example.com" /><p>支付通知和回跳使用此地址，请填写对外提供服务的 HTTPS 主站。</p></el-form-item>
        <el-form-item label="注册时使用的 DNS 服务器"><el-input v-model.trim="settings.nameServers" placeholder="ns1.example.com,ns2.example.com" /><p>填写两个不同的主机名，以英文逗号分隔。只对新订单生效。</p></el-form-item>
      </el-form>
      <div>
        <h3>收款后怎么办</h3>
        <div class="ops-toggle"><el-switch v-model="settings.notifyPaid" active-text="邮件提醒管理员" /></div>
        <p>在「系统配置 → 网站配置 → 邮箱」设置 SMTP 和管理员收件地址。仅提醒新收款，发送失败会重试，订单详情可查看结果。</p>
        <div class="ops-toggle"><el-switch v-model="settings.automatic" active-text="自动发起注册" /></div>
        <p>默认人工办理。开启后只处理保存配置后新建并收款的普通订单。需材料、当地代理、额外资料或超限的订单留给人工。</p>
        <el-form v-if="settings.automatic" label-position="top" @submit.native.prevent>
          <el-form-item label="自动办理单笔实付上限（元）"><el-input-number v-model="settings.autoLimit" :min="0.01" :max="999999.99" :precision="2" controls-position="right" /></el-form-item>
        </el-form>
        <el-button v-if="autoLive" type="danger" plain size="small" :loading="busy" @click="stop">立即停止自动办理</el-button>
        <div class="ops-note"><strong>首次接入</strong><p>先在注册商后台授权本站出口 IP，完成连接测试后保存。再到「后缀定价」同步目录，检查上架和易支付设置。需要退款时请先将自动办理中的订单转人工。结果不确定的订单只核对，不重复购买。</p></div>
      </div>
    </div>
    <div v-if="section === 'supplier' && loaded" class="ops-buttons ops-bottom">
      <el-button :loading="busy" :disabled="paused" @click="saveSupplier(false)">测试连接</el-button>
      <el-button type="primary" :disabled="paused || !writable" :loading="busy" @click="saveSupplier(true)">验证并保存</el-button>
    </div>
    <div v-if="section === 'nodes' && loaded" class="ops-config">
      <el-form v-for="n in items" :key="n.region" autocomplete="off" label-position="top" @submit.native.prevent>
        <div class="svc-row"><h3>{{ n.region === 'domestic' ? '国内节点' : '海外节点' }}</h3>
          <el-tag :type="n.online ? 'success' : 'info'" size="small">{{ n.online ? '在线' : n.hasCredential ? '未连接' : '待接入' }}</el-tag>
        </div>
        <p v-if="n.online">{{ n.sites }} 个站点 · 已用 {{ size(n.bytes) }} · 本次启动以来回源 {{ n.requests }} 次</p>
        <p v-else>请检查 HTTPS 证书、出口白名单和节点运行状态。</p>
        <el-form-item label="管理域名"><el-input v-model.trim="n.host" placeholder="如 origin.example.com，无需 https://" /></el-form-item>
        <el-form-item label="回源公网 IPv4"><el-input v-model.trim="n.address" placeholder="需与管理域名的 A 记录一致" /></el-form-item>
        <el-form-item label="节点控制密钥"><el-input v-model.trim="n.secret" type="password" autocomplete="new-password" :placeholder="n.hasCredential ? '留空保留，更换地址时须重新填写' : '安装节点后取得的 64 位密钥'" /></el-form-item>
        <div class="ops-buttons">
          <el-button :loading="busy" :disabled="paused" @click="saveNode(n,false)">测试连接</el-button>
          <el-button type="primary" :disabled="paused || !writable" :loading="busy" @click="saveNode(n,true)">验证并保存</el-button>
        </div>
      </el-form>
    </div>
    <whiteyun-pages-settings v-if="section === 'limits'" />
    <div v-if="section === 'install'" class="ops-guide">
      <article v-for="(step,i) in guide" :key="step[0]">
        <b>{{ i+1 }}</b><div><h3>{{ step[0] }}</h3><p>{{ step[1] }}</p><code v-if="step[2]">{{ step[2] }}</code>
        <router-link v-if="step[3]" :to="step[3]">{{ step[4] }} <i class="el-icon-right" /></router-link></div>
      </article>
    </div>
    <el-dialog v-if="target" :visible="true" :title="action ? actions[action][0] : '操作记录'" width="min(94%, 490px)" append-to-body :close-on-click-modal="false" @close="target = null">
      <strong>{{ target.fqdn }}</strong>
      <template v-if="action">
        <p>{{ actions[action][1] }}</p>
        <el-input v-model.trim="reason" type="textarea" :rows="3" placeholder="填写操作原因，便于交接和复核" maxlength="200" show-word-limit />
      </template>
      <template v-else>
        <p v-if="!records.length">暂无人工操作记录</p>
        <p v-for="(entry,i) in records" :key="i">{{ date(entry.created_at) }} · 管理员 {{ entry.actor }} · {{ actions[entry.action_name][0] }}<br>{{ entry.reason }}</p>
      </template>
      <div slot="footer">
        <el-button @click="target = null">{{ action ? '取消' : '关闭' }}</el-button>
        <el-button v-if="action" :type="action === 'hold' ? 'danger' : 'primary'" :loading="busy" :disabled="!reason" @click="intervene">确认{{ actions[action][0] }}</el-button>
      </div>
    </el-dialog>
  </div>
</template>
<script>
import request from '@/utils/request'
import { adminServices } from '@/utils/accountServices'
import WhiteyunPagesSettings from '../config/components/WhiteyunPagesSettings'

function api(path, method = 'get', data, params) {
  return request({ url: '/dnsr1/' + path, method, data, params, timeout: 35000,
    headers: { repeatSubmit: false }, hideErrorMessage: true }).then(r => r.data)
}
const supplier = 'registration/admin/settings'
const projects = 'pages/admin/projects'
export default {
  name: 'ServiceOperations', components: { WhiteyunPagesSettings },
  props: { section: String, date: Function },
  data() {
    return {
      busy: false, loaded: false, settings: {}, writable: false, paused: false, autoLive: false, items: [], summary: {},
      error: '', filter: 'all', area: '', keyword: '', limit: 20, page: 1, total: 0, target: null, action: '', records: [], reason: '',
      stats: [['all','全部站点','total'],['live','在线'],['held','平台暂停'],['abnormal','异常']],
      actions: {
        hold: ['暂停托管','暂停公开访问并保留文件，限制用户和 API 再次发布。节点确认后生效。'],
        release: ['解除限制','允许用户再次发布，保留文件不会自动上线。'],
        restore: ['恢复发布','解除限制并将保留版本重新送审。只有通过审核和访问检查后才会上线。'],
        retry: ['立即核对','安排后台重新核对当前状态，不会跳过审核。']
      },
      intro: {
        projects: '管理用户托管的站点。处理投诉前，请核实域名、账号和当前版本。',
        supplier: '填写站长自己的上游账号。平台不会向用户开放注册商密钥。',
        catalog: '同步注册商目录和汇率，核对采购成本、年限和售价，按后缀管理上架状态。',
        nodes: '分别接入两区的 Rust 节点。测试只检查连接和区域，保存后才会生效。',
        limits: '根据节点容量和审核能力设置用户发布限额。',
        install: '使用发行包内的程序和安装工具，无需源码。先准备主站，再分别接入两个区域。'
      },
      guide: [
        ['初始化主站','在 Linux 主站安装增量数据库脚本后，使用发行包内的初始化工具创建专用目录。末尾填写实际服务名。','sudo bash setup-services.sh spring_DNSR1'],
        ['准备两台节点','使用 x86_64 Linux、宝塔 Nginx 和各自的 HTTPS 证书。分别创建直连的 A 记录，管理地址只允许主站出口访问。国内填 cn，海外填 de。'],
        ['安装预编译程序','把节点包放到对应服务器，进入包目录执行下方命令。按提示填写区域、管理域名及主站出口 IP。密钥保存在节点的 /etc/whiteyun-pages/node.key，仅交给平台管理员。','sudo bash setup-node.sh'],
        ['验证回源','在节点配置输入域名、IPv4 和控制密钥，分别测试再保存。若连接失败，请核对区域、证书、白名单和密钥。','systemctl status whiteyun-pages','/hosting-admin/nodes','打开节点配置'],
        ['开放托管','在网站配置检查 DNS、CDN 和内容审核服务。两个节点在线后，再设置限额并开启发布。先用自己的测试域名验证。','','/hosting-admin/limits','设置发布限制'],
        ['接入域名注册','设置易支付和通知邮箱，再填写注册商账号。建议先人工办理，核实支付回调、采购费用及上游订单后，再按需开启自动办理。','','/registration-admin/supplier','打开注册商设置']
      ]
    }
  },
  computed: {
    group() { return adminServices.find(g => g.items.some(i => i[0] === this.section)) },
    title() { return this.group.items.find(i => i[0] === this.section)[1] }
  },
  created() {
    this.load()
    if (this.section === 'projects') this.timer = setInterval(() => {
      if (this.loaded && this.items.some(r => r.state === 'SUSPENDING') && !this.target &&
          !this.busy && !document.hidden && this.$el.isConnected && !this.$el.querySelector('input:focus')) this.load()
    }, 5000)
  },
  beforeDestroy() { clearInterval(this.timer) },
  methods: {
    size(n) { return Number(n) > 999999 ? (n/1000000).toFixed(2) + ' MB' : Math.ceil(Number(n || 0)/1000) + ' KB' },
    tone(r) { return r.held_at || r.last_error ? 'warning' : r.state === 'LIVE' ? 'success' : 'info' },
    stage(r) {
      if (r.state === 'SUSPENDING') return '正在暂停'
      if (r.held_at) return '平台已暂停'
      return ({ LIVE:'在线', SAVED:'待发布', STORED:'保留文件', REJECTED:'未通过', READY:'待上传', OFFLINE:'离线',
        FAILED:'失败', STOPPED:'停止', REMOVING:'下线中', STORING:'保存中', VERIFY:'验证中' })[r.state] || '处理中'
    },
    async run(fn) {
      if (this.busy) return
      this.error = ''
      this.busy = true
      try { await fn() } catch (e) {
        this.error = e && e.response && e.response.data && e.response.data.msg || (typeof e === 'string' ? e : e && !e.config && e.message) || '暂未完成，请核对配置或稍后重试'
        if (this.target) this.$message.error(this.error)
      } finally { this.busy = false }
    },
    apply(d) {
      this.settings = { ...d, apiKey: '' }
      this.autoLive = d.automatic
      this.paused = d.paused
      this.writable = d.writable
    },
    async read(page = this.page, limit = this.limit) {
      if (this.section === 'projects') {
        const d = await api(projects,'get',null,{ page,pageSize:limit,filter:this.filter,keyword:this.keyword,area:this.area })
        Object.assign(this,{ items:d.items,summary:d.summary,total:d.total,page,limit })
      }
      if (this.section === 'supplier') this.apply(await api(supplier))
      if (this.section === 'nodes') {
        const d = await api('pages/settings')
        this.writable = d.writable
        this.paused = !d.ready
        this.items = d.nodes.map(n => ({ ...n, secret:'' }))
      }
      this.loaded = true
    },
    load(page) { return this.run(() => this.read(page)) },
    paginate({page,limit}) { this.run(() => this.read(limit === this.limit ? page : 1,limit)) },
    async saveSupplier(save) {
      const { revision,resellerId,publicUrl,nameServers,apiKey,automatic,autoLimit,notifyPaid } = this.settings
      if (save && automatic) {
        try { await this.$confirm('符合条件的新订单将直接向注册商提交并扣费，单笔实付不超过 ¥' + autoLimit + '。确认开启？','自动办理',{ type:'warning',confirmButtonText:'确认开启' }) } catch (_) { return }
      }
      this.run(async () => {
        const d = await api(supplier+(save ? '' : '/test'),save ? 'put':'post',{ revision,resellerId,publicUrl,nameServers,apiKey,automatic,autoLimit,notifyPaid })
        if (save) this.apply(d)
        this.$message.success(save ? '设置已保存' : '注册商连接成功，未保存配置')
      })
    },
    stop() {
      this.run(async () => {
        this.apply(await api(supplier+'/stop','post',{}))
        this.$message.success('自动办理已停止，已发出的注册请求仍需核对')
      })
    },
    saveNode(n,save) {
      const { host,address,secret,revision } = n
      const region = n.region === 'domestic' ? 'cn' : 'de'
      this.run(async () => {
        await api('pages/admin/nodes/'+region+(save ? '' : '/test'),save ? 'put':'post',{ host,address,secret,revision })
        this.$message.success(save ? '节点配置已保存' : '节点连接和区域验证通过，尚未保存')
        if (save) {
          n.secret = ''
          const d = await api('pages/settings')
          Object.assign(n,d.nodes.find(t => t.region === n.region))
        }
      })
    },
    ask(row,action) { this.target=row; this.action=action; this.reason='' },
    history(row) {
      this.run(async () => { this.records=await api(projects+'/'+row.id+'/history'); this.ask(row,'') })
    },
    intervene() {
      const { id, revision } = this.target
      this.run(async () => {
        await api(projects+'/'+id,'post',{ revision, reason:this.reason, action:this.action })
        this.target=null
        this.$message.success('操作已记录，请核对最新状态')
        await this.read()
      })
    }
  }
}
</script>
