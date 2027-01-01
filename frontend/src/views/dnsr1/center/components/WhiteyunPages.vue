<template>
  <div v-loading="loading" class="whiteyun-pages" :class="{ 'svc-panel no-card-table': !account }">
    <account-service-nav v-if="!account" service="pages" />
    <el-alert v-if="notice" class="mb8" :title="notice" type="warning" show-icon :closable="false" />
    <template v-if="!account && section !== 'guide'">
      <div class="svc-heading">
        <h2>{{ titles[section] }}</h2>
        <div class="svc-actions">
          <router-link v-if="section === 'sites' || section === 'publish'" to="/account/records/list?tab=records"><i class="el-icon-plus" /> 添加域名</router-link>
          <el-button type="text" size="small" icon="el-icon-refresh" @click="refreshAll">刷新</el-button>
        </div>
      </div>
      <div v-if="storage && section === 'sites'" class="svc-stats">
        <button type="button" @click="statusFilter = 'all'"><i class="el-icon-monitor" />全部域名<b>{{ portal.projects.length }}</b></button>
        <button type="button" @click="statusFilter = 'LIVE'"><i class="el-icon-circle-check" />已发布<b>{{ liveCount }}</b></button>
        <button type="button" @click="statusFilter = 'attention'"><i class="el-icon-warning-outline" />待检查<b>{{ attentionCount }}</b></button>
        <router-link to="/account/pages/storage"><i class="el-icon-pie-chart" />空间用量<b>{{ bytes(storage.used) }}</b></router-link>
      </div>
      <div v-if="storage && section === 'storage'" class="svc-split">
        <div class="svc-sky">
          <h3>账号共用空间</h3>
          <div class="svc-storage"><b>{{ bytes(storage.used) }}</b> / {{ bytes(storage.limit) }}</div>
          <el-progress :stroke-width="8" :show-text="false" :percentage="Math.min(100, storage.reserved * 100 / storage.limit)" />
          <p>可用 {{ bytes(Math.max(0,storage.limit - storage.reserved)) }}<span v-if="storage.reserved > storage.used"> · 发布中预留 {{ bytes(storage.reserved - storage.used) }}</span></p>
        </div>
        <div class="svc-retained">
          <h3>未公开的文件 · {{ bytes(storage.storedBytes) }}</h3>
          <p>切回自有解析后，文件长期保留并占用空间。下方按大小列出本站文件夹，清理上一版后将无法回退。</p>
        </div>
      </div>
      <template v-if="section === 'publish' && portal.projects.length">
        <div class="svc-split">
          <section class="svc-sky">
            <h3>选择发布域名</h3>
            <el-select v-model="selectedId" size="medium" filterable placeholder="请选择托管域名" aria-label="发布域名">
              <el-option v-for="p in portal.projects" :key="p.id" :label="host(p)" :value="p.id" />
            </el-select>
            <template v-if="selected">
              <p><el-tag :type="tagType(selected.state)" size="mini">{{ states[selected.state] }}</el-tag>
                {{ regionName(selected.region) }} · CDN · 当前版本 {{ bytes(selected.bytes) }}</p>
              <p v-if="selected.error">{{ selected.error }}</p>
              <div class="svc-actions">
                <el-button type="primary" icon="el-icon-upload2" size="small" :disabled="!publishable(selected)" @click="openUpload(selected)">上传发布</el-button>
                <el-button size="small" icon="el-icon-folder-opened" @click="showFolder(selected)">管理文件</el-button>
              </div>
            </template>
          </section>
          <div class="svc-retained">
            <h3>发布前检查</h3>
            <p>支持目录或单个 HTML。目录根部需有 index.html，单次最多 {{ portal.maxMB }} MB、4096 个文件。</p>
            <p v-if="storage">账号还可用 {{ bytes(Math.max(0, storage.limit - storage.reserved)) }}。提交前会核算新旧版本占用。</p>
            <router-link to="/account/pages/guide">使用 CLI 部署 <i class="el-icon-right" /></router-link>
          </div>
        </div>
        <div v-if="selected" class="svc-guide-grid">
          <div><i class="el-icon-document-checked" /><h3>当前版本</h3>
            <p>{{ bytes(selected.bytes) }} · {{ states[selected.state] }}</p>
            <el-link v-if="selected.state === 'LIVE'" type="primary" :href="selected.url" target="_blank" rel="noopener noreferrer">访问网站 <i class="el-icon-top-right" /></el-link>
            <el-button v-if="selected.state === 'SAVED' && portal.enabled" type="text" @click="restore(selected)">恢复发布</el-button>
          </div>
          <div><i class="el-icon-refresh-left" /><h3>版本回退</h3>
            <p>{{ selected.canRollback ? '上一版 ' + bytes(selected.previousBytes) : '暂无可回退的版本' }}</p>
            <el-button v-if="canRevert(selected)" type="text" @click="rollback(selected)">回退到上一版</el-button>
          </div>
          <div><i class="el-icon-time" /><h3>域名有效期</h3>
            <p>{{ selected.expiresAt ? parseTime(selected.expiresAt) : '待确认' }}</p>
            <router-link to="/account/records/list?tab=records">管理解析 <i class="el-icon-right" /></router-link>
          </div>
        </div>
      </template>
      <div v-if="['sites','publish'].includes(section) && !loading && !portal.projects.length && !notice" class="svc-sky svc-start">
        <h3>发布第一个静态网站</h3>
        <p>在解析管理新建或修改解析，选择「白云 Pages」，再回来上传网站目录或单个 HTML 文件。</p>
        <div class="svc-actions">
          <el-button type="primary" size="small" @click="$router.push('/account/records/list?tab=records')">前往解析管理 <i class="el-icon-right" /></el-button>
          <router-link to="/account/pages/guide">部署指南</router-link>
        </div>
      </div>
      <whiteyun-pages-files v-if="section === 'files' || section === 'storage'" ref="files" :mobile="mobile" :projects="portal.projects" :storage="section === 'storage'" @changed="load(false, true)" />
      <div v-if="section === 'sites' && portal.projects.length" class="svc-filters svc-site-filters">
        <el-input v-model.trim="domainFilter" clearable prefix-icon="el-icon-search" size="small" placeholder="查找托管域名" aria-label="查找托管域名" />
        <el-select v-model="statusFilter" size="small" aria-label="发布状态">
          <el-option label="全部状态" value="all" />
          <el-option label="待检查" value="attention" />
          <el-option v-for="key in projectStates" :key="key" :label="states[key] || key" :value="key" />
        </el-select>
        <el-button type="text" size="small" icon="el-icon-refresh-left" @click="domainFilter = ''; statusFilter = 'all'">重置</el-button>
      </div>
    </template>
    <el-table v-if="!account && section === 'sites' && portal.projects.length" class="svc-table" :key="'projects-' + compact" :data="visibleProjects" row-key="id" aria-label="托管域名" empty-text="没有符合条件的托管域名">
      <el-table-column label="域名" :min-width="compact ? 128 : 220" :show-overflow-tooltip="!mobile">
        <template slot-scope="{ row }">
          <el-link v-if="row.state === 'LIVE'" type="primary" :style="mobile ? {display: 'block', whiteSpace: 'normal', textAlign: 'left', fontSize: '13px'} : null" :href="row.url" target="_blank" rel="noopener noreferrer">
            <span v-for="(part, index) in hostParts(row)" :key="index" :style="partStyle">{{ part }}</span> <i v-if="!mobile" class="el-icon-top-right" />
          </el-link>
          <span v-else><span v-for="(part, index) in hostParts(row)" :key="index" :style="partStyle">{{ part }}</span></span>
          <div style="font-size:12px;color:#606266;font-weight:400">{{ regionName(row.region) }} · CDN</div>
          <div v-if="compact">
            <el-tag :type="tagType(row.state)" size="mini">{{ states[row.state] || row.state }}</el-tag>
            <small v-if="row.bytes"> {{ bytes(row.bytes) }}{{ row.canRollback ? ' · 可回退' : '' }}</small>
            <div v-if="row.error">{{ row.error }}</div>
            <small v-if="!closed(row)" style="display:block;white-space:normal">{{ row.expiresAt ? '到期 ' + parseTime(row.expiresAt) : ' 有效期待确认' }}</small>
          </div>
        </template>
      </el-table-column>
      <el-table-column v-if="!compact" label="发布状态" align="center" width="154">
        <template slot-scope="{ row }">
          <el-tooltip :disabled="!row.error" :content="row.error || ''">
            <el-tag :type="tagType(row.state)" size="small">{{ states[row.state] || row.state }}</el-tag>
          </el-tooltip>
        </template>
      </el-table-column>
      <el-table-column v-if="!compact" label="当前版本" align="center" width="135">
        <template slot-scope="{ row }"><div>{{ row.bytes ? bytes(row.bytes) : '-' }}</div><small v-if="row.canRollback">可回退 · {{ bytes(row.previousBytes) }}</small></template>
      </el-table-column>
      <el-table-column v-if="!compact" label="域名到期时间" width="170" align="center">
        <template slot-scope="{ row }">{{ row.expiresAt ? parseTime(row.expiresAt) : closed(row) ? '-' : '待确认' }}</template>
      </el-table-column>
      <el-table-column label="操作" align="center" :width="compact ? 112 : 224">
        <template slot-scope="{ row }">
          <div class="svc-actions svc-site-actions">
            <el-button type="text" size="mini" @click="showFolder(row)">文件</el-button>
            <el-button v-if="publishable(row)" type="text" size="mini" :icon="compact ? '' : 'el-icon-upload2'" @click="openUpload(row)">{{ row.state === 'SAVED' ? '上传新版' : '发布' }}</el-button>
            <el-dropdown v-if="compact && !closed(row)" trigger="click" placement="bottom-end">
              <el-button type="text" size="mini">更多 <i class="el-icon-arrow-down" /></el-button>
              <el-dropdown-menu slot="dropdown">
                <el-dropdown-item v-if="row.state === 'SAVED' && portal.enabled" @click.native="restore(row)">恢复发布</el-dropdown-item>
                <el-dropdown-item v-if="canRevert(row)" @click.native="rollback(row)">回退到上一版</el-dropdown-item>
                <el-dropdown-item @click.native="remove(row)">{{ row.state === 'SAVED' ? '清除文件' : '下线网站' }}</el-dropdown-item>
              </el-dropdown-menu>
            </el-dropdown>
            <template v-else-if="!compact">
              <el-button v-if="row.state === 'SAVED' && portal.enabled" type="text" size="mini" @click="restore(row)">恢复发布</el-button>
              <el-button v-if="canRevert(row)" type="text" size="mini" icon="el-icon-refresh-left" @click="rollback(row)">回退</el-button>
              <el-button v-if="!closed(row)" type="text" size="mini" icon="el-icon-switch-button" @click="remove(row)">{{ row.state === 'SAVED' ? '清除文件' : '下线' }}</el-button>
            </template>
          </div>
        </template>
      </el-table-column>
    </el-table>
    <pagination v-if="!account && section === 'sites' && filteredProjects.length" class="svc-pagination"
      :total="filteredProjects.length" :page.sync="page" :limit.sync="limit" :pager-count="mobile ? 5 : 7" />
    <template v-if="account">
      <div class="wyp-key-status">
        <span>{{ keys.length ? keys.length + ' 把有效密钥' : '暂无有效密钥' }}</span>
        <el-button type="text" size="mini" icon="el-icon-refresh" @click="load()">刷新</el-button>
      </div>
      <div class="wyp-key-actions">
        <el-button type="primary" icon="el-icon-plus" @click="edit()">新建密钥</el-button>
        <el-button icon="el-icon-download" @click="downloadCli">下载 CLI</el-button>
        <el-button type="text" @click="help = true">使用指南</el-button>
      </div>
      <div v-for="row in keys" :key="row.id" class="wyp-key-row">
        <div class="wyp-key-label">
          <strong>{{ row.label }}</strong>
          <el-button type="text" size="mini" @click="edit(row)">编辑权限</el-button>
          <el-button type="text" size="mini" class="wyp-key-revoke" @click="revoke(row)">撤销</el-button>
        </div>
        <p v-if="row.id.startsWith('previous-')" class="wyp-existing">已有的解析接口继续有效。需要使用 CLI 或 Pages 时，点击「编辑权限」勾选并保存，继续使用原密钥。</p>
        <div>{{ scopeText(row) }}</div>
        <div class="wyp-key-permissions">
          <el-tag v-for="name in row.permissions" :key="name" size="mini" type="info">{{ labels[name] }}</el-tag>
          <span v-if="!row.permissions.length">未授权</span>
        </div>
        <small>{{ row.expiresAt ? '到期时间　' + parseTime(row.expiresAt) : '永久有效' }}</small>
      </div>
    </template>
    <el-dialog title="发布静态网站" :visible.sync="uploader" :width="mobile ? '94%' : '560px'" top="8vh" append-to-body
      :close-on-click-modal="false" :close-on-press-escape="!uploading" :show-close="!uploading" @closed="resetFiles">
      <div v-if="target">
        <div style="font-size:15px;overflow-wrap:anywhere;margin-bottom:8px"><b>{{ host(target) }}</b>　{{ regionName(target.region) }} · CDN</div>
        <p>选择构建后的目录，例如 dist。根目录需要 index.html。请勿上传源码仓库、密钥或个人资料。</p>
        <input ref="folder" type="file" webkitdirectory multiple hidden @change="pickFiles" />
        <input ref="single" type="file" accept=".html,.htm" hidden @change="pickFiles" />
        <el-button type="primary" plain size="small" icon="el-icon-folder-opened" :disabled="uploading" @click="$refs.folder.click()">选择目录</el-button>
        <el-button plain size="small" icon="el-icon-document" :disabled="uploading" @click="$refs.single.click()">单个 HTML</el-button>
        <div v-if="fileCount" style="line-height:24px;margin-top:12px;overflow-wrap:anywhere">
          <div>{{ folderName }} · {{ fileCount }} 个文件 · {{ bytes(totalBytes) }}</div>
          <div>发布后账号预计占用 {{ bytes(expected) }} / 100 MB</div>
          <el-alert v-if="!keepVersion && target.bytes" title="空间不足以同时保留两个版本，本次发布成功后无法回退。" type="warning" :closable="false" show-icon />
        </div>
        <div style="margin-top:16px">
          <el-checkbox v-model="spa" :disabled="uploading">单页应用（刷新子路由时打开首页）</el-checkbox>
        </div>
        <div style="margin:12px 0 0">
          <el-checkbox v-model="publishConsent" :disabled="uploading">确认所选文件均可公开访问</el-checkbox>
        </div>
        <p style="color:#606266">首次发布会自动开通 HTTPS。文件通过审核并完成 CDN 验证后，项目将显示为已发布。</p>
        <el-progress v-if="uploading" :percentage="progress" />
        <el-alert v-if="uploadError" type="error" :title="uploadError" :closable="false" />
      </div>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" :loading="uploading" :disabled="!fileCount || !publishConsent || expected > 100000000" @click="publish">确认发布</el-button>
        <el-button :disabled="uploading" @click="uploader = false">取消</el-button>
      </div>
    </el-dialog>
    <el-dialog :title="keyId ? '编辑密钥权限' : '新建密钥'" :visible.sync="editor" custom-class="wyp-grant"
      :width="mobile ? '94%' : '580px'" top="5vh" append-to-body :close-on-click-modal="false"
      :close-on-press-escape="!saving" :show-close="!saving" @closed="clearLink">
      <el-form v-if="editor" :model="form" label-width="100px" :label-position="mobile ? 'top' : 'right'" size="small" @submit.native.prevent>
        <el-form-item label="密钥名称" required>
          <el-input v-model.trim="form.label" maxlength="40" placeholder="例如，发布助手" autocomplete="off" />
        </el-form-item>
        <el-form-item label="有效期" required>
          <el-radio-group v-model="form.permanent" @change="clearExpiryError">
            <el-radio :label="true">永久有效</el-radio>
            <el-radio :label="false">自定义</el-radio>
          </el-radio-group>
          <div v-if="!form.permanent" class="wyp-expiry">
            <input v-model="form.until" class="el-input__inner" aria-label="到期时间" type="datetime-local" @input="clearExpiryError" :min="earliest" step="1" />
            <div class="wyp-expiry-options">
              <span>本地时间</span>
              <el-button v-for="days in [1, 7, 30]" :key="days" type="text" size="mini" @click="setDuration(days)">{{ days === 1 ? '24 小时' : days + ' 天' }}</el-button>
            </div>
          </div>
        </el-form-item>
        <el-form-item label="域名范围" required>
          <el-radio-group v-model="form.allDomains">
            <el-radio :label="true">全部域名</el-radio>
            <el-radio :label="false">指定域名</el-radio>
          </el-radio-group>
          <el-select v-if="!form.allDomains" v-model="form.recordIds" multiple filterable placeholder="请选择已有域名" style="width:100%">
            <el-option v-for="r in portal.records" :key="r.recordId" :value="r.recordId" :label="r.fqdn" />
          </el-select>
          <div class="el-form-item__tip">{{ form.allDomains ? '包括以后新建的域名。' : '只能操作选中的已有域名，不能新增解析。' }}</div>
        </el-form-item>
        <el-form-item label="授权操作">
          <el-checkbox :value="all" :indeterminate="form.permissions.length > 0 && !all" @change="toggleAll">全选</el-checkbox>
          <div class="wyp-grant-groups">
            <div v-for="group in groups" :key="group.label">
              <strong>{{ group.label }}</strong>
              <el-checkbox-group v-model="form.permissions" class="wyp-actions-grid">
                <el-checkbox v-for="name in group.list" :key="name" :label="name" :title="descriptions[name]">{{ labels[name] }}</el-checkbox>
              </el-checkbox-group>
            </div>
          </div>
          <div v-if="form.permissions.includes('delete') || form.permissions.includes('unpublish')" class="el-form-item__tip">删除解析不可撤回。下线项目会清除托管文件。</div>
          <div v-if="keyId" class="el-form-item__tip">保存后立即生效，密钥本身不变。</div>
          <div v-if="form.permissions.some(p => ['create', 'resolve', 'renew'].includes(p))" class="el-form-item__tip">创建、修改和续费可能扣积分。请只授权给可信工具。</div>
        </el-form-item>
        <el-alert v-if="error" :title="error" type="error" :closable="false" class="mt10" />
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" :loading="saving" @click="save">{{ keyId ? '保存权限' : '生成密钥' }}</el-button>
        <el-button :disabled="saving" @click="editor = false">取消</el-button>
      </div>
    </el-dialog>
    <el-dialog title="密钥已生成" :visible="!!secret" :width="mobile ? '94%' : '540px'" append-to-body
      :close-on-click-modal="false" @close="secret = ''">
      <el-alert type="warning" title="密钥仅显示一次，请立即复制。请勿发送到聊天窗口或提交到项目。" :closable="false" show-icon />
      <el-input v-if="secret" ref="secret" :value="secret" class="mt10" type="password" readonly autocomplete="off" show-password>
        <el-button slot="append" icon="el-icon-document-copy" @click="copy">复制</el-button>
      </el-input>
      <p>在本机终端运行 <code>python3 baiyun.py pages login</code>，按提示粘贴密钥。</p>
      <div slot="footer"><el-button type="primary" @click="secret = ''">我已保存</el-button></div>
    </el-dialog>
    <component :is="inlineGuide ? 'section' : 'el-dialog'" v-if="inlineGuide || help"
      v-bind="inlineGuide ? { class: 'wyp-guide svc-guide' } : { title: '白云 Pages 使用指南', visible: help, width: mobile ? '94%' : '660px', top: '5vh', appendToBody: true, customClass: 'wyp-guide' }"
      @update:visible="help = $event" @closed="clearLink">
      <div v-if="inlineGuide" class="svc-heading">
        <h2>部署指南</h2>
        <div class="svc-actions">
          <router-link to="/account/profile?tab=api&section=cli">API 密钥</router-link>
          <el-button type="primary" plain size="small" icon="el-icon-download" @click="downloadCli">下载 CLI</el-button>
        </div>
      </div>
      <div ref="guide">
        <div class="wyp-guide-start">
          <h3>让 AI 帮你部署</h3>
          <p>在项目里打开 AI 助手，复制下面的部署任务发给它。助手会先读文档，再帮你检查项目、配置域名和验证网址。</p>
          <el-button type="primary" icon="el-icon-document-copy" size="small" @click="copyGuide(deploymentPrompt)">复制给 AI</el-button>
          <a href="/whiteyun-pages/guide.html" target="_blank" rel="noopener">公开指南 <i class="el-icon-top-right" /></a>
        </div>
        <div v-if="manualCopy" class="wyp-manual">请长按复制这段内容<el-input type="textarea" :rows="4" readonly :value="manualCopy" /></div>
        <h4>1　先准备账号和密钥</h4>
        <p>到「个人中心 → API 密钥」新建密钥。默认永久有效，可限定域名、权限和期限。在自己的终端登录，请勿把密钥发给 AI。</p>
        <h4>2　选择域名和成品目录</h4>
        <p>在「解析管理」选择白云 Pages。每条解析都有同名文件夹。把构建好的文件放进去，确保根目录有 index.html。也可以让助手通过 CLI 创建解析，确认积分费用后再执行。</p>
        <h4>3　提交发布并检查网址</h4>
        <p>在「文件管理」点击「发布此目录」，或使用下面的命令。准备 Python 3.9 或以上版本，把 dist 和域名改成实际值。状态显示 LIVE 后打开网址检查页面。</p>
        <div v-for="cmd in commands" :key="cmd[0]" class="wyp-command">
          <span>{{ cmd[0] }}</span><el-button type="text" icon="el-icon-document-copy" @click="copyGuide(cmd[1])">复制</el-button>
          <code>{{ cmd[1] }}</code>
        </div>
        <h4>切换解析和释放空间</h4>
        <p>切回自己的 IP 或 CNAME 后，网站停止公开访问。文件长期保留，仍计入账号的 100 MB。在「文件管理」可以下载、删除文件、清理上一版或清空目录，无需修改解析。原解析切回后可重新审核发布。</p>
        <details><summary>可授权的全部操作</summary>
          <p v-for="name in portal.permissions" :key="name"><b>{{ labels[name] }} · {{ name }}</b><br>{{ descriptions[name] }}</p>
        </details>
        <p>仅发布公开静态测试页。请排除密钥、配置和隐私文件。正式运营前请核对接入与备案要求。</p>
      </div>
      <div v-if="!inlineGuide" slot="footer"><el-button @click="downloadCli">下载 CLI</el-button><el-button type="primary" @click="help = false">关闭</el-button></div>
    </component>
  </div>
</template>

<script>
import { pagesRequest } from '@/api/dnsr1/pages'
import WhiteyunPagesFiles from './WhiteyunPagesFiles.vue'
import AccountServiceNav from '../../components/AccountServiceNav'

const states = {
  STORING: '保存文件中', SAVED: '已保留 · 未发布', SUSPENDING: '暂停访问中', READY: '待首次发布', DNS: '配置域名和证书', PUBLISHING: '安全复核中', APPLYING: '同步文件中', ORIGIN: '检查源站',
  REFRESH: '刷新 CDN', VERIFY: '验证访问', LIVE: '已发布', BLOCKED: '暂停访问', FAILED: '发布待检查',
  REJECTED: '复核未通过', STOPPED: '已停止', OFFLINE: '已下线', REMOVING: '下线中', REMOVE_ORIGIN: '确认源站下线', REMOVE_EDGE: '确认 CDN 下线'
}
const labels = { dnsRead: '查询解析与积分', renew: '续费解析', delete: '删除解析', status: '查询状态', create: '创建解析', resolve: '修改解析', provision: '开通 HTTPS', deploy: '发布页面', rollback: '回退版本', unpublish: '下线项目', files: '管理文件' }
const descriptions = {
  dnsRead: '通过域名解析 API 查询积分、可用域名、套餐、解析类型和授权范围内的记录。',
  renew: '通过 API 续费选中的解析，按套餐扣积分。',
  delete: '通过 API 永久删除授权范围内的解析。请谨慎授予。',
  files: '查看和修改授权域名的文件。更新线上网站还需要发布权限，清空或清理上一版还需要下线权限。',
  status: '查看网址、证书与发布进度。未勾选时写入只返回受理结果。',
  create: '在开放的主域名创建解析，按套餐扣积分。仅适用于全部域名。',
  resolve: '在同一域名切换自有 A、CNAME 或白云 Pages，按平台设置扣费。',
  provision: '发布时为已开通的托管域名配置 HTTPS。',
  deploy: '用成品目录更新项目。首次开通还需要 provision，以后更新同一地址不重复购买。',
  rollback: '恢复上一个验证通过的版本。已提交的内容不会因撤销密钥而自动回退。',
  unpublish: '移除当前公开目录，刷新缓存，保留账号密钥和域名套餐。'
}

export default {
  name: 'WhiteyunPages',
  components: { WhiteyunPagesFiles, AccountServiceNav },
  props: { mobile: Boolean, account: Boolean },
  data() {
    return {
      states, labels, descriptions,
      selectedId: '', manualCopy: '', page: 1, limit: 10, domainFilter: '', statusFilter: 'all',
      titles: { sites: '托管域名', storage: '空间用量', files: '文件管理', publish: '发布网站' },
      deploymentPrompt: '请帮我把当前项目部署到白云 Pages。先读 https://dns.example.com/whiteyun-pages/guide.md，检查项目构建方式、输出目录和 index.html，排除密钥、源码配置及隐私文件。按文档下载 CLI，让我在自己的终端登录，不要在聊天里索要密钥。先查询权限和域名，缺权限时说明原因并给我授权链接。请让我确认目标域名、公开范围、积分费用和是否覆盖原网站，再执行解析或部署。发布后查询状态并验证页面，给我可访问的网址。不要擅自删除文件或切换已有解析。',
      commands: [
        ['登录', 'python3 baiyun.py pages login'],
        ['查看权限和域名', 'python3 baiyun.py pages permissions --json'],
        ['提交成品', 'python3 baiyun.py pages deploy dist --domain 你的完整域名 --json'],
        ['检查访问状态', 'python3 baiyun.py pages status --domain 你的完整域名 --json']
      ],
      earliest: '', uploader: false, uploading: false, target: null, uploadError: '', progress: 0, fileCount: 0,
      folderName: '', totalBytes: 0, spa: false, publishConsent: false,
      portal: { domains: [], projects: [], keys: [], records: [], plans: [], permissions: [] },
      loading: false, saving: false, editor: false, help: false, secret: '', error: '', notice: '',
      keyId: '', form: { permissions: [] }, timer: null, inactive: false, generation: 0
    }
  },
  computed: {
    section() { return this.account ? 'account' : (this.$route.meta.servicePage || 'sites') },
    inlineGuide() { return this.section === 'guide' },
    storage() { return this.portal.storage },
    selected() { return this.portal.projects.find(p => p.id === this.selectedId) },
    liveCount() { return this.portal.projects.filter(p => p.state === 'LIVE').length },
    attentionCount() { return this.portal.projects.filter(this.needsAttention).length },
    projectStates() { return [...new Set(['LIVE', ...this.portal.projects.map(p => p.state)])] },
    filteredProjects() {
      const term = this.domainFilter.toLowerCase()
      return this.portal.projects.filter(p => this.host(p).toLowerCase().includes(term) &&
        (this.statusFilter === 'all' || (this.statusFilter === 'attention' ? this.needsAttention(p) : p.state === this.statusFilter)))
    },
    visibleProjects() { return this.filteredProjects.slice((this.page - 1) * this.limit, this.page * this.limit) },
    otherUsage() {
      if (!this.target || !this.portal.storage) return 0
      return Math.max(0, this.portal.storage.reserved - this.target.bytes - this.target.previousBytes)
    },
    keepVersion() { return this.target && this.otherUsage + this.totalBytes + this.target.bytes <= 100000000 },
    expected() { return this.otherUsage + this.totalBytes + (this.keepVersion ? this.target.bytes : 0) },
    compact() { return this.mobile },
    partStyle() {
      return this.mobile ? { display: 'inline-block', maxWidth: '100%', overflowWrap: 'anywhere', whiteSpace: 'normal' } : null
    },
    keys() { return this.portal.keys },
    choices() { return this.portal.permissions.filter(p => this.form.allDomains || p !== 'create') },
    groups() {
      const dns = ['dnsRead', 'create', 'resolve', 'renew', 'delete']
      return [{ label: '域名解析', list: this.choices.filter(p => dns.includes(p)) },
        { label: '静态托管', list: this.choices.filter(p => !dns.includes(p)) }]
    },
    all() { return this.form.permissions.length === this.choices.length }
  },
  watch: {
    domainFilter() { this.page = 1 },
    statusFilter() { this.page = 1 },
    limit() { this.page = 1 },
    filteredProjects(rows) { this.page = Math.min(this.page, Math.ceil(rows.length / this.limit) || 1) },
    'form.allDomains'(value) {
      if (!value) this.form.permissions = this.form.permissions.filter(p => p !== 'create')
    },
    '$route.fullPath'() {
      if (!this.inactive && !this.saving) this.load(true)
    }
  },
  created() {
    this.load(true)
  },
  activated() {
    if (this.inactive) {
      this.inactive = false
      this.load(true)
    }
  },
  deactivated() { this.stop() },
  beforeDestroy() {
    this.stop()
  },
  methods: {
    needsAttention(p) { return !!p.error || this.tagType(p.state) === 'danger' },
    showFolder(p) { this.$router.push({ path: '/account/pages/files', query: { folder: String(p.recordId) } }) },
    refreshAll() {
      this.load()
      if (this.$refs.files) this.$refs.files.refresh()
    },
    async copyGuide(text) {
      this.manualCopy = ''
      try { await navigator.clipboard.writeText(text) }
      catch (_) {
        const input = document.createElement('textarea')
        input.value = text
        this.$refs.guide.appendChild(input)
        input.select()
        let ok = false
        try { ok = document.execCommand('copy') } catch (_) { ok = false }
        input.remove()
        if (!ok) { this.manualCopy = text; return }
      }
      this.$modal.msgSuccess('已复制')
    },
    canRevert(row) { return this.publishable(row) && row.canRollback && row.state !== 'SAVED' },
    publishable(row) {
      return this.portal.enabled && ['READY', 'SAVED', 'LIVE', 'OFFLINE', 'REJECTED', 'STOPPED', 'FAILED'].includes(row.state)
    },
    resetFiles() {
      this.uploadError = ''
      this.fileCount = this.totalBytes = this.progress = 0
      this.publishConsent = this.spa = false
      this._entries = []
      this.target = null
    },
    openUpload(row) {
      this.resetFiles()
      this.target = row
      this.uploader = true
    },
    pickFiles(event) {
      const files = Array.from(event.target.files || [])
      event.target.value = ''
      if (!files.length) return
      this.publishConsent = false
      this.fileCount = 0
      this.uploadError = ''
      this._entries = []
      try {
        if (files.length > 4096) throw new Error('最多可发布 4096 个文件')
        const single = event.target === this.$refs.single
        const seen = new Set()
        let size = 0
        const enc = new TextEncoder()
        const entries = files.map(file => {
          const path = single ? 'index.html' : file.webkitRelativePath.split('/').slice(1).join('/')
          if (single && !/\.html?$/i.test(file.name)) throw new Error('请选择 HTML 页面')
          if (!path || seen.has(path.toLowerCase()) || path.split('/').some(n => !n || n.startsWith('.') || n === 'node_modules') || enc.encode(path).length > 240) {
            throw new Error('请移除隐藏文件、依赖目录、重复或过长的路径')
          }
          if (!/\.(html|htm|js|mjs|css|json|webmanifest|xml|txt|csv|md|svg|webp|png|jpg|jpeg|gif|apng|ico|avif|bmp|woff|woff2|otf|ttf|eot|wasm|ogg|opus|mp3|aac|wav|m4a|mp4|webm|ogv|mov|vtt|pdf|glb|gltf|bin)$/i.test(path) || /(^|\/)(package(-lock)?\.json|secrets\.json|credentials\.json|wyp-release\.txt)$/i.test(path)) throw new Error('请从发布目录移除 ' + path.slice(0, 60))
          seen.add(path.toLowerCase())
          size += file.size
          return { path, file }
        })
        if (!entries.some(e => e.path === 'index.html' && e.file.size)) throw new Error('请在目录根部提供非空的 index.html')
        if (size > this.portal.maxMB * 1000000) throw new Error('单次上传上限为 ' + this.portal.maxMB + ' MB')
        this.totalBytes = size
        if (this.expected > 100000000) throw new Error('账号空间不足，请先下线不再使用的站点')
        this._entries = entries
        this.folderName = single ? files[0].name : files[0].webkitRelativePath.split('/')[0]
        this.fileCount = files.length
      } catch (e) { this.uploadError = e.message }
    },
    async publish() {
      if (!this.target || !this.fileCount || !this.publishConsent || this.uploading || this.expected > 100000000) return
      this.uploading = true
      this.uploadError = ''
      this.progress = 0
      try {
        const encoder = new TextEncoder()
        const parts = [this.spa ? 'BYP2' : 'BYP1', new Uint8Array([this.fileCount >> 8, this.fileCount & 255])]
        this._entries.forEach(({ path, file }) => {
          const name = encoder.encode(path)
          const header = new DataView(new ArrayBuffer(6))
          header.setUint16(0, name.length)
          header.setUint32(2, file.size)
          parts.push(header.buffer, name, file)
        })
        const data = new Blob(parts, { type: 'application/octet-stream' })
        const nonce = Array.from(crypto.getRandomValues(new Uint8Array(16)), b => b.toString(16).padStart(2, '0')).join('')
        const row = this.target
        for (let offset = 0; offset < data.size; offset += 4194304) {
          if (this.inactive) return
          const end = Math.min(offset + 4194304, data.size)
          const headers = { 'Content-Type': 'application/octet-stream', repeatSubmit: false, 'X-Pages-Revision': String(row.revision),
            'X-Pages-Upload': nonce, 'X-Pages-Offset': String(offset), 'X-Pages-Total': String(data.size) }
          const result = await pagesRequest('/records/' + row.recordId + '/deploy', 'post', data.slice(offset, end, data.type), { headers, timeout: 90000 })
          if (end < data.size && result.received !== end) throw new Error('上传进度未确认，请重新发布')
          this.progress = Math.floor(end * 100 / data.size)
        }
        this.uploader = false
        if (!this.inactive) {
          this.$modal.msgSuccess('文件已提交，请查看发布状态')
          await this.load()
        }
      } catch (e) { this.uploadError = e.message } finally { this.uploading = false }
    },
    restore(row) {
      this.confirmAction('确认恢复发布 ' + this.host(row) + ' 的保留版本？安全复核通过后，网站将重新公开访问。', '/records/' + row.recordId + '/restore?revision=' + row.revision, 'post', '已提交恢复发布')
    },
    rollback(row) {
      this.confirmAction('确认将 ' + this.host(row) + ' 回退到上一版本？通过安全复核后生效。', '/records/' + row.recordId + '/rollback?revision=' + row.revision, 'post', '回退请求已受理')
    },
    regionName(region) { return region === 'overseas' ? '海外' : '国内' },
    bytes(n) {
      if (!n) return '0 B'
      if (n < 1000) return n + ' B'
      return n < 1000000 ? +(n / 1000).toFixed(2) + ' KB' : +(n / 1000000).toFixed(2) + ' MB'
    },
    stop() {
      this.inactive = true
      this.generation++
      clearTimeout(this.timer)
      this.editor = this.help = this.uploader = false
      this.resetFiles()
      this.secret = ''
    },
    host(p) { return p.url.replace(/^https:\/\//, '').replace(/\/$/, '') },
    hostParts(p) {
      const fqdn = this.host(p)
      if (!this.mobile) return [fqdn]
      const split = fqdn.indexOf('.') + 1
      return [fqdn.slice(0, split), fqdn.slice(split)]
    },
    closed(p) { return p.state === 'OFFLINE' || p.state.startsWith('REMOV') },
    tagType(state) {
      if (state === 'LIVE') return 'success'
      if (['FAILED', 'BLOCKED', 'REJECTED'].includes(state)) return 'danger'
      return ['READY', 'SAVED', 'OFFLINE', 'STOPPED'].includes(state) ? 'info' : 'warning'
    },
    async load(follow = false, quiet = false) {
      if (this.inactive) return
      const version = ++this.generation
      clearTimeout(this.timer)
      this.loading = !quiet
      try {
        const data = await pagesRequest('/me')
        if (version !== this.generation) return
        const newlyBilled = this.portal.projects.some(p => !p.expiresAt && data.projects.some(next => p.id === next.id && next.expiresAt))
        this.portal = data
        if (this.section === 'publish' && !this.selected && data.projects.length) {
          this.selectedId = (data.projects.find(this.publishable) || data.projects[0]).id
        }
        if (newlyBilled) this.$emit('balance-changed')
        this.notice = !data.enabled ? (this.account ? '暂未开放新发布。域名解析 API 密钥仍可管理。' : '暂未开放新发布，仍可下线已有项目。') : ''
        if (follow && !this.secret && !this.saving) {
          const { grant, help } = this.$route.query
          if (grant && this.account) {
            const key = this.keys.find(k => k.id === grant)
            if (key) this.edit(key)
            else this.notice = '当前账号下没有这把有效密钥，请确认账号或密钥有效期。'
          } else if (help === '1' && !this.inlineGuide) this.help = true
        }
        if (!this.account && data.projects.some(p => this.tagType(p.state) === 'warning')) {
          this.timer = setTimeout(() => this.load(false, true), 6000)
        }
      } catch (e) {
        if (version === this.generation) this.notice = e.message
      } finally {
        if (version === this.generation) this.loading = false
      }
    },
    clearLink() {
      const { path, query } = this.$route
      if (this.inactive || (!query.grant && !query.help)) return
      const next = { ...query }
      delete next.grant
      delete next.help
      this.$router.replace({ path, query: next }).catch(() => {})
    },
    scopeText(key) {
      if (key.allDomains) return '全部域名'
      return key.recordIds.map(id => (this.portal.records.find(r => r.recordId === id) || {}).fqdn || '已失效').join('、')
    },
    toggleAll(checked) { this.form.permissions = checked ? this.choices.slice() : [] },
    localDate(ms) {
      const dt = new Date(ms)
      return new Date(ms - dt.getTimezoneOffset() * 60000).toISOString().slice(0, 19)
    },
    clearExpiryError() {
      if (this.error === '请选择未来的到期时间') this.error = ''
    },
    setDuration(days) {
      this.form.until = this.localDate(Date.now() + days * 86400000)
      this.clearExpiryError()
    },
    edit(key = null) {
      this.error = ''
      this.keyId = key ? key.id : ''
      this.earliest = this.localDate(Date.now())
      const original = key && key.expiresAt || 0
      this.form = {
        permanent: !original, original, until: original ? this.localDate(original) : '',
        label: key ? key.label : '我的助手', permissions: (key ? key.permissions : this.portal.permissions).slice(),
        allDomains: key ? key.allDomains : true, recordIds: key ? key.recordIds.slice() : []
      }
      this.editor = true
    },
    async save() {
      if (this.saving) return
      const { label, permissions, allDomains, recordIds } = this.form
      if (!label) { this.error = '请填写密钥名称'; return }
      if (!allDomains && !recordIds.length) { this.error = '请选择至少一个域名'; return }
      const { permanent, until, original } = this.form
      let expiresAt = 0
      if (!permanent) {
        expiresAt = original && until === this.localDate(original) ? original : new Date(until).getTime()
        if (!until || !Number.isFinite(expiresAt) || expiresAt <= Date.now()) {
          this.error = '请选择未来的到期时间'
          return
        }
      }
      const key = { label, permissions, allDomains, recordIds: allDomains ? [] : recordIds, expiresAt }
      this.saving = true
      try {
        let issued
        if (this.keyId) await pagesRequest('/keys/' + this.keyId, 'put', key)
        else issued = await pagesRequest('/keys', 'post', key)
        if (this.inactive) return
        this.editor = false
        if (issued) this.secret = issued.secret
        else this.$modal.msgSuccess('权限已更新')
        await this.load()
      } catch (e) { this.error = e.message } finally { this.saving = false }
    },
    revoke(k) {
      this.confirmAction('确认撤销密钥「' + k.label + '」？已发布的网页继续保留。', '/keys/' + k.id, 'delete', '密钥已撤销')
    },
    remove(p) {
      const warning = p.state === 'SAVED'
        ? '确认清除 ' + this.host(p) + ' 的保留文件？当前版和上一版都会被删除，无法恢复。'
        : '确认下线 ' + this.host(p) + ' 并删除当前和上一版文件？此操作无法恢复。如需保留文件，请在解析管理切换为自有解析。'
      this.confirmAction(warning, '/projects/' + p.id + '/remove', 'post', '下线请求已受理')
    },
    async confirmAction(message, path, method, result) {
      try { await this.$modal.confirm(message) } catch (_) { return }
      if (this.inactive) return
      try {
        await pagesRequest(path, method)
        this.$modal.msgSuccess(result)
        await this.load()
      } catch (e) { this.$modal.msgError(e.message) }
    },
    async copy() {
      try {
        await navigator.clipboard.writeText(this.secret)
        this.$modal.msgSuccess('已复制')
      } catch (_) {
        this.$refs.secret.select()
        this.$modal.msgWarning('请点击显示密钥后手动复制')
      }
    },
    downloadCli() {
      const link = document.createElement('a')
      link.href = '/whiteyun-pages/baiyun.py'
      link.download = 'baiyun.py'
      link.click()
    }
  }
}
</script>
