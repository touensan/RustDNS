<template>
  <div class="app-container ai-assistant-page">
    <div class="assistant-head">
      <div>
        <div class="assistant-kicker">AI检测</div>
        <h2>AI助手</h2>
      </div>
      <div class="head-actions">
        <el-button icon="el-icon-refresh" :loading="loadingSessions" @click="loadSessions">刷新</el-button>
        <el-button type="primary" icon="el-icon-plus" @click="newSession">新会话</el-button>
      </div>
    </div>

    <div class="assistant-shell">
      <aside class="session-panel">
        <div class="panel-title">历史对话</div>
        <div v-if="!sessions.length" class="empty-session">暂无会话</div>
        <button
          v-for="item in sessions"
          :key="item.id"
          type="button"
          class="session-item"
          :class="{ active: item.id === activeSessionId }"
          @click="selectSession(item)"
        >
          <strong>{{ cleanAssistantText(item.title || 'AI助手会话') }}</strong>
          <span>{{ sessionPreview(item) }}</span>
          <small>{{ item.updateTime || item.createTime }}</small>
        </button>
      </aside>

      <main class="chat-panel">
        <div class="mode-bar">
          <el-radio-group v-model="form.mode" size="small">
            <el-radio-button label="CHAT">聊天模式</el-radio-button>
            <el-radio-button label="DETECT">检测模式</el-radio-button>
            <el-radio-button label="SAMPLE">样本模式</el-radio-button>
          </el-radio-group>
          <el-input v-model="form.model" size="small" clearable placeholder="模型ID，留空使用当前配置" />
        </div>

        <div class="permission-strip">
          <span>权限</span>
          <em>检测文本/链接/图片</em>
          <em>生成并保存封禁样本</em>
          <em>读取检测ID和解析ID上下文</em>
          <em>连续长文本对话与附件分析</em>
        </div>

        <div v-if="form.mode === 'DETECT'" class="mode-options">
          <el-select v-model="form.sourceType" size="small" style="width:170px">
            <el-option label="自动识别" value="auto" />
            <el-option label="文本内容" value="text" />
            <el-option label="在线链接/图片链接" value="url" />
            <el-option label="图片" value="image" />
          </el-select>
          <el-input
            v-if="form.sourceType === 'url' || form.sourceType === 'auto'"
            v-model="form.targetUrl"
            size="small"
            placeholder="填写完整链接或图片链接"
          />
          <el-input
            v-if="form.sourceType === 'image'"
            v-model="form.imageUrl"
            size="small"
            placeholder="图片 URL 或上传后自动识别"
          />
        </div>
        <div v-if="form.mode === 'SAMPLE'" class="mode-options">
          <el-switch v-model="form.autoSaveSample" active-text="生成后保存到封禁样本列表" />
        </div>

        <section ref="messageBox" class="message-list" :class="{ 'is-empty': !messages.length }" v-loading="loadingMessages">
          <div v-if="!messages.length" class="message-empty">
            <i class="el-icon-chat-dot-round"></i>
            <strong>暂无对话消息</strong>
            <span>请在下方编辑器输入内容，发送后会显示在这里。</span>
          </div>
          <div v-for="message in messages" :key="message.id" class="message-row" :class="message.role.toLowerCase()">
            <div class="message-bubble">
              <div class="message-meta">
                <span>{{ message.role === 'USER' ? '管理员' : 'AI助手' }}</span>
                <small>{{ modeText(message.mode) }} · {{ message.createTime }}</small>
              </div>
              <div class="message-text" :class="{ loading: message.loading, error: message.error }">
                {{ displayText(message) }}
                <span v-if="message.loading" class="typing-dots"><b></b><b></b><b></b></span>
              </div>
              <div v-if="attachmentItems(message).length" class="message-attachments">
                <el-link
                  v-for="item in attachmentItems(message)"
                  :key="item.url"
                  :href="fullUrl(item)"
                  target="_blank"
                  type="primary"
                >
                  <i class="el-icon-paperclip"></i>{{ item.name || item.url }}
                </el-link>
              </div>
              <el-collapse v-if="message.toolResult" class="tool-result">
                <el-collapse-item title="工具结果" name="result">
                  <pre>{{ formatJson(message.toolResult) }}</pre>
                </el-collapse-item>
              </el-collapse>
            </div>
          </div>
        </section>

        <section class="composer">
          <AiRichEditor
            v-model="form.content"
            :attachments.sync="form.attachments"
            :height="210"
            :min-height="180"
            @plain-change="form.plainText = $event"
          />
          <div class="composer-footer">
            <el-button v-if="activeSessionId" icon="el-icon-delete" @click="removeSession">删除会话</el-button>
            <el-button type="primary" :loading="sending" icon="el-icon-s-promotion" @click="sendMessage">{{ sendText }}</el-button>
          </div>
        </section>
      </main>
    </div>
  </div>
</template>

<script>
import AiRichEditor from './components/AiRichEditor'
import {
  listAiAssistantSessions,
  createAiAssistantSession,
  listAiAssistantMessages,
  sendAiAssistantMessage,
  deleteAiAssistantSession
} from '@/api/dnsr1/ai'

export default {
  name: 'Dnsr1AiAssistant',
  components: { AiRichEditor },
  data() {
    return {
      loadingSessions: false,
      loadingMessages: false,
      sending: false,
      sessions: [],
      messages: [],
      activeSessionId: undefined,
      form: {
        mode: 'CHAT',
        content: '',
        plainText: '',
        sourceType: 'auto',
        targetUrl: '',
        imageUrl: '',
        model: '',
        autoSaveSample: true,
        attachments: []
      }
    }
  },
  computed: {
    sendText() {
      if (this.form.mode === 'DETECT') return '开始检测'
      if (this.form.mode === 'SAMPLE') return this.form.autoSaveSample ? '生成并保存样本' : '生成样本'
      return '发送'
    }
  },
  created() {
    this.loadSessions()
  },
  methods: {
    loadSessions() {
      this.loadingSessions = true
      listAiAssistantSessions().then(response => {
        this.sessions = response.data || []
        if (!this.activeSessionId && this.sessions.length) {
          this.selectSession(this.sessions[0])
        }
      }).finally(() => {
        this.loadingSessions = false
      })
    },
    newSession() {
      createAiAssistantSession({ mode: this.form.mode }).then(response => {
        const session = response.data
        this.sessions.unshift(session)
        this.selectSession(session)
      })
    },
    selectSession(session) {
      this.activeSessionId = session.id
      this.form.mode = session.mode || this.form.mode
      this.loadMessages()
    },
    loadMessages(force = false) {
      if (!this.activeSessionId) return
      const sessionId = this.activeSessionId
      this.loadingMessages = true
      listAiAssistantMessages(sessionId).then(response => {
        if (this.activeSessionId !== sessionId) return
        if (!force && this.messages.some(item => item.pending)) return
        this.messages = response.data || []
        this.scrollBottom()
      }).finally(() => {
        this.loadingMessages = false
      })
    },
    async sendMessage() {
      if (!this.form.plainText && !this.form.content && !this.form.targetUrl && !this.form.imageUrl && !this.form.attachments.length) {
        this.$modal.msgWarning('请输入内容或上传附件')
        return
      }
      if (this.sending) return
      const payload = {
        sessionId: this.activeSessionId,
        mode: this.form.mode,
        content: this.form.content,
        plainText: this.form.plainText,
        sourceType: this.form.sourceType,
        targetUrl: this.form.targetUrl,
        imageUrl: this.form.imageUrl,
        model: this.form.model,
        autoSaveSample: this.form.autoSaveSample,
        attachments: this.form.attachments
      }
      const fallbackText = this.messagePreview(payload)
      this.sending = true
      try {
        if (!payload.sessionId) {
          const sessionResponse = await createAiAssistantSession({ mode: payload.mode })
          const session = sessionResponse.data
          this.sessions.unshift(session)
          this.activeSessionId = session.id
          payload.sessionId = session.id
        }
        const userTempId = `tmp-user-${Date.now()}`
        const aiTempId = `tmp-ai-${Date.now()}`
        this.messages.push({
          id: userTempId,
          role: 'USER',
          mode: payload.mode,
          content: payload.content,
          plainText: fallbackText,
          attachments: JSON.stringify(payload.attachments || []),
          createTime: '刚刚',
          pending: true
        })
        this.messages.push({
          id: aiTempId,
          role: 'ASSISTANT',
          mode: payload.mode,
          plainText: this.pendingText(payload.mode),
          createTime: '处理中',
          loading: true,
          pending: true
        })
        this.bumpActiveSession(fallbackText, payload.mode)
        this.form.content = ''
        this.form.plainText = ''
        this.form.attachments = []
        this.scrollBottom()
        const response = await sendAiAssistantMessage(payload)
        const data = response.data || {}
        this.activeSessionId = data.session ? data.session.id : this.activeSessionId
        this.loadSessions()
        this.loadMessages(true)
        this.$modal.msgSuccess('AI助手已完成')
      } catch (error) {
        const current = this.messages.find(item => item.loading)
        if (current) {
          current.loading = false
          current.error = true
          current.createTime = '失败'
          current.plainText = `处理失败：${error && error.message ? error.message : '请稍后重试'}`
        }
      } finally {
        this.sending = false
      }
    },
    removeSession() {
      this.$modal.confirm('确认删除这个AI助手会话吗？').then(() => deleteAiAssistantSession(this.activeSessionId)).then(() => {
        this.$modal.msgSuccess('删除成功')
        this.activeSessionId = undefined
        this.messages = []
        this.loadSessions()
      })
    },
    scrollBottom() {
      this.$nextTick(() => {
        const box = this.$refs.messageBox
        if (box) box.scrollTop = box.scrollHeight
      })
    },
    modeText(mode) {
      return { CHAT: '聊天模式', DETECT: '检测模式', SAMPLE: '样本模式' }[mode] || '聊天模式'
    },
    pendingText(mode) {
      if (mode === 'DETECT') return 'AI助手正在检测，请稍候'
      if (mode === 'SAMPLE') return 'AI助手正在生成封禁样本，请稍候'
      return 'AI助手正在思考，请稍候'
    },
    messagePreview(payload) {
      const parts = []
      const text = this.cleanAssistantText(payload.plainText || this.stripHtml(payload.content))
      if (text) parts.push(text)
      if (payload.targetUrl) parts.push(payload.targetUrl)
      if (payload.imageUrl) parts.push(payload.imageUrl)
      if (payload.attachments && payload.attachments.length) {
        parts.push(`附件 ${payload.attachments.length} 个`)
      }
      return parts.join('\n') || '已提交'
    },
    sessionPreview(item) {
      return this.cleanAssistantText(item.lastMessage || item.mode)
    },
    bumpActiveSession(text, mode) {
      const session = this.sessions.find(item => item.id === this.activeSessionId)
      if (!session) return
      if (!session.title || session.title === '新的AI助手会话') {
        session.title = (text || 'AI助手会话').slice(0, 60)
      }
      session.mode = mode
      session.lastMessage = (text || '已发送').slice(0, 120)
      session.updateTime = '刚刚'
    },
    attachmentItems(message) {
      if (!message.attachments) return []
      try {
        return JSON.parse(message.attachments) || []
      } catch (e) {
        return []
      }
    },
    fullUrl(item) {
      const url = item.fullUrl || item.url || ''
      if (/^https?:\/\//i.test(url)) return url
      return process.env.VUE_APP_BASE_API + url
    },
    formatJson(value) {
      try {
        return JSON.stringify(JSON.parse(value), null, 2)
      } catch (e) {
        return value
      }
    },
    displayText(message) {
      return this.cleanAssistantText(message.plainText || this.stripHtml(message.content))
    },
    cleanAssistantText(value) {
      let text = String(value || '')
      text = text.replace(/\r\n/g, '\n')
      text = text.replace(/```[\s\S]*?```/g, block => block.replace(/```(?:json)?/gi, '').replace(/```/g, ''))
      text = text.replace(/`([^`]+)`/g, '$1')
      text = text.replace(/\*\*([^*]+)\*\*/g, '$1')
      text = text.replace(/__([^_]+)__/g, '$1')
      text = text.replace(/(^|[\s，。；：:])\*([^*\n]+)\*/g, '$1$2')
      text = text.replace(/[ \t]+[-*][ \t]+/g, '；')
      text = text.replace(/^[ \t]*[-*]\s+/gm, '')
      text = text.replace(/^[ \t]{0,3}#{1,6}\s*/gm, '')
      text = text.replace(/[`*']/g, '')
      text = text.replace(/[“”]/g, '"').replace(/[‘’]/g, '')
      text = text.replace(/[ \t]{2,}/g, ' ')
      text = text.replace(/\n{3,}/g, '\n\n')
      return text.trim()
    },
    stripHtml(value) {
      return String(value || '').replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim()
    }
  }
}
</script>

<style scoped>
.assistant-head,
.head-actions,
.mode-bar,
.mode-options,
.composer-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.assistant-head {
  margin-bottom: 14px;
}
.assistant-head h2 {
  margin: 4px 0 0;
  font-size: 22px;
  color: #172033;
}
.assistant-kicker {
  color: #45494f;
  font-size: 13px;
  font-weight: 700;
}
.assistant-shell {
  display: grid;
  grid-template-columns: 280px minmax(0, 1fr);
  gap: 14px;
  min-height: calc(100vh - 165px);
}
.session-panel,
.chat-panel {
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.session-panel {
  padding: 12px;
  overflow: auto;
}
.panel-title {
  margin-bottom: 10px;
  color: #172033;
  font-weight: 700;
}
.session-item {
  display: block;
  width: 100%;
  margin-bottom: 8px;
  padding: 10px;
  border: 1px solid #edf1f7;
  border-radius: var(--r-md);
  background: #fff;
  color: #344054;
  text-align: left;
  cursor: pointer;
}
.session-item.active {
  border-color: #45494f;
  background: #f6f7f8;
}
.session-item strong,
.session-item span,
.session-item small {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.session-item strong {
  color: #172033;
}
.session-item span {
  margin: 4px 0;
  color: #667085;
  font-size: 12px;
}
.session-item small {
  color: #98a2b3;
}
.empty-session {
  color: #98a2b3;
  line-height: 1.7;
}
.chat-panel {
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 14px;
}
.mode-bar .el-input {
  max-width: 260px;
}
.permission-strip {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin: 12px 0;
}
.permission-strip span,
.permission-strip em {
  padding: 5px 9px;
  border-radius: 999px;
  font-size: 12px;
  font-style: normal;
}
.permission-strip span {
  background: #172033;
  color: #fff;
}
.permission-strip em {
  background: #f2f4f7;
  color: #344054;
}
.mode-options {
  justify-content: flex-start;
  margin-bottom: 12px;
}
.mode-options .el-input {
  max-width: 520px;
}
.message-list {
  flex: 1;
  min-height: 330px;
  max-height: calc(100vh - 455px);
  overflow: auto;
  padding: 12px;
  border: 1px solid #edf1f7;
  border-radius: var(--r-md);
  background: #f6f7f8;
}
.message-list.is-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  border-style: dashed;
  background: #fff;
}
.message-empty {
  width: min(430px, 100%);
  padding: 28px 24px;
  border: 1px solid #edf1f7;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #98a2b3;
  text-align: center;
  line-height: 1.7;
  pointer-events: none;
}
.message-empty i,
.message-empty strong,
.message-empty span {
  display: block;
}
.message-empty i {
  margin-bottom: 8px;
  color: #45494f;
  font-size: 30px;
}
.message-empty strong {
  color: #344054;
  font-size: 15px;
}
.message-row {
  display: flex;
  margin-bottom: 12px;
}
.message-row.assistant {
  justify-content: flex-start;
}
.message-row.user {
  justify-content: flex-end;
}
.message-bubble {
  width: min(760px, 88%);
  padding: 12px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #fff;
}
.message-row.user .message-bubble {
  border-color: #cdd1d6;
  background: #f6f7f8;
}
.message-meta {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 8px;
  color: #667085;
  font-size: 12px;
}
.message-meta span {
  color: #172033;
  font-weight: 700;
}
.message-text {
  white-space: pre-wrap;
  word-break: break-word;
  line-height: 1.7;
  color: #344054;
}
.message-text.loading {
  color: #667085;
}
.message-text.error {
  color: #f04438;
}
.typing-dots {
  display: inline-flex;
  gap: 4px;
  margin-left: 6px;
  vertical-align: middle;
}
.typing-dots b {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: #98a2b3;
  animation: aiTyping 1s infinite ease-in-out;
}
.typing-dots b:nth-child(2) {
  animation-delay: .15s;
}
.typing-dots b:nth-child(3) {
  animation-delay: .3s;
}
@keyframes aiTyping {
  0%, 80%, 100% {
    opacity: .35;
    transform: translateY(0);
  }
  40% {
    opacity: 1;
    transform: translateY(-3px);
  }
}
.message-attachments {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 8px;
}
.tool-result {
  margin-top: 8px;
}
.tool-result pre {
  max-height: 260px;
  overflow: auto;
  margin: 0;
  padding: 10px;
  border-radius: var(--r-md);
  background: #181b20;
  color: #fff6c4;
  white-space: pre-wrap;
}
.composer {
  margin-top: 12px;
}
.composer-footer {
  margin-top: 10px;
}
@media (max-width: 960px) {
  .assistant-shell {
    grid-template-columns: 1fr;
  }
  .session-panel {
    max-height: 220px;
  }
  .mode-bar {
    align-items: flex-start;
    flex-direction: column;
  }
  .mode-bar .el-input {
    max-width: 100%;
  }
}
</style>
