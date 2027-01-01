<template>
  <div class="reg-choice">
    <div class="el-input">
      <input ref="box" class="el-input__inner" type="text" role="combobox" autocomplete="off" autocapitalize="off"
        spellcheck="false" :maxlength="editable ? 80 : 254" :aria-label="label" aria-autocomplete="list"
        :aria-expanded="String(showList)" :aria-controls="showList ? listId : null"
        :aria-activedescendant="active >= 0 ? listId + '-' + active : null"
        :placeholder="open && !editable && selected ? selected.label : placeholder"
        :value="open ? query : display" @focus="begin" @click="begin" @blur="finish" @input="type"
        @compositionstart="composing = true" @compositionend="endComposition" @keydown="keydown" />
      <button v-if="items.length && !searchOnly" type="button" class="reg-arrow" tabindex="-1" :aria-label="open ? '收起选项' : '展开选项'"
        @mousedown.prevent @click="toggle"><i :class="open ? 'el-icon-arrow-up' : 'el-icon-arrow-down'" /></button>
    </div>
    <ul v-if="showList" :id="listId" ref="list" class="reg-options" role="listbox" :aria-label="label" @mousedown.prevent @scroll.passive="more">
      <li v-for="(row,index) in visible" :id="listId + '-' + index" :key="index" role="option"
        :aria-selected="String(row === selected)" :class="{active: active === index}" @click="choose(row)">
        <span>{{ row.label }}<small v-if="row.parent">{{ row.parent }}</small></span>
        <span v-if="editable && row.label !== row.value" class="reg-latin">{{ row.value }}</span>
        <span v-else-if="row.hint" class="reg-latin">{{ row.hint }}</span>
        <span v-if="row.postal && row.postal.length && postalQuery" class="reg-latin">{{ postalHint(row) }}</span>
      </li>
      <li v-if="!matches.length" class="reg-empty" role="presentation">{{ editable ? '未匹配，可填英文或拼音' : '没有匹配项' }}</li>
    </ul>
  </div>
</template>
<script>
import { regionKey } from '@/utils/registrationRegions'

export default {
  name: 'RegistrationPicker',
  props: { value: [String, Number], items: Array, label: String, placeholder: String, editable: Boolean, searchOnly: Boolean },
  data() { return { open: false, query: '', filtering: false, active: -1, composing: false, limit: 50 } },
  computed: {
    listId() { return 'reg-options-' + this._uid },
    selected() { return this.items.find(row => row.value === this.value) },
    display() { return this.editable ? this.value || '' : this.selected ? this.selected.label : '' },
    matches() {
      const key = this.filtering && regionKey(this.query)
      if (!key) return this.items.filter(row => !row.parent)
      const exact = [], partial = []
      for (const row of this.items) {
        const keys = row.keys || [regionKey(row.label)]
        if (keys.includes(key)) exact.push(row)
        else if (keys.some(s => s.includes(key))) partial.push(row)
      }
      return exact.concat(partial)
    },
    visible() { return this.matches.slice(0, this.limit) },
    postalQuery() { return this.filtering && /^\d+$/.test(this.query.trim()) ? this.query.trim() : '' },
    showList() { return this.open && this.items.length > 0 && (!this.searchOnly || (this.filtering && !!this.query.trim())) }
  },
  watch: {
    showList(visible) {
      if (visible) this.$nextTick(this.reveal)
    }
  },
  beforeDestroy() { this.stopWatching() },
  methods: {
    more(e) {
      const el = e.currentTarget
      if (el.scrollTop + el.clientHeight >= el.scrollHeight - 60) this.limit += 50
    },
    postalHint(row) {
      return row.postal.filter(code => code.includes(this.postalQuery)).slice(0, 3).join(' · ')
    },
    begin() {
      if (this.open) return
      this.limit = 50
      this.query = this.editable ? this.display : ''
      this.active = -1
      this.filtering = this.editable && !!this.query && !this.selected
      this.open = true
      this.$emit('focus')
      if (window.visualViewport) window.visualViewport.addEventListener('resize', this.reveal)
    },
    // The list lives in the same grid cell as the input. Only scroll the form to make room for the keyboard.
    reveal() {
      const list = this.$refs.list, body = this.$el.closest('.el-dialog__body')
      if (!list || !body) return
      const vp = window.visualViewport, box = this.$refs.box.getBoundingClientRect()
      const bounds = body.getBoundingClientRect()
      const top = Math.max(bounds.top, vp ? vp.offsetTop : 0) + 6
      const bottom = Math.min(bounds.bottom, vp ? vp.offsetTop + vp.height : window.innerHeight) - 6
      const needed = list.getBoundingClientRect().bottom - bottom
      if (box.top < top || needed > 0) body.scrollTop += Math.min(box.top - top, Math.max(0, needed))
    },
    stopWatching() {
      if (window.visualViewport) window.visualViewport.removeEventListener('resize', this.reveal)
    },
    type(e) {
      if (!this.open) this.begin()
      this.query = e.target.value
      if (this.composing || e.isComposing) return
      this.limit = 50
      this.filtering = true
      this.active = -1
      if (this.editable) this.$emit('input', this.query)
      if (this.$refs.list) this.$refs.list.scrollTop = 0
    },
    endComposition(e) {
      this.composing = false
      if (this.open) this.type(e)
    },
    close() {
      this.stopWatching()
      this.open = false
      this.active = -1
      this.composing = false
    },
    choose(row) {
      this.close()
      this.$emit('change', row.value)
      this.$refs.box.blur()
    },
    finish() {
      if (!this.open) return
      const raw = this.$refs.box.value
      this.close()
      if (this.editable) this.$emit('change', raw)
      else if (raw) {
        const exact = this.matches.filter(row => row.keys && row.keys.includes(regionKey(raw)))
        if (exact.length === 1) this.$emit('change', exact[0].value)
      }
    },
    toggle() {
      if (this.open) this.$refs.box.blur()
      else { this.$refs.box.focus(); this.begin() }
    },
    keydown(e) {
      if (this.composing || e.isComposing || e.keyCode === 229) return
      if (!['ArrowDown', 'ArrowUp', 'Enter', 'Escape'].includes(e.key)) return
      if (e.key === 'Escape' && !this.open) return
      e.preventDefault()
      e.stopPropagation()
      if (e.key === 'Escape') {
        if (!this.editable) this.close()
        this.$refs.box.blur()
        return
      }
      if (e.key === 'Enter') {
        if (this.showList && this.matches[this.active]) this.choose(this.matches[this.active])
        else this.$refs.box.blur()
        return
      }
      this.begin()
      if (!this.showList) return
      const last = this.matches.length - 1
      if (last < 0) return
      this.active = e.key === 'ArrowDown' ? Math.min(last, this.active + 1) : this.active <= 0 ? last : this.active - 1
      this.limit = Math.max(this.limit, this.active + 1)
      this.$nextTick(() => {
        const list = this.$refs.list, item = list && list.children[this.active]
        if (!item) return
        const rect = item.getBoundingClientRect(), bounds = list.getBoundingClientRect()
        if (rect.top < bounds.top) list.scrollTop += rect.top - bounds.top
        else if (rect.bottom > bounds.bottom) list.scrollTop += rect.bottom - bounds.bottom
      })
    }
  }
}
</script>
