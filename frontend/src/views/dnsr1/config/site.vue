<template>
  <div class="app-container site-config-page">
    <el-card shadow="never" class="config-card">
      <nav v-if="sections.length > 1" class="settings-nav" aria-label="站点配置分组">
        <button v-for="item in sections" :key="item.key" type="button"
          :aria-pressed="activeTab === item.key" @click="activeTab = item.key">
          {{ item.label }}
        </button>
        <label class="section-picker">
          <strong>{{ currentSection.label }}</strong>
          <span>切换分组 <i class="el-icon-arrow-down" /></span>
          <select v-model="activeTab" aria-label="选择配置分组">
            <option v-for="item in sections" :key="item.key" :value="item.key">{{ item.label }}</option>
          </select>
        </label>
      </nav>
      <identity-config v-if="activeTab === 'identity' && $route.meta.allowIdentity" embedded />

      <whiteyun-pages-settings v-else-if="false && activeTab === 'pages' && Number($store.getters.id) === 1" />
      <el-form v-else ref="form" :model="form" label-width="128px" class="config-form" autocomplete="off">
        <div aria-hidden="true" style="position:absolute;left:-9999px;top:-9999px;width:1px;height:1px;overflow:hidden;opacity:0;pointer-events:none;">
          <input type="text" name="dnsr1-config-guard-user" autocomplete="username">
          <input type="password" name="dnsr1-config-guard-password" autocomplete="current-password">
        </div>
        <div class="config-hint">{{ activeHint }}</div>
        <template v-if="activeTab === 'site'">
          <el-row :gutter="18">
            <el-col :xs="24" :md="12">
              <el-form-item label="站点标题">
                <el-input v-model="form.site.name" placeholder="白云二级域名" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="副标题">
                <el-input v-model="form.site.title" placeholder="白云二级域名分发" />
                <div class="form-tip">浏览器标题后缀，全站按“页面名称 - 副标题”显示；前台首页按“站点标题 - 副标题”显示。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="Logo 地址">
                <el-input v-model="form.site.logo" placeholder="/logo.png" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="底部备案号">
                <el-input v-model="form.site.icp" placeholder="ICP备案号" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="客服图片地址">
                <el-input v-model="form.site.contactImageUrl" placeholder="/wx.png 或 https://..." />
                <div class="form-tip">前台“联系客服”按钮打开的图片或外链地址，留空时默认使用 /wx.png。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="关键字">
                <el-input v-model="form.site.keywords" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="描述">
                <el-input v-model="form.site.description" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="维护模式">
                <el-switch v-model="form.site.maintenanceEnabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
                <div class="form-tip">开启后普通用户无法登录、注册或找回密码，管理员仍可登录后台关闭维护。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="新用户引导">
                <el-switch v-model="form.site.newUserGuideEnabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
                <div class="form-tip">开启后，新注册用户登录控制台时会看到解析入口和填写方式提示。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="维护进度">
                <el-input v-model="form.site.maintenanceProgress" placeholder="留空自动按维护时间计算，或填写 0-100" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="维护标题">
                <el-input v-model="form.site.maintenanceTitle" placeholder="系统维护中" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="维护开始">
                <el-date-picker v-model="form.site.maintenanceStartTime" type="datetime" value-format="yyyy-MM-dd HH:mm:ss" placeholder="选择开始时间" style="width: 100%" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="预计恢复">
                <el-date-picker v-model="form.site.maintenanceEndTime" type="datetime" value-format="yyyy-MM-dd HH:mm:ss" placeholder="选择预计恢复时间" style="width: 100%" />
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="维护说明">
                <el-input v-model="form.site.maintenanceMessage" type="textarea" :rows="3" />
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="自定义代码">
                <el-input v-model="form.site.customCode" type="textarea" :rows="6" />
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="解析管理提示">
                <el-input v-model="form.record.manageNotice" type="textarea" :rows="8" />
                <div class="form-tip">显示在用户解析管理页，支持 HTML、CSS、JS，可放公告和超链接。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="积分商城提示">
                <el-input v-model="form.payment.notice" type="textarea" :rows="8" />
                <div class="form-tip">显示在用户积分商城页，支持 HTML、CSS、JS，可写积分规则、退款规则和服务说明。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item v-if="false" label="风险自检提示">
                <el-input v-model="form.risk.selfCheckNotice" type="textarea" :rows="8" />
                <div class="form-tip">显示在用户在线自检页，支持 HTML、CSS、JS，可写检测范围、结果说明和跳转链接。</div>
              </el-form-item>
            </el-col>
          </el-row>
        </template>

        <template v-else-if="activeTab === 'runtime'">
          <el-alert
            v-if="form.runtime.externalCallsPaused === '1'"
            title="测试服安全模式正在生效"
            :description="form.runtime.externalCallsPauseReason || '外部调用已暂停'"
            type="warning"
            show-icon
            :closable="false"
            class="mb16"
          />
          <el-row :gutter="18">
            <el-col :xs="24" :md="12">
              <el-form-item label="测试服安全模式">
                <el-switch
                  v-model="form.runtime.testServerMode"
                  active-value="1"
                  inactive-value="0"
                  active-text="开启"
                  inactive-text="关闭"
                />
                <div class="form-tip">测试服建议开启。开启后后台队列、AI模型、CDNFly、聚合DNS、易支付、SMTP、宝塔和实名认证等外部调用都会暂停。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="外部调用状态">
                <el-tag :type="form.runtime.externalCallsPaused === '1' ? 'warning' : 'success'">
                  {{ form.runtime.externalCallsPaused === '1' ? '已暂停' : '允许调用' }}
                </el-tag>
                <div class="form-tip">这个状态只跟随数据库配置。正式数据导入测试环境后，开关是什么状态，测试服就按什么状态运行。</div>
              </el-form-item>
            </el-col>
          </el-row>
        </template>

        <template v-else-if="activeTab === 'portal'">
          <el-row :gutter="18">
            <el-col :xs="24" :md="12">
              <el-form-item label="显示前台">
                <el-switch v-model="form.site.portalEnabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="前台模板">
                <el-select v-model="form.site.portalTemplate" placeholder="请选择模板" style="width: 100%">
                  <el-option v-for="item in templateOptions" :key="item.code" :label="item.name" :value="item.code" />
                </el-select>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="前台标语">
                <el-input v-model="form.site.portalSlogan" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="首屏图片">
                <el-input v-model="form.site.portalHeroImage" placeholder="https://..." />
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="前台简介">
                <el-input v-model="form.site.portalIntro" type="textarea" :rows="4" />
              </el-form-item>
            </el-col>
          </el-row>
        </template>

        <template v-else-if="activeTab === 'epay'">
          <div class="epay-mode-box">
            <div class="epay-mode-main">
              <span class="epay-mode-label">对接模式</span>
              <el-radio-group v-model="form.epay.mode" size="small" @change="handleEpayModeChange">
                <el-radio-button label="V1">V1 旧版</el-radio-button>
                <el-radio-button label="V2">V2 RSA</el-radio-button>
              </el-radio-group>
            </div>
            <div class="epay-mode-note">{{ isEpayV2 ? 'V2 使用 RSA 签名，确认支付平台已开通后再启用。' : '默认使用 V1 submit.php，个人站长只需要填接口地址、商户号和密钥。' }}</div>
          </div>

          <el-row :gutter="18">
            <el-col :xs="24" :md="12">
              <el-form-item label="启用状态">
                <el-switch v-model="form.epay.enabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="商户ID">
                <el-input
                  v-model="form.epay.pid"
                  placeholder="支付平台商户 ID"
                  v-autofill="{ name: 'epay-pid', autocomplete: 'off' }"
                />
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="接口地址">
                <el-input v-model="form.epay.apiUrl" :placeholder="isEpayV2 ? 'https://pay.example.invalid' : 'https://pay.example.invalid'">
                  <el-button slot="append" icon="el-icon-magic-stick" @click="fillEpayApiUrl">默认</el-button>
                </el-input>
                <div class="form-tip">{{ isEpayV2 ? 'V2 会优先使用下方 V2 接口地址；这里保留支付平台主地址。' : epaySubmitPreview }}</div>
              </el-form-item>
            </el-col>
            <el-col v-if="!isEpayV2" :xs="24" :md="12">
              <el-form-item label="V1密钥">
                <el-input
                  v-model="form.epay.v1Key"
                  placeholder="商户后台的 V1/MD5 密钥"
                  v-autofill="{ name: 'epay-v1-key', autocomplete: 'new-password' }"
                  show-password
                />
              </el-form-item>
            </el-col>

            <el-col v-if="isEpayV2" :xs="24">
              <div class="epay-v2-panel">
                <el-row :gutter="18">
                  <el-col :xs="24">
                    <el-form-item label="V2接口地址">
                      <el-input v-model="form.epay.v2ApiUrl" placeholder="https://pay.example.invalid/api/pay/submit">
                        <el-button slot="append" icon="el-icon-magic-stick" @click="fillEpayV2ApiUrl">默认</el-button>
                      </el-input>
                    </el-form-item>
                  </el-col>
                  <el-col :xs="24" :md="12">
                    <el-form-item label="商户私钥">
                      <el-input v-model="form.epay.v2MerchantPrivateKey" type="textarea" :rows="5" placeholder="请输入 PEM 格式的商户私钥" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="24" :md="12">
                    <el-form-item label="平台公钥">
                      <el-input v-model="form.epay.v2PlatformPublicKey" type="textarea" :rows="5" placeholder="-----BEGIN PUBLIC KEY-----" />
                    </el-form-item>
                  </el-col>
                </el-row>
              </div>
            </el-col>

            <el-col :xs="24" :md="12">
              <el-form-item label="异步回调地址">
                <el-input v-model="form.epay.notifyUrl" placeholder="自动按当前域名生成">
                  <el-button slot="append" icon="el-icon-refresh" @click="fillEpayNotifyUrl">自动</el-button>
                </el-input>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="支付返回地址">
                <el-input v-model="form.epay.returnUrl" placeholder="自动按当前域名生成">
                  <el-button slot="append" icon="el-icon-refresh" @click="fillEpayReturnUrl">自动</el-button>
                </el-input>
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-collapse class="advanced-collapse">
                <el-collapse-item title="高级设置" name="epay-advanced">
                  <el-row :gutter="18">
                    <el-col :xs="24" :md="12">
                      <el-form-item label="回调路径">
                        <el-input v-model="form.epay.notifyUrlHint" />
                      </el-form-item>
                    </el-col>
                  </el-row>
                </el-collapse-item>
              </el-collapse>
            </el-col>
          </el-row>
        </template>

        <template v-else-if="activeTab === 'points'">
          <el-row :gutter="18">
            <el-col :xs="24" :md="12">
              <el-form-item label="注册赠送积分">
                <el-input-number
                  v-model="form.points.registerBonus"
                  :min="0"
                  :precision="0"
                  :step="1"
                  controls-position="right"
                  style="width: 100%"
                />
                <div class="form-tip">新用户注册成功后自动赠送；默认 1，填 0 表示不赠送。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="编辑解析消耗">
                <el-input-number
                  v-model="form.points.editRecordCost"
                  :min="0"
                  :precision="0"
                  :step="1"
                  controls-position="right"
                  style="width: 100%"
                />
                <div class="form-tip">用户修改解析内容时扣除；默认 0。积分不足时用户不能提交，管理员可在用户管理里调整余额。</div>
              </el-form-item>
            </el-col>
          </el-row>
        </template>

        <template v-else-if="activeTab === 'mail'">
          <el-row :gutter="18">
            <el-col :xs="24" :md="12">
              <el-form-item v-if="false" label="自助注册">
                <el-switch v-model="form.security.registerEnabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
                <div class="form-tip">关闭后注册页和注册验证码发送都会被后端拦截；管理员新增用户不受影响。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="发信功能">
                <el-switch v-model="form.mail.enabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" @change="handleMailEnabledChange" />
                <div class="form-tip">发信功能用于注册、找回密码、资料/密码验证码和业务通知；邮箱后缀限制会影响所有验证码发信。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="资料/密码验证码">
                <el-switch
                  v-model="form.mail.emailCodeEnabled"
                  active-value="1"
                  inactive-value="0"
                  active-text="强制验证"
                  inactive-text="不强制"
                  :disabled="form.mail.enabled !== '1'"
                />
                <div class="form-tip">开启后，修改用户名、邮箱或密码时需要邮箱验证码；发信关闭时自动不强制。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="注册验证码">
                <el-switch
                  v-model="form.mail.registerEmailCodeEnabled"
                  active-value="1"
                  inactive-value="0"
                  active-text="需要"
                  inactive-text="不需要"
                  :disabled="form.mail.enabled !== '1'"
                />
                <div class="form-tip">开启后，新用户注册必须填写邮箱验证码；图形验证码只用于发送邮件前的人机校验。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item v-if="false" label="图形验证码">
                <el-switch v-model="form.security.captchaEnabled" active-value="1" inactive-value="0" active-text="开启" inactive-text="关闭" />
                <div class="form-tip">开启后，登录仍需图形验证码；注册和找回密码发送邮箱验证码前需先做人机校验。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="邮箱后缀限制">
                <el-input
                  v-model="form.mail.allowedEmailSuffixes"
                  type="textarea"
                  :rows="2"
                  :disabled="form.mail.enabled !== '1'"
                  placeholder="例如：@qq.com, @163.com；留空表示不限制"
                />
                <div class="form-tip">只允许这些后缀接收注册、找回密码和资料/密码验证码；多个后缀可用逗号、空格或换行分隔，留空表示不限制。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <div class="config-subtitle">业务通知</div>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="用户解析通知管理员">
                <el-switch
                  v-model="form.mail.notifyAdminOnRecord"
                  active-value="1"
                  inactive-value="0"
                  active-text="开启"
                  inactive-text="关闭"
                  :disabled="form.mail.enabled !== '1'"
                />
                <div class="form-tip">用户新增解析成功后通知管理员。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="用户充值通知管理员">
                <el-switch
                  v-model="form.mail.notifyAdminOnRecharge"
                  active-value="1"
                  inactive-value="0"
                  active-text="开启"
                  inactive-text="关闭"
                  :disabled="form.mail.enabled !== '1'"
                />
                <div class="form-tip">支付回调或人工补单入账后通知管理员。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="用户解析通知用户">
                <el-switch
                  v-model="form.mail.notifyUserOnRecord"
                  active-value="1"
                  inactive-value="0"
                  active-text="开启"
                  inactive-text="关闭"
                  :disabled="form.mail.enabled !== '1'"
                />
                <div class="form-tip">用户新增解析成功后发送解析信息到用户绑定邮箱。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="报错通知管理员">
                <el-switch
                  v-model="form.mail.notifyAdminOnError"
                  active-value="1"
                  inactive-value="0"
                  active-text="开启"
                  inactive-text="关闭"
                  :disabled="form.mail.enabled !== '1'"
                />
                <div class="form-tip">后台遇到可能影响用户正常使用的异常时发送报错日志。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item v-if="false" label="AI人工介入邮件">
                <el-switch
                  v-model="form.mail.notifyAdminOnAiReview"
                  active-value="1"
                  inactive-value="0"
                  active-text="开启"
                  inactive-text="关闭"
                  :disabled="form.mail.enabled !== '1'"
                />
                <div class="form-tip">AI总指挥判断需要人工复核时，发送违规URL、理由和本地快照证据给管理员。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="管理员收件邮箱">
                <el-input
                  v-model="form.mail.adminNotifyEmails"
                  type="textarea"
                  :rows="3"
                  :disabled="form.mail.enabled !== '1'"
                  placeholder="可填写多个管理员收件邮箱"
                />
                <div class="form-tip">留空时发送给后台 admin 角色里已绑定邮箱的管理员；多个邮箱用逗号、分号、空格或换行分隔。</div>
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <div class="config-subtitle">SMTP 发信</div>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="SMTP 主机">
                <el-input v-model="form.mail.smtpHost" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="端口">
                <el-input-number v-model="form.mail.smtpPort" :min="1" :max="65535" controls-position="right" style="width: 100%" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="发件账号">
                <el-input
                  v-model="form.mail.username"
                  v-autofill="{ name: 'mail-username', autocomplete: 'off' }"
                />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="发信名称">
                <el-input v-model="form.mail.senderName" placeholder="留空默认使用站点标题" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="邮箱密码">
                <el-input
                  v-model="form.mail.password"
                  placeholder="SMTP 授权码或邮箱密码"
                  v-autofill="{ name: 'mail-password', autocomplete: 'new-password' }"
                  show-password
                />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="加密方式">
                <el-checkbox v-model="mailSsl">SSL</el-checkbox>
                <el-checkbox v-model="mailTls">TLS</el-checkbox>
              </el-form-item>
            </el-col>
          </el-row>
        </template>

        <template v-else-if="activeTab === 'compatImport'">
          <el-alert
            title="导入前请先备份旧库和新库。默认导入全部模块，并保留幻影旧系统原始 ID，避免用户 ID 再出现 10 万偏移。"
            type="warning"
            show-icon
            :closable="false"
            class="mb16"
          />
          <el-row :gutter="18">
            <el-col :xs="24" :md="12">
              <el-form-item label="旧库名称">
                <el-input v-model="compatImport.legacyDbName" placeholder="dns" />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="旧库用户名">
                <el-input
                  v-model="compatImport.legacyDbUsername"
                  placeholder="dns"
                  v-autofill="{ name: 'legacy-db-username', autocomplete: 'off' }"
                />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="旧库密码">
                <el-input
                  v-model="compatImport.legacyDbPassword"
                  show-password
                  placeholder="旧幻影数据库密码"
                  v-autofill="{ name: 'legacy-db-password', autocomplete: 'new-password' }"
                />
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="批次号">
                <el-input v-model="compatImport.batchCode" placeholder="留空自动生成" />
              </el-form-item>
            </el-col>
            <el-col :xs="24">
              <el-form-item label="导入内容">
                <el-checkbox-group v-model="compatImport.modules">
                  <el-checkbox v-for="item in compatModuleOptions" :key="item.value" :label="item.value">{{ item.label }}</el-checkbox>
                </el-checkbox-group>
              </el-form-item>
            </el-col>
            <el-col :xs="24" :md="12">
              <el-form-item label="精简旧ID">
                <el-switch v-model="compatImport.compactIds" active-text="保留原始短ID" inactive-text="使用10万偏移" />
              </el-form-item>
            </el-col>
          </el-row>
        </template>

        <div class="form-actions">
          <template v-if="activeTab === 'compatImport'">
            <el-button type="danger" icon="el-icon-upload2" :loading="importing" @click="runCompatImport">开始兼容导入</el-button>
          </template>
          <template v-else>
            <el-button type="primary" icon="el-icon-check" :loading="saving" :disabled="loading" @click="saveConfig">保存配置</el-button>
            <el-button icon="el-icon-refresh" :loading="loading" @click="loadConfig">刷新</el-button>
            <template v-if="activeTab === 'portal'">
              <el-button icon="el-icon-view" @click="openPortalPreview">预览前台</el-button>
              <el-button icon="el-icon-document" @click="openTemplateDoc">开发文档</el-button>
            </template>
            <template v-if="activeTab === 'mail'">
              <el-button icon="el-icon-connection" :loading="testing" @click="testActiveConfig('mail')">SMTP测试</el-button>
              <el-button v-if="false" type="warning" plain icon="el-icon-message" :loading="testing" @click="testActiveConfig('aiReviewMail')">AI发信测试</el-button>
            </template>
            <el-button v-else-if="['epay', 'dns'].includes(activeTab)" icon="el-icon-connection" :loading="testing" @click="testActiveConfig(activeTab)">{{ activeTab === 'dns' ? '测试彩虹连接' : '测试' }}</el-button>
            <el-button v-if="false" icon="el-icon-monitor" @click="$router.push({ name: 'Dnsr1IntegrationTest' })">对接测试中心</el-button>
          </template>
        </div>
      </el-form>
    </el-card>

    <el-dialog title="测试结果" :visible.sync="testDialogOpen" width="640px" append-to-body>
      <div v-if="testResult">
        <el-alert :title="testResult.message" :type="testResult.success ? 'success' : 'error'" :closable="false" show-icon />
        <div class="latency-line" v-if="testResult.latencyMs !== null && testResult.latencyMs !== undefined">接口延迟：{{ testResult.latencyMs }}ms</div>
        <pre v-if="testResult.output" class="result-output">{{ testResult.output }}</pre>
        <el-timeline class="check-list">
          <el-timeline-item
            v-for="check in testResult.checks || []"
            :key="check.name"
            :type="check.status === 'pass' ? 'success' : check.status === 'warn' ? 'warning' : 'danger'"
            :timestamp="check.name"
          >
            {{ check.message }}
          </el-timeline-item>
        </el-timeline>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import { isFeatureEnabled } from '@/utils/featureFlags'
import { getSystemConfig, saveSystemConfig, testSystemConfig, runHuanyingCompatImport } from '@/api/dnsr1/systemConfig'
import { testEpay, testSmtp, testAiReviewMail, testAggregateDns, testRiskDetection, testCdnfly } from '@/api/dnsr1/integrationTest'
import { portalTemplates } from '@/views/dnsr1/public/templates/registry'
import IdentityConfig from '../realname/config.vue'
import WhiteyunPagesSettings from './components/WhiteyunPagesSettings.vue'

const DEFAULT_FORM = {
  site: {
    logo: '',
    name: '白云二级域名',
    title: '白云二级域名分发',
    keywords: '',
    description: '',
    icp: '',
    contactImageUrl: '/wx.png',
    customCode: '',
    portalEnabled: '1',
    portalTemplate: 'default',
    portalSlogan: '让二级域名开通和解析更简单',
    portalIntro: '面向域名分发业务的自助解析平台，覆盖注册、充值、解析和续费。',
    portalHeroImage: 'https://images.unsplash.com/photo-1451187580459-43490279c0fa?auto=format&fit=crop&w=1800&q=80',
    newUserGuideEnabled: '1',
    maintenanceEnabled: '0',
    maintenanceTitle: '系统维护中',
    maintenanceMessage: '平台正在进行计划维护，维护期间暂时无法登录或办理业务。',
    maintenanceStartTime: '',
    maintenanceEndTime: '',
    maintenanceProgress: ''
  },
  runtime: {
    testServerMode: '0',
    testServerModeEffective: '0',
    externalCallsPaused: '0',
    externalCallsPauseReason: ''
  },
  epay: {
    enabled: '0',
    mode: 'V1',
    apiUrl: 'https://pay.example.invalid',
    pid: '',
    v1Key: '',
    configRef: '',
    notifyUrl: '',
    returnUrl: '',
    notifyUrlHint: '/prod-api/dnsr1/payment/notify/epay',
    v2ApiUrl: 'https://pay.example.invalid/api/pay/submit',
    v2MerchantPrivateKey: '',
    v2PlatformPublicKey: '',
    v2MerchantPrivateKeyRef: '',
    v2PlatformPublicKeyRef: ''
  },
  nativeDns: { cfToken: '', aliId: '', aliSecret: '', txId: '', txSecret: '' },
  aggregateDns: {
    enabled: '0',
    apiUrl: '',
    uid: '',
    secretKey: '',
    configRef: '',
    certOrderIds: ''
  },
  domainTemplate: {
    sharedBlockedPrefixes: 'www,*',
    blockedPrefixes: ''
  },
  record: {
    manageNotice: ''
  },
  payment: {
    notice: ''
  },
  points: {
    registerBonus: 1,
    editRecordCost: 0
  },
  mail: {
    enabled: '0',
    emailCodeEnabled: '0',
    registerEmailCodeEnabled: '1',
    allowedEmailSuffixes: '',
    notifyAdminOnRecord: '0',
    notifyAdminOnRecharge: '0',
    notifyUserOnRecord: '0',
    notifyAdminOnError: '0',
    notifyAdminOnAiReview: '1',
    adminNotifyEmails: '',
    smtpHost: '',
    smtpPort: 465,
    username: '',
    senderName: '',
    password: '',
    configRef: '',
    sslEnabled: '1',
    tlsEnabled: '0'
  },
  security: {
    registerEnabled: '1',
    captchaEnabled: '1'
  },
  risk: {
    enabled: '0',
    provider: 'SELF',
    nodeRef: '',
    apiKey: '',
    configRef: '',
    selfCheckNotice: ''
  },
  ai: {
    enabled: '0',
    provider: 'GENERAL',
    localBaseUrl: '',
    localApiKey: '',
    localModel: '',
    localModels: '',
    riskPrompt: '样本库专用模式：AI检测固定只读取首页 / AI检测 / 封禁样本中的样本文章。全局样本每次先读，场景样本按名称、标签、关键词关联后再读；样本库没有写到的规则、关键词和禁用依据，一律不执行。',
    logSamplingRules: ''
  },
  cdnfly: {
    enabled: '0',
    apiUrl: '',
    apiKey: '',
    apiSecret: '',
    configRef: '',
    pollEnabled: '0',
    pollIntervalMinutes: 10,
    accessLogRetentionDays: 7,
    monitorSnapshotRetentionDays: 7,
    syncRangeRetentionDays: 7,
    defaultHost: '',
    defaultSiteId: '',
    autoProvision: '1',
    cnameTemplate: '',
    userPackage: '',
    backendProtocol: 'http',
    backendHttpPort: 80,
    backendHttpsPort: 443,
    backendHost: '$host',
    httpListenPort: 80
  }
}

const SAVE_KEYS_BY_TAB = {
  site: [
    'site.logo', 'site.name', 'site.title', 'site.keywords', 'site.description', 'site.icp',
    'site.contactImageUrl', 'site.customCode', 'site.newUserGuideEnabled',
    'site.maintenanceEnabled', 'site.maintenanceTitle', 'site.maintenanceMessage',
    'site.maintenanceStartTime', 'site.maintenanceEndTime', 'site.maintenanceProgress',
    'record.manageNotice', 'payment.notice', 'risk.selfCheckNotice'
  ],
  runtime: ['runtime.testServerMode'],
  portal: ['site.portalEnabled', 'site.portalTemplate', 'site.portalSlogan', 'site.portalIntro', 'site.portalHeroImage'],
  points: ['points.registerBonus', 'points.editRecordCost'],
  dns: [
    'nativeDns.cfToken', 'nativeDns.aliId', 'nativeDns.aliSecret', 'nativeDns.txId', 'nativeDns.txSecret',
    'aggregateDns.enabled', 'aggregateDns.apiUrl', 'aggregateDns.uid', 'aggregateDns.secretKey',
    'aggregateDns.configRef', 'aggregateDns.certOrderIds',
    'domainTemplate.sharedBlockedPrefixes', 'domainTemplate.blockedPrefixes'
  ],
  epay: [
    'epay.enabled', 'epay.mode', 'epay.apiUrl', 'epay.pid', 'epay.v1Key', 'epay.configRef',
    'epay.notifyUrl', 'epay.returnUrl', 'epay.notifyUrlHint', 'epay.v2ApiUrl',
    'epay.v2MerchantPrivateKey', 'epay.v2PlatformPublicKey',
    'epay.v2MerchantPrivateKeyRef', 'epay.v2PlatformPublicKeyRef'
  ],
  mail: [
    'security.registerEnabled', 'security.captchaEnabled', 'mail.enabled', 'mail.emailCodeEnabled',
    'mail.registerEmailCodeEnabled', 'mail.allowedEmailSuffixes', 'mail.notifyAdminOnRecord',
    'mail.notifyAdminOnRecharge', 'mail.notifyUserOnRecord', 'mail.notifyAdminOnError',
    'mail.notifyAdminOnAiReview', 'mail.adminNotifyEmails', 'mail.smtpHost', 'mail.smtpPort',
    'mail.username', 'mail.senderName', 'mail.password', 'mail.configRef', 'mail.sslEnabled', 'mail.tlsEnabled'
  ],
}

export default {
  name: 'Dnsr1SiteConfig',
  components: { WhiteyunPagesSettings, IdentityConfig },
  data() {
    return {
      activeTab: 'site',
      loading: false,
      saving: false,
      testing: false,
      importing: false,
      testDialogOpen: false,
      testResult: null,
      templateOptions: portalTemplates,
      compatModuleOptions: [
        { label: '用户列表', value: 'USERS' },
        { label: '用户权限', value: 'USER_GROUPS' },
        { label: '域名商品', value: 'DOMAINS' },
        { label: 'DNS解析记录', value: 'DNS' },
        { label: '积分与订单', value: 'POINTS' },
        { label: '风控关键词', value: 'RISK' },
        { label: '站内消息', value: 'MESSAGES' }
      ],
      compatImport: {
        legacyDbName: 'dns',
        legacyDbUsername: 'dns',
        legacyDbPassword: '',
        batchCode: '',
        compactIds: true,
        modules: ['USERS', 'USER_GROUPS', 'DOMAINS', 'DNS', 'POINTS', 'RISK', 'MESSAGES']
      },
      form: this.cloneDefaults()
    }
  },
  computed: {
    sections() {
      const tabs = this.$route.meta.allowSite ? [
        { key: 'site', label: '网站信息', icon: 'el-icon-office-building' },
        { key: 'portal', label: '前台模板', icon: 'el-icon-picture-outline' },
        { key: 'epay', label: '易支付', icon: 'el-icon-bank-card' },
        { key: 'points', label: '积分规则', icon: 'el-icon-coin' },
        { key: 'mail', label: '邮箱', icon: 'el-icon-message' }
      ] : []
      if (this.$route.meta.allowIdentity) tabs.push({ key: 'identity', label: '实名认证', icon: 'el-icon-postcard' })
      return tabs
    },
    currentSection() { return this.sections.find(s => s.key === this.activeTab) || this.sections[0] },
    activeHint() {
      const hints = {
        site: '站点信息会显示在前台、登录页和浏览器标题中；维护模式开启后普通用户会看到维护页。',
        runtime: '测试服安全模式用于导入正式库后保护测试环境，避免后台自动消耗 AI token、CDNFly 调用和正式 DNS 同步。',
        portal: '开启后访问网站根路径会先显示官网前台；关闭后直接进入后台登录。',
        epay: '易支付默认按 V1 submit.php 对接；需要 V2 时切换模式后填写 RSA 密钥。密钥直接填在页面里，不需要再写变量名。',
        points: '配置注册赠送积分，以及用户编辑解析时的扣费规则。',
        dns: '按需填写一家或多家，保存后到域名列表选择「从 DNS 服务商导入」。直连无需开启彩虹。',
        compatImport: '兼容导入会调用服务器脚本，把幻影旧库数据导入新库；默认全选，没勾选的模块只建空中转表。',
        mail: '邮箱用于验证码、找回密码和通知；发信关闭时，所有邮箱强制验证会同步失效。',
      }
      return hints[this.activeTab] || ''
    },
    mailSsl: {
      get() {
        return this.form.mail.sslEnabled === '1'
      },
      set(value) {
        this.form.mail.sslEnabled = value ? '1' : '0'
      }
    },
    mailTls: {
      get() {
        return this.form.mail.tlsEnabled === '1'
      },
      set(value) {
        this.form.mail.tlsEnabled = value ? '1' : '0'
      }
    },
    isEpayV2() {
      return this.form.epay.mode === 'V2'
    },
    isCdnflyProvider() {
      return false
    },
    epaySubmitPreview() {
      const base = (this.form.epay.apiUrl || '').replace(/\/+$/, '')
      if (!base) return 'V1 会自动使用接口地址下的 submit.php。'
      return base.endsWith('submit.php') ? `V1跳转地址：${base}` : `V1跳转地址：${base}/submit.php`
    }
  },
  created() {
    if (this.$route.meta.allowSite && ['plugins', 'dns'].includes(this.$route.query.tab)) {
      const admin = this.$store.getters.roles.includes('admin') || Number(this.$store.getters.id) === 1
      if (admin) return this.$router.replace('/dns-config/accounts')
    }
    if (isFeatureEnabled('pagesHosting') && this.$route.query.tab === 'pages' && Number(this.$store.getters.id) === 1) this.activeTab = 'pages'
    if (this.$route.meta.allowIdentity && (!this.$route.meta.allowSite || this.$route.query.tab === 'identity')) this.activeTab = 'identity'
    if (this.$route.meta.allowSite) this.loadConfig()
  },
  methods: {
    cloneDefaults() {
      return JSON.parse(JSON.stringify(DEFAULT_FORM))
    },
    loadConfig() {
      this.loading = true
      getSystemConfig().then(response => {
        this.form = this.toForm(response.data || {})
        this.applyEpayAutoDefaults(false)
      }).finally(() => {
        this.loading = false
      })
    },
    saveConfig() {
      this.saving = true
      saveSystemConfig(this.toPayload()).then(response => {
        this.form = this.toForm(response.data || {})
        this.$modal.msgSuccess('保存成功')
      }).finally(() => {
        this.saving = false
      })
    },
    testActiveConfig(type) {
      if (!['epay', 'dns', 'mail'].includes(type)) return
      this.testing = true
      const apiMap = {
        epay: testEpay,
        dns: testAggregateDns,
        mail: testSmtp,
        aiReviewMail: testAiReviewMail,
        risk: testRiskDetection,
        cdnfly: testCdnfly
      }
      const api = isFeatureEnabled('integrationTest') && apiMap[type]
      const request = type === 'risk' || type === 'ai'
        ? { targetUrl: '', targetText: 'DNSR1配置页测试' }
        : type === 'cdnfly'
          ? { siteId: this.form.cdnfly.defaultSiteId, host: this.form.cdnfly.defaultHost, monitorType: 'bandwidth' }
          : {}
      ;(api ? api(request) : testSystemConfig(type)).then(response => {
        const result = response.data || {}
        this.testResult = result
        this.testDialogOpen = true
        if (result.success || result.ok) {
          this.$modal.msgSuccess(result.message || '测试通过')
        } else {
          this.$modal.msgError(result.message || '配置不完整')
        }
      }).finally(() => {
        this.testing = false
      })
    },
    runCompatImport() {
      if (!this.compatImport.modules.length) {
        this.$modal.msgWarning('请至少选择一个导入内容')
        return
      }
      this.$modal.confirm('确认开始幻影兼容导入吗？请确认旧库和新库已经完成备份，导入期间不要继续写旧系统数据。').then(() => {
        this.importing = true
        return runHuanyingCompatImport(this.compatImport)
      }).then(response => {
        const result = response.data || {}
        this.testResult = result
        this.testDialogOpen = true
        if (result.success) {
          this.$modal.msgSuccess(result.message || '导入完成')
        } else {
          this.$modal.msgError(result.message || '导入失败')
        }
      }).finally(() => {
        this.importing = false
      })
    },
    openPortalPreview() {
      window.open('/portal', '_blank')
    },
    openTemplateDoc() {
      window.open('/docs/frontend/portal-template-development.md', '_blank')
    },
    toPayload() {
      const payload = {
        'site.logo': this.form.site.logo,
        'site.name': this.form.site.name,
        'site.title': this.form.site.title,
        'site.keywords': this.form.site.keywords,
        'site.description': this.form.site.description,
        'site.icp': this.form.site.icp,
        'site.contactImageUrl': this.form.site.contactImageUrl,
        'site.customCode': this.form.site.customCode,
        'site.portalEnabled': this.form.site.portalEnabled,
        'site.portalTemplate': this.form.site.portalTemplate,
        'site.portalSlogan': this.form.site.portalSlogan,
        'site.portalIntro': this.form.site.portalIntro,
        'site.portalHeroImage': this.form.site.portalHeroImage,
        'site.newUserGuideEnabled': this.form.site.newUserGuideEnabled,
        'site.maintenanceEnabled': this.form.site.maintenanceEnabled,
        'site.maintenanceTitle': this.form.site.maintenanceTitle,
        'site.maintenanceMessage': this.form.site.maintenanceMessage,
        'site.maintenanceStartTime': this.form.site.maintenanceStartTime,
        'site.maintenanceEndTime': this.form.site.maintenanceEndTime,
        'site.maintenanceProgress': this.form.site.maintenanceProgress,
        'runtime.testServerMode': this.form.runtime.testServerMode,
        'record.manageNotice': this.form.record.manageNotice,
        'payment.notice': this.form.payment.notice,
        'points.registerBonus': String(this.form.points.registerBonus || 0),
        'points.editRecordCost': String(this.form.points.editRecordCost || 0),
        'epay.enabled': this.form.epay.enabled,
        'epay.mode': this.form.epay.mode,
        'epay.apiUrl': this.form.epay.apiUrl,
        'epay.pid': this.form.epay.pid,
        'epay.v1Key': this.form.epay.v1Key,
        'epay.configRef': '',
        'epay.notifyUrl': this.form.epay.notifyUrl,
        'epay.returnUrl': this.form.epay.returnUrl,
        'epay.notifyUrlHint': this.form.epay.notifyUrlHint,
        'epay.v2ApiUrl': this.form.epay.v2ApiUrl,
        'epay.v2MerchantPrivateKey': this.form.epay.v2MerchantPrivateKey,
        'epay.v2PlatformPublicKey': this.form.epay.v2PlatformPublicKey,
        'epay.v2MerchantPrivateKeyRef': '',
        'epay.v2PlatformPublicKeyRef': '',
        'nativeDns.cfToken': this.form.nativeDns.cfToken,
        'nativeDns.aliId': this.form.nativeDns.aliId,
        'nativeDns.aliSecret': this.form.nativeDns.aliSecret,
        'nativeDns.txId': this.form.nativeDns.txId,
        'nativeDns.txSecret': this.form.nativeDns.txSecret,
        'aggregateDns.enabled': this.form.aggregateDns.enabled,
        'aggregateDns.apiUrl': this.form.aggregateDns.apiUrl,
        'aggregateDns.uid': this.form.aggregateDns.uid,
        'aggregateDns.secretKey': this.form.aggregateDns.secretKey,
        'aggregateDns.configRef': '',
        'aggregateDns.certOrderIds': this.form.aggregateDns.certOrderIds,
        'domainTemplate.sharedBlockedPrefixes': this.form.domainTemplate.sharedBlockedPrefixes,
        'domainTemplate.blockedPrefixes': this.form.domainTemplate.blockedPrefixes,
        'mail.enabled': this.form.mail.enabled,
        'mail.emailCodeEnabled': this.form.mail.enabled === '1' ? this.form.mail.emailCodeEnabled : '0',
        'mail.registerEmailCodeEnabled': this.form.mail.registerEmailCodeEnabled,
        'mail.allowedEmailSuffixes': this.form.mail.allowedEmailSuffixes,
        'mail.notifyAdminOnRecord': this.form.mail.enabled === '1' ? this.form.mail.notifyAdminOnRecord : '0',
        'mail.notifyAdminOnRecharge': this.form.mail.enabled === '1' ? this.form.mail.notifyAdminOnRecharge : '0',
        'mail.notifyUserOnRecord': this.form.mail.enabled === '1' ? this.form.mail.notifyUserOnRecord : '0',
        'mail.notifyAdminOnError': this.form.mail.enabled === '1' ? this.form.mail.notifyAdminOnError : '0',
        'mail.notifyAdminOnAiReview': this.form.mail.enabled === '1' ? this.form.mail.notifyAdminOnAiReview : '0',
        'mail.adminNotifyEmails': this.form.mail.adminNotifyEmails,
        'mail.smtpHost': this.form.mail.smtpHost,
        'mail.smtpPort': String(this.form.mail.smtpPort || ''),
        'mail.username': this.form.mail.username,
        'mail.senderName': this.form.mail.senderName,
        'mail.password': this.form.mail.password,
        'mail.configRef': '',
        'mail.sslEnabled': this.form.mail.sslEnabled,
        'mail.tlsEnabled': this.form.mail.tlsEnabled,
        'security.registerEnabled': this.form.security.registerEnabled,
        'security.captchaEnabled': this.form.security.captchaEnabled,
        'risk.enabled': this.form.risk.enabled,
        'risk.provider': this.form.risk.provider,
        'risk.selfCheckNotice': this.form.risk.selfCheckNotice,
        'cdnfly.enabled': this.form.cdnfly.enabled,
        'cdnfly.apiUrl': this.form.cdnfly.apiUrl,
        'cdnfly.apiKey': this.form.cdnfly.apiKey,
        'cdnfly.apiSecret': this.form.cdnfly.apiSecret,
        'cdnfly.configRef': '',
        'cdnfly.pollEnabled': this.form.cdnfly.pollEnabled,
        'cdnfly.pollIntervalMinutes': String(this.form.cdnfly.pollIntervalMinutes || 10),
        'cdnfly.accessLogRetentionDays': String(this.form.cdnfly.accessLogRetentionDays || 7),
        'cdnfly.monitorSnapshotRetentionDays': String(this.form.cdnfly.monitorSnapshotRetentionDays || 7),
        'cdnfly.syncRangeRetentionDays': String(this.form.cdnfly.syncRangeRetentionDays || 7),
        'cdnfly.defaultHost': this.form.cdnfly.defaultHost,
        'cdnfly.defaultSiteId': this.form.cdnfly.defaultSiteId,
        'cdnfly.autoProvision': this.form.cdnfly.autoProvision,
        'cdnfly.cnameTemplate': this.form.cdnfly.cnameTemplate,
        'cdnfly.userPackage': this.form.cdnfly.userPackage,
        'cdnfly.backendProtocol': this.form.cdnfly.backendProtocol,
        'cdnfly.backendHttpPort': String(this.form.cdnfly.backendHttpPort || 80),
        'cdnfly.backendHttpsPort': String(this.form.cdnfly.backendHttpsPort || 443),
        'cdnfly.backendHost': this.form.cdnfly.backendHost,
        'cdnfly.httpListenPort': String(this.form.cdnfly.httpListenPort || 80)
      }
      const keys = (SAVE_KEYS_BY_TAB[this.activeTab] || []).filter(key =>
        !key.startsWith('risk.') && !key.startsWith('cdnfly.') && key !== 'mail.notifyAdminOnAiReview')
      if (!keys) {
        return payload
      }
      return keys.reduce((result, key) => {
        if (Object.prototype.hasOwnProperty.call(payload, key)) {
          result[key] = payload[key]
        }
        return result
      }, {})
    },
    toForm(data) {
      const form = this.cloneDefaults()
      Object.keys(data).forEach(key => {
        const parts = key.split('.')
        if (parts.length !== 2 || !form[parts[0]]) return
        form[parts[0]][parts[1]] = [
          'smtpPort',
          'pollIntervalMinutes',
          'accessLogRetentionDays',
          'monitorSnapshotRetentionDays',
          'syncRangeRetentionDays',
          'backendHttpPort',
          'backendHttpsPort',
          'httpListenPort',
          'registerBonus',
          'editRecordCost'
        ].indexOf(parts[1]) !== -1
          ? Number(data[key] || this.defaultNumber(parts[1]))
          : data[key]
      })
      form.epay.mode = form.epay.mode === 'V2' ? 'V2' : 'V1'
      form.risk.provider = form.risk.provider === 'CDNFLY' ? 'CDNFLY' : 'SELF'
      form.ai.provider = form.ai.provider === 'GENERAL' ? 'GENERAL' : 'LOCAL'
      if (!form.epay.v1Key && form.epay.configRef && !this.isEnvRef(form.epay.configRef)) {
        form.epay.v1Key = form.epay.configRef
        form.epay.configRef = ''
      }
      if (!form.epay.v2MerchantPrivateKey && form.epay.v2MerchantPrivateKeyRef && !this.isEnvRef(form.epay.v2MerchantPrivateKeyRef)) {
        form.epay.v2MerchantPrivateKey = form.epay.v2MerchantPrivateKeyRef
        form.epay.v2MerchantPrivateKeyRef = ''
      }
      if (!form.epay.v2PlatformPublicKey && form.epay.v2PlatformPublicKeyRef && !this.isEnvRef(form.epay.v2PlatformPublicKeyRef)) {
        form.epay.v2PlatformPublicKey = form.epay.v2PlatformPublicKeyRef
        form.epay.v2PlatformPublicKeyRef = ''
      }
      if (!form.aggregateDns.secretKey && form.aggregateDns.configRef && !this.isEnvRef(form.aggregateDns.configRef)) {
        form.aggregateDns.secretKey = form.aggregateDns.configRef
        form.aggregateDns.configRef = ''
      }
      if (!form.mail.password && form.mail.configRef && !this.isEnvRef(form.mail.configRef)) {
        form.mail.password = form.mail.configRef
        form.mail.configRef = ''
      }
      if (!form.risk.apiKey && form.risk.configRef && !this.isEnvRef(form.risk.configRef)) {
        form.risk.apiKey = form.risk.configRef
        form.risk.configRef = ''
      }
      if (!form.cdnfly.apiSecret && form.cdnfly.configRef && !this.isEnvRef(form.cdnfly.configRef)) {
        form.cdnfly.apiSecret = form.cdnfly.configRef
        form.cdnfly.configRef = ''
      }
      form.cdnfly.backendProtocol = ['http', 'https', 'follow'].indexOf(form.cdnfly.backendProtocol) !== -1 ? form.cdnfly.backendProtocol : 'http'
      form.cdnfly.backendHost = form.cdnfly.backendHost || '$host'
      if (form.mail.enabled !== '1') {
        form.mail.emailCodeEnabled = '0'
      }
      return form
    },
    handleMailEnabledChange(value) {
      if (value !== '1') {
        this.form.mail.emailCodeEnabled = '0'
      }
    },
    handleRiskProviderChange(value) {
      if (value === 'CDNFLY') {
        this.form.risk.enabled = '1'
        this.form.cdnfly.enabled = '1'
      }
    },
    handleEpayModeChange() {
      this.applyEpayAutoDefaults(false)
    },
    fillEpayApiUrl() {
      this.form.epay.apiUrl = 'https://pay.example.invalid'
    },
    fillEpayV2ApiUrl() {
      this.form.epay.v2ApiUrl = 'https://pay.example.invalid/api/pay/submit'
    },
    fillEpayNotifyUrl() {
      this.form.epay.notifyUrl = this.currentOrigin() + '/prod-api/dnsr1/payment/notify/epay'
      this.form.epay.notifyUrlHint = '/prod-api/dnsr1/payment/notify/epay'
    },
    fillEpayReturnUrl() {
      this.form.epay.returnUrl = this.currentOrigin() + '/prod-api/dnsr1/payment/return/epay'
    },
    applyEpayAutoDefaults(force) {
      if (force || !this.form.epay.apiUrl) {
        this.fillEpayApiUrl()
      }
      if (force || !this.form.epay.v2ApiUrl) {
        this.fillEpayV2ApiUrl()
      }
      if (force || !this.form.epay.notifyUrl) {
        this.fillEpayNotifyUrl()
      }
      if (force || !this.form.epay.returnUrl) {
        this.fillEpayReturnUrl()
      }
    },
    currentOrigin() {
      if (typeof window !== 'undefined' && window.location && window.location.origin) {
        return window.location.origin
      }
      return ''
    },
    defaultNumber(field) {
      const defaults = {
        smtpPort: 465,
        pollIntervalMinutes: 10,
        accessLogRetentionDays: 7,
        monitorSnapshotRetentionDays: 7,
        syncRangeRetentionDays: 7,
        backendHttpPort: 80,
        backendHttpsPort: 443,
        httpListenPort: 80,
        registerBonus: 1,
        editRecordCost: 0
      }
      return defaults[field] || 0
    },
    isEnvRef(value) {
      const text = String(value || '').trim()
      return text.indexOf('env:') === 0 || (text.indexOf('${') === 0 && text.endsWith('}')) || /^[A-Z0-9]+(_[A-Z0-9]+)+$/.test(text)
    }
  }
}
</script>

<style scoped>
.config-card {
  min-height: calc(100vh - 128px);
}
.settings-nav { display:flex; gap:24px; border-bottom:1px solid var(--rd-stroke); margin-bottom:16px; }
.settings-nav button { display:flex; align-items:center; gap:6px; background:none; padding:10px 2px; font-size:14px; color:var(--rd-muted); border:0; border-bottom:3px solid transparent; cursor:pointer; }
.settings-nav button[aria-pressed=true] { border-color:var(--c-mark); font-weight:600; color:var(--rd-text); }
.section-picker { display:none; }
@media(max-width:980px) {
  .settings-nav { display:block; border:0; }
  .settings-nav button { display:none; }
  .section-picker { display:flex; align-items:center; position:relative; border-radius:6px; padding:10px 12px; gap:10px; border:1px solid var(--rd-stroke); background:var(--rd-rail); color:var(--rd-text); }
  .section-picker > i { font-size:17px; padding:6px; border-radius:6px; color:var(--brand-text); background:var(--console-yellow); }
  .section-picker span { margin-left:auto; color:var(--rd-muted); font-size:13px; }
  .section-picker select { position:absolute; top:0; left:0; width:100%; height:100%; opacity:0; cursor:pointer; font-size:16px; }
  .section-picker:focus-within { outline:2px solid var(--console-yellow); }
}
.config-form {
  max-width: 1180px;
  padding-top: 26px;
}
.config-hint {
  margin: -4px 0 20px 0;
  padding: 10px 14px;
  color: var(--brand-muted);
  background: var(--control-surface);
  border: 1px solid var(--console-line);
  border-radius: 6px;
  line-height: 20px;
}
.epay-mode-box {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  margin: -2px 0 22px 0;
  padding: 14px 16px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--control-surface);
}
.ops-provider-box {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  margin: -2px 0 22px 0;
  padding: 14px 16px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--control-surface);
}
.epay-mode-main {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 280px;
}
.ops-provider-main {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 280px;
}
.epay-mode-label {
  color: var(--brand-text);
  font-weight: 600;
}
.ops-provider-label {
  color: var(--brand-text);
  font-weight: 600;
}
.epay-mode-note,
.ops-provider-note,
.form-tip {
  color: var(--brand-muted);
  line-height: 20px;
}
.form-tip {
  margin-top: 6px;
  font-size: 12px;
}
.config-subtitle {
  margin: 8px 0 14px;
  color: var(--brand-text);
  font-weight: 600;
}
.mb16 {
  margin-bottom: 16px;
}
.ml8 {
  margin-left: 8px;
}
.result-output {
  max-height: 280px;
  overflow: auto;
  margin: 14px 0 0;
  padding: 12px;
  border-radius: 6px;
  background: var(--console-solid);
  color: #d0d5dd;
  font-size: 12px;
  line-height: 18px;
  white-space: pre-wrap;
}
.epay-v2-panel {
  margin-left: 128px;
  margin-bottom: 8px;
  padding: 18px 18px 2px;
  border: 1px solid var(--console-line);
  border-radius: 6px;
  background: var(--control-surface);
}
.advanced-collapse {
  margin-left: 128px;
  border-top: 1px solid var(--console-line);
  border-bottom: 1px solid var(--console-line);
}
.latency-line {
  margin: 14px 0;
  color: var(--brand-muted);
}
.check-list {
  margin-top: 12px;
}
.form-actions {
  padding-left: 128px;
  margin-top: 8px;
}
@media (max-width: 768px) {
  .form-actions {
    padding-left: 0;
  }
  .advanced-collapse {
    margin-left: 0;
  }
  .epay-mode-box,
  .epay-mode-main,
  .ops-provider-box,
  .ops-provider-main {
    display: block;
  }
  .epay-mode-note,
  .ops-provider-note {
    margin-top: 10px;
  }
  .epay-v2-panel {
    margin-left: 0;
  }
}
</style>
