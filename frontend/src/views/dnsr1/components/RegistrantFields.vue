<template>
  <div class="reg-fields">
    <div class="reg-label"><b>持有人资料</b><el-button type="text" icon="el-icon-user" @click="fill">{{ verified ? '填入实名资料' : '一键填入账号资料' }}</el-button></div>
    <div v-if="verified && value.firstName === account.firstName && value.lastName === account.lastName"
      class="reg-muted">已带入实名，请核对姓、名和拼写，可直接修改。</div>
    <div v-else-if="manualName" class="reg-muted">未能识别实名拼写，请用英文或拼音填写姓名。</div>
    <div class="reg-grid" :class="{ 'reg-international': value.country !== 'CN' }">
      <label v-for="k in ['lastName','firstName','email']" :key="k" :class="{ wide: k === 'email' }" :data-field="k">
        {{ labels[k] }}
        <el-input :value="value[k]" :maxlength="k === 'email' ? 254 : 80" :type="k === 'email' ? 'email' : 'text'"
          :placeholder="{ lastName: '拼音，如 Zhang', firstName: '拼音，如 Ming', email: '请使用能收到验证邮件的邮箱' }[k]"
          @input="put(k,$event)" @blur="check(k)" />
        <small v-if="errors[k]" role="alert">{{ errors[k] }}</small>
      </label>
      <div class="wide" data-field="country">
        <div class="reg-label"><span>国家或地区</span><span class="reg-muted">自动匹配电话区号</span></div>
        <registration-picker :value="value.country" label="国家或地区" :items="choices"
          placeholder="搜索中文、英文、代码或区号" @change="change" />
        <div class="reg-presets">
          <button v-for="item in common" :key="item.code" type="button" :class="{selected: item.code === value.country}" @click="change(item.code)">{{ item.name }}</button>
        </div>
        <small v-if="errors.country" role="alert">{{ errors.country }}</small>
      </div>
      <div v-if="region" class="reg-sample wide reg-current">
        <div class="reg-label">
          <b>{{ region.name }} · {{ manual ? '手动填写' : '地址填写' }}</b>
          <el-button v-if="states.length && !loadFailed" type="text" @click="manual = !manual">{{ manual ? '使用地区列表' : '手动填写' }}</el-button>
          <el-button v-else-if="loadFailed" type="text" @click="loadRegions">重试加载</el-button>
        </div>
        <div v-if="!manual && sample && !value.state && !value.city" class="reg-label">
          <span>{{ sample[0] }} · {{ sample[1] }}</span>
          <el-button type="text" @click="apply">选用此省市</el-button>
        </div>
        <div v-else-if="!manual && province && province.label !== province.value">{{ province.label }}{{ town ? ' · ' + town.label : '' }}</div>
        <div v-if="loading" role="status">正在加载地区，可直接输入英文。</div>
        <div v-else class="reg-place-tip">{{ placeTip }}</div>
      </div>
      <div v-for="k in ['state','city']" :key="k" :data-field="k">
        {{ guide[k === 'state' ? 0 : 1] }}
        <registration-picker :value="value[k]" editable :label="guide[k === 'state' ? 0 : 1]"
          :search-only="k === 'city' && limitedCities" :items="manual ? [] : k === 'state' ? states : towns" :placeholder="placePlaceholder(k)"
          @input="put(k,$event)" @focus="startEdit(k)" @change="check(k,$event)" />
        <small v-if="errors[k]" role="alert">{{ errors[k] }}</small>
      </div>
      <div v-if="!value.state && value.city" class="wide"><el-button type="text" @click="put('state', value.city)">无省州，使用城市名</el-button></div>
      <div class="wide" data-field="address">
        <div class="reg-label">
          <span>街道地址</span>
          <span v-if="canConvert" class="reg-muted">中文自动转拼音</span>
          <el-button v-else-if="canOfferPinyin" type="text" @click="writeStreet(value.address, true)">中文转拼音</el-button>
        </div>
        <el-input :value="original === null ? value.address : original" maxlength="256" aria-label="街道地址"
          :placeholder="canConvert ? '中文或英文，含门牌、街道及房号' : '门牌、街道、楼室的英文写法'"
          @input="writeStreet" @blur="checkStreet" />
        <div v-if="original !== null" class="reg-transcription">
          <div class="reg-label"><b>提交给注册商的地址</b>
            <el-button v-if="edited || conversionFailed" type="text" @click="writeStreet(original, true)">重新生成</el-button>
          </div>
          <span v-if="converting" role="status">正在本机转换拼音…</span>
          <template v-else>
            <el-input type="textarea" :autosize="{ minRows: 2, maxRows: 6 }" :value="value.address" aria-label="提交给注册商的地址" placeholder="输入英文或拼音" @input="editStreet" @blur="checkStreet" />
            <div class="reg-help">{{ conversionFailed ? '未能自动转换，请在上方补充英文或拼音。' : '请核对多音字和门牌，可直接修改。只提交这一栏。' }}</div>
          </template>
        </div>
        <small v-if="errors.address" role="alert">{{ errors.address }}</small>
        <div class="reg-help">{{ guide[2] }}</div>
        <div v-if="sample && !value.address && !original" class="reg-help">{{ sample[2] }}</div>
      </div>
      <label class="wide" data-field="postalCode">邮编
        <el-input :value="value.postalCode" maxlength="18" placeholder="填写实际邮编" @input="put('postalCode',$event)" @blur="check('postalCode')" />
        <small v-if="errors.postalCode" role="alert">{{ errors.postalCode }}</small>
        <div class="reg-help">{{ guide[3] }}</div>
      </label>
      <div class="wide reg-phone">
        <label data-field="phoneCountryCode">电话区号
          <el-input :value="value.phoneCountryCode" maxlength="4" type="tel" placeholder="区号" @input="put('phoneCountryCode',$event)" @blur="check('phoneCountryCode')"><template slot="prepend">+</template></el-input>
          <small v-if="errors.phoneCountryCode" role="alert">{{ errors.phoneCountryCode }}</small>
        </label>
        <label data-field="phone">电话号码
          <el-input :value="value.phone" maxlength="32" type="tel" placeholder="不含国际区号" @input="put('phone',$event)" @blur="check('phone')" />
          <small v-if="errors.phone" role="alert">{{ errors.phone }}</small>
        </label>
      </div>
      <div class="wide reg-help reg-credit">地名为填写参考，请核对实际邮寄地址。<a :href="sourceUrl" target="_blank" rel="noopener noreferrer">数据来源</a></div>
    </div>
  </div>
</template>
<script>
import RegistrationPicker from './RegistrationPicker'
import { countries, provinces, localities, examples, exactPlace, regionKey } from '@/utils/registrationRegions'
import { sourceUrl, addressGuide, addressCatalog, localPinyin, latinText, hasHan, romanizeStreet } from '@/utils/registrationAddress'

const labels = { lastName: '姓', firstName: '名', email: '验证邮箱', country: '国家或地区', state: '省或州', city: '城市或区', address: '街道地址', postalCode: '邮编', phoneCountryCode: '电话区号', phone: '电话号码' }
function clean(k, text, holder) {
  const value = String(text || '').trim()
  if (k === 'address') return latinText(value)
  if (k === 'phoneCountryCode') return value.replace(/^\+/, '')
  if (k === 'postalCode') return value.replace(/[-‐－]/g, '')
  if (k === 'phone') {
    let n = value.replace(/[\s()-]/g, '')
    const prefix = clean('phoneCountryCode', holder.phoneCountryCode)
    if (prefix && n.startsWith('+' + prefix)) n = n.slice(1 + prefix.length)
    return prefix === '81' && /^0\d{9,10}$/.test(n) ? n.slice(1) : n
  }
  return value
}
function error(k, v) {
  if (!v) return '请' + (k === 'country' ? '选择' : '填写') + labels[k]
  if (['firstName','lastName'].includes(k) && !/^[A-Za-z0-9 .,]{2,80}$/.test(v)) return '请用英文或拼音，至少 2 个字符'
  if (k === 'email' && (v.includes('..') || v.length > 254 || !/^[A-Za-z0-9_.+%-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,63}$/.test(v))) return '请检查邮箱格式'
  if (k === 'country' && !countries.some(c => c.code === v)) return '请选择有效的国家或地区'
  if (['state','city'].includes(k) && !/^[a-zA-Z0-9 ]{2,80}$/.test(v)) return '请选完整地名或填英文、拼音，限 2 至 80 个字符'
  if (k === 'address' && !/^[a-zA-Z0-9 .,:/#()-]{4,256}$/.test(v)) return '请用英文或拼音填写门牌和街道，至少 4 个字符'
  if (['address','state','city'].includes(k)) {
    const plain = v.replace(/[^A-Za-z0-9]/g, '').toLowerCase()
    if (new Set(plain).size < 2 || /^(none|unknown|null|na|empty|undefined|yok|bilinmiyor)$/.test(plain)) return '请填写真实的' + labels[k]
  }
  if (k === 'postalCode' && !/^[a-zA-Z0-9 ]{2,15}$/.test(v)) return '请用 2 至 15 位字母、数字或空格填写邮编'
  if (k === 'phoneCountryCode' && !/^[1-9][0-9]{0,2}$/.test(v)) return '请输入 1 至 3 位区号'
  if (k === 'phone' && !/^\d{5,16}$/.test(v)) return '请核对区号，并填写 5 至 16 位数字'
  return ''
}

export default {
  name: 'RegistrantFields',
  components: { RegistrationPicker },
  props: { value: Object, account: Object, verified: Boolean, manualName: Boolean },
  data() {
    return { labels, sourceUrl, common: ['CN','HK','MO','TW','JP','KR','MY','SG','AU','US'].map(code => countries.find(c => c.code === code)),
      errors: {}, priorState: '', catalog: null, manual: false, loading: false, loadFailed: false,
      original: null, converting: false, conversionFailed: false, edited: false, generation: 0 }
  },
  computed: {
    choices() {
      return countries.map(c => ({ label: c.name + ' · ' + c.code, value: c.code,
        keys: [regionKey(c.search), regionKey(c.name), regionKey(c.code)], hint: c.dial && '+' + c.dial }))
    },
    states() { return Object.freeze(provinces(this.value.country, this.catalog)) },
    towns() { return Object.freeze(localities(this.value.country, this.province, this.catalog)) },
    province() { return exactPlace(this.states, this.value.state) },
    town() { return exactPlace(this.towns, this.value.city) },
    region() { return countries.find(c => c.code === this.value.country) },
    sample() { return this.region && examples[this.region.code] },
    guide() { return addressGuide(this.value.country, this.catalog) },
    canConvert() { return localPinyin(this.value.country) },
    canOfferPinyin() { return this.original === null && hasHan(this.value.address || '') && !/[\u3040-\u30ff\uac00-\ud7af]/.test(this.value.address) },
    limitedCities() { return !['CN','TW','KR','MY','AU','HK','BR','CL'].includes(this.value.country) },
    postalSearch() { return ['AU','MY'].includes(this.value.country) },
    placeTip() {
      if (this.manual || !this.states.length || this.loadFailed) {
        const prefix = this.loadFailed ? '地区列表暂不可用。' : ''
        return prefix + '用英文或当地拉丁拼写填写，每栏 2 至 80 个字符。没有省州时，可重复填写城市。'
      }
      if (this.value.state && !this.towns.length) return '请直接填写城市的英文或当地拉丁拼写。无省州时，两栏可填同一城市。'
      if (this.postalSearch) return '先选' + this.guide[0] + '，再按地名或邮编查找。未收录的可直接填英文。'
      if (this.limitedCities) return '城市请用英文或当地拉丁拼写填写。输入时只提示部分常用地名，可以直接手填。'
      if (this.value.country === 'CN') return '中文查找市、区县，选中后自动填入拼音。'
      if (this.value.country === 'TW') return '先选县市，再查乡镇市区。简体、繁体和英文均可搜索。'
      if (this.value.country === 'KR') return '可按韩文、英文或中文查找。选中后自动填入拉丁拼写。'
      return '列表提供常用地名，未收录的省市请直接输入英文或当地拉丁拼写。'
    }
  },
  watch: {
    'value.country': {
      immediate: true,
      handler(code, old) {
        this.manual = false
        this.loadRegions()
        if (old !== code) {
          const raw = this.original === null ? this.value.address : this.original
          if (hasHan(raw || '')) this.writeStreet(raw)
        }
      }
    }
  },
  beforeDestroy() { this.generation++ },
  methods: {
    async loadRegions() {
      const code = this.value.country
      this.catalog = null
      this.loadFailed = false
      this.loading = !!code && code !== 'CN'
      if (!this.loading) return
      try {
        const data = await addressCatalog(code)
        if (this.value.country === code) this.catalog = data
      } catch {
        if (this.value.country === code) this.loadFailed = true
      } finally {
        if (this.value.country === code) this.loading = false
      }
    },
    placePlaceholder(k) {
      if (this.manual || !(k === 'state' ? this.states : this.towns).length) return '英文或拼音'
      if (this.value.country === 'CN') return '中文或拼音'
      if (k === 'city' && this.limitedCities) return '手填城市，可搜常用地名'
      if (k === 'city' && this.postalSearch) return '地名或邮编'
      return '搜索或输入'
    },
    async writeStreet(raw, requested = false) {
      const revision = ++this.generation
      this.edited = false
      this.conversionFailed = false
      this.converting = false
      if (!(this.canConvert || requested) || !hasHan(raw)) {
        this.original = null
        this.put('address', raw)
        return
      }
      this.original = raw
      this.converting = true
      this.put('address', '')
      try {
        const result = await romanizeStreet(raw)
        if (revision !== this.generation) return
        if (!result || hasHan(result)) this.conversionFailed = true
        else this.put('address', result)
      } catch {
        if (revision === this.generation) this.conversionFailed = true
      } finally {
        if (revision === this.generation) this.converting = false
      }
    },
    editStreet(v) {
      this.edited = true
      this.put('address', v)
    },
    checkStreet() {
      if (!this.converting) this.check('address')
    },
    fieldError(k, value) {
      if (k === 'address') {
        if (this.converting) return '正在转换，请核对拼音后再提交'
        if (this.original !== null && !value) return '请补充提交给注册商的英文或拼音地址'
        if (value.length > 256) return '拼写超过 256 个字符，请精简后再提交'
      }
      if (k === 'city' && this.postalSearch && /^\d+$/.test(value)) return '请选择地名或输入英文名称，邮编请另填'
      return error(k, value)
    },
    normalize(k, raw) {
      if (k === 'state' || k === 'city') {
        const match = !this.manual && exactPlace(k === 'state' ? this.states : this.towns, raw)
        if (match) return match.value
        return latinText(String(raw || '')).replace(/[-.,]+/g, ' ').replace(/ +/g, ' ').trim()
      }
      return clean(k, raw, this.value)
    },
    startEdit(k) {
      if (k === 'state') this.priorState = this.normalize(k, this.value.state)
      if (!this.value[k]) this.$delete(this.errors, k)
    },
    fill() {
      this.$emit('input', { ...this.value, ...this.account })
      Object.keys(this.account).forEach(k => this.$delete(this.errors, k))
    },
    put(k, v) {
      this.$emit('input', { ...this.value, [k]: v })
      this.$delete(this.errors, k)
    },
    change(code) {
      if (code === this.value.country) return
      const next = { ...this.value, country: code, state: '', city: '' }
      if (!next.phoneCountryCode || (this.region && next.phoneCountryCode === this.region.dial)) {
        next.phoneCountryCode = countries.find(c => c.code === code).dial
      }
      this.$emit('input', next)
      for (const k of ['country','state','city','phoneCountryCode']) this.$delete(this.errors, k)
    },
    apply() {
      this.$emit('input', { ...this.value, state: this.sample[0], city: this.sample[1] })
      this.$delete(this.errors, 'state')
      this.$delete(this.errors, 'city')
    },
    check(k, raw = this.value[k]) {
      const v = this.normalize(k, raw)
      if (k === 'state' && this.priorState && this.priorState !== v) {
        this.$emit('input', { ...this.value, state: v, city: '' })
        this.$delete(this.errors, 'city')
      } else if (v !== (this.value[k] || '')) this.put(k, v)
      this.$set(this.errors, k, this.fieldError(k, v))
    },
    validate() {
      const next = { ...this.value }
      let first
      for (const k of Object.keys(labels)) {
        next[k] = this.normalize(k, next[k])
        this.$set(this.errors, k, this.fieldError(k, next[k]))
        if (!first && this.errors[k]) first = k
      }
      this.$emit('input', next)
      if (!first) return next
      this.$nextTick(() => {
        const el = this.$el.querySelector('[data-field="' + first + '"]')
        const field = el.querySelector('.reg-transcription textarea') || el.querySelector('input')
        field.focus({ preventScroll: true })
        el.scrollIntoView({ block: 'center' })
      })
      return null
    }
  }
}
</script>
