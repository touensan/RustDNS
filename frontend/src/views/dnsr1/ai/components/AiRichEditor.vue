<template>
  <div class="ai-rich-editor">
    <div class="ai-editor-toolbar">
      <el-upload
        :action="uploadUrl"
        :headers="headers"
        :show-file-list="false"
        :before-upload="beforeUpload"
        :on-success="uploadSuccess"
        :on-error="uploadError"
        accept=".png,.jpg,.jpeg,.gif,.webp,.svg,.html,.htm,.json,.txt,.md"
      >
        <el-button size="mini" icon="el-icon-upload2">上传附件</el-button>
      </el-upload>
      <el-button size="mini" icon="el-icon-link" @click="insertOnlineLink">插入链接</el-button>
    </div>
    <Editor
      v-model="innerValue"
      :height="height"
      :min-height="minHeight"
      :file-size="fileSize"
      @on-change="handleEditorChange"
    />
    <div v-if="innerAttachments.length" class="attachment-list">
      <div v-for="(item, index) in innerAttachments" :key="item.url + index" class="attachment-item">
        <i :class="attachmentIcon(item)"></i>
        <span>{{ item.name || item.url }}</span>
        <el-button type="text" size="mini" @click="appendAttachmentLink(item)">插入</el-button>
        <el-button type="text" size="mini" class="danger" @click="removeAttachment(index)">删除</el-button>
      </div>
    </div>
  </div>
</template>

<script>
import { getToken } from '@/utils/auth'

export default {
  name: 'AiRichEditor',
  props: {
    value: {
      type: String,
      default: ''
    },
    attachments: {
      type: Array,
      default: () => []
    },
    height: {
      type: Number,
      default: 180
    },
    minHeight: {
      type: Number,
      default: 160
    },
    fileSize: {
      type: Number,
      default: 10
    }
  },
  data() {
    return {
      innerValue: this.value || '',
      innerAttachments: [...this.attachments],
      uploadUrl: process.env.VUE_APP_BASE_API + '/common/upload',
      baseUrl: process.env.VUE_APP_BASE_API,
      headers: {
        Authorization: 'Bearer ' + getToken()
      }
    }
  },
  watch: {
    value(value) {
      if (value !== this.innerValue) {
        this.innerValue = value || ''
      }
    },
    attachments: {
      handler(value) {
        this.innerAttachments = [...(value || [])]
      },
      deep: true
    },
    innerValue(value) {
      this.$emit('input', value)
    }
  },
  methods: {
    handleEditorChange({ text }) {
      this.$emit('plain-change', text || '')
    },
    beforeUpload(file) {
      const ext = (file.name.split('.').pop() || '').toLowerCase()
      const allowed = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'html', 'htm', 'json', 'txt', 'md']
      if (allowed.indexOf(ext) === -1) {
        this.$modal.msgError('仅支持图片、html、json、txt、md 附件')
        return false
      }
      if (this.fileSize && file.size / 1024 / 1024 > this.fileSize) {
        this.$modal.msgError(`附件大小不能超过 ${this.fileSize}MB`)
        return false
      }
      return true
    },
    uploadSuccess(res, file) {
      if (res.code !== 200) {
        this.$modal.msgError(res.msg || '上传失败')
        return
      }
      const item = {
        name: res.originalFilename || file.name,
        url: res.fileName,
        fullUrl: res.url || (this.baseUrl + res.fileName),
        type: file.raw ? file.raw.type : '',
        size: file.size || 0
      }
      this.innerAttachments.push(item)
      this.emitAttachments()
      if (this.isImage(item)) {
        this.appendHtml(`<p><img src="${this.baseUrl + item.url}" /></p>`)
      }
      this.$modal.msgSuccess('附件已上传')
    },
    uploadError() {
      this.$modal.msgError('上传失败，请重试')
    },
    insertOnlineLink() {
      this.$prompt('请输入完整在线链接', '插入在线链接', {
        confirmButtonText: '插入',
        cancelButtonText: '取消',
        inputPlaceholder: '填写完整在线链接'
      }).then(({ value }) => {
        if (!value) return
        const url = value.trim()
        this.appendHtml(`<p><a href="${this.escapeAttr(url)}" target="_blank">${this.escapeText(url)}</a></p>`)
      }).catch(() => {})
    },
    appendAttachmentLink(item) {
      const href = item.fullUrl || (this.baseUrl + item.url)
      this.appendHtml(`<p><a href="${this.escapeAttr(href)}" target="_blank">${this.escapeText(item.name || href)}</a></p>`)
    },
    appendHtml(html) {
      this.innerValue = `${this.innerValue || ''}${html}`
      this.$emit('input', this.innerValue)
    },
    removeAttachment(index) {
      this.innerAttachments.splice(index, 1)
      this.emitAttachments()
    },
    emitAttachments() {
      this.$emit('update:attachments', this.innerAttachments)
      this.$emit('attachments-change', this.innerAttachments)
    },
    attachmentIcon(item) {
      return this.isImage(item) ? 'el-icon-picture-outline' : 'el-icon-document'
    },
    isImage(item) {
      const type = (item.type || '').toLowerCase()
      const url = (item.url || '').toLowerCase()
      return type.indexOf('image/') === 0 || /\.(png|jpg|jpeg|gif|webp|svg)$/.test(url)
    },
    escapeText(text) {
      return String(text || '').replace(/[<>&]/g, char => ({ '<': '&lt;', '>': '&gt;', '&': '&amp;' }[char]))
    },
    escapeAttr(text) {
      return this.escapeText(text).replace(/"/g, '&quot;')
    }
  }
}
</script>

<style scoped>
.ai-editor-toolbar {
  display: flex;
  gap: 8px;
  margin-bottom: 8px;
}
.attachment-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 8px;
}
.attachment-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 7px 9px;
  border: 1px solid #e5e9f2;
  border-radius: var(--r-md);
  background: #f6f7f8;
  color: #344054;
}
.attachment-item span {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.attachment-item .danger {
  color: #f56c6c;
}
</style>
