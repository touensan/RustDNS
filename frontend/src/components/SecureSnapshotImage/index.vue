<template>
  <img v-if="objectUrl" :src="objectUrl" :alt="alt" loading="lazy" decoding="async" @error="imageFailed" />
  <span v-else class="secure-snapshot-image-state" :class="{ 'is-error': failed }">
    <i :class="failed ? 'el-icon-warning-outline' : 'el-icon-loading'"></i>
    <small>{{ failed ? '加载失败' : '安全加载中' }}</small>
  </span>
</template>

<script>
import request from '@/utils/request'

export default {
  name: 'SecureSnapshotImage',
  props: {
    snapshotId: { type: [Number, String], required: true },
    resource: { type: String, required: true },
    alt: { type: String, default: '快照图片' }
  },
  data() {
    return { objectUrl: '', failed: false, requestToken: 0 }
  },
  watch: { snapshotId: 'load', resource: 'load' },
  created() { this.load() },
  beforeDestroy() { this.requestToken += 1; this.revoke() },
  methods: {
    load() {
      const token = ++this.requestToken
      this.revoke()
      this.failed = false
      if (!this.snapshotId || !this.resource) { this.failed = true; return }
      request({
        url: `/dnsr1/ai/admin/snapshots/${this.snapshotId}/artifact`,
        method: 'get', params: { resource: this.resource },
        responseType: 'blob', timeout: 30000, hideErrorMessage: true
      }).then(blob => {
        if (token !== this.requestToken) return
        if (!(blob instanceof Blob) || !blob.size) throw new Error('空文件')
        // Downloads may use text/plain or application/octet-stream. SVG image decoding
        // requires its image MIME type; keep the original bytes in an img Blob URL.
        const match = String(this.resource).match(/\.(svg|png|jpe?g|gif|webp|avif|bmp|ico)(?:[?#].*)?$/i)
        const mimeTypes = {
          svg: 'image/svg+xml', png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg',
          gif: 'image/gif', webp: 'image/webp', avif: 'image/avif', bmp: 'image/bmp', ico: 'image/x-icon'
        }
        const type = match && mimeTypes[match[1].toLowerCase()]
        this.objectUrl = URL.createObjectURL(type && blob.type !== type ? new Blob([blob], { type }) : blob)
      }).catch(() => { if (token === this.requestToken) this.failed = true })
    },
    imageFailed() { this.failed = true; this.revoke() },
    revoke() {
      if (this.objectUrl) URL.revokeObjectURL(this.objectUrl)
      this.objectUrl = ''
    }
  }
}
</script>
