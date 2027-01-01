// Public, versioned dictionaries are fetched from this site. No address or lookup text goes in the URL.
const worldUrl = '/static/js/registration-world.fd4b2ca81c16.json'
const auUrl = '/static/js/registration-australia.42a369bc833f.json'
export const sourceUrl = '/static/js/registration-sources.7989f638d06a.txt'
const pending = new Map()
function loadDictionary(url) {
  if (!pending.has(url)) {
    const task = fetch(url, { credentials: 'omit', referrerPolicy: 'no-referrer' })
      .then(resp => {
        if (!resp.ok) throw new Error('address data')
        return resp.json()
      })
      .then(data => {
        if (!data || !Object.keys(data).length) throw new Error('empty address data')
        return data
      })
      .catch(error => {
        pending.delete(url)
        throw error
      })
    pending.set(url, task)
  }
  return pending.get(url)
}

export async function addressCatalog(code) {
  const [all, australia] = await Promise.all([loadDictionary(worldUrl), code === 'AU' ? loadDictionary(auUrl) : null])
  const data = all[code]
  if (!data) return null
  if (!Array.isArray(data.states) || !data.cities) {
    pending.delete(worldUrl)
    throw new Error('address data')
  }
  return Object.freeze({ ...data, cities: australia || data.cities })
}

export function latinText(text) {
  const letters = { 'ß':'ss', 'ø':'o', 'Ø':'O', 'đ':'d', 'Đ':'D', 'Ł':'L', 'ł':'l', 'ı':'i', 'æ':'ae', 'Æ':'AE', 'ð':'d', 'œ':'oe', 'Œ':'OE' }
  return text.normalize('NFKC').replace(/[À-žŒœ]/g, c => letters[c] || c.normalize('NFD').replace(/[\u0300-\u036f]/g, ''))
    .replace(/[’'‘]/g, '').replace(/[‐‑‒–—−]/g, '-').replace(/[、]/g, ',').replace(/。/g, '.').replace(/\s+/g, ' ').trim()
}

export function hasHan(text) {
  return /[\u3400-\u9fff\uf900-\ufaff]/.test(text)
}
export function localPinyin(code) {
  return ['CN', 'TW', 'HK', 'MO'].includes(code)
}

function loadPinyin() {
  const path = '/static/js/registration-pinyin.1fab58a837a9.js'
  return import(/* webpackIgnore: true */ path)
}

// A suggested spelling for the holder, never a replacement for their own corrections.
export async function holderName(raw) {
  const name = raw.trim()
  const latin = /^([a-z]{2,80})\s+([a-z]{2,80})$/i.exec(name)
  if (latin) return { firstName: latin[1], lastName: latin[2] }
  const han = name.replace(/\s+/g, '')
  if (!/^[\u3400-\u9fff]{2,12}$/.test(han)) return null
  const compound = /^(欧阳|歐陽|司马|司馬|上官|诸葛|諸葛|夏侯|司徒|司空|东方|東方|皇甫|尉迟|尉遲|公孙|公孫|令狐|慕容|长孙|長孫|宇文|南宫|南宮|端木|独孤|獨孤|钟离|鍾離|闻人|聞人|拓跋|百里|澹台|西门|西門|闾丘|閭丘|公羊|公冶|万俟|萬俟|申屠|濮阳|濮陽|太史|仲孙|仲孫|轩辕|軒轅|宗政|鲜于|鮮于|第五|段干|呼延|单于|單于|公仲|东郭|東郭|羊舌|左丘|南郭|公西|巫马|巫馬)/
  const n = han.length > 2 && compound.test(han) ? 2 : 1
  const { pinyin } = await loadPinyin()
  const spell = (value, mode) => pinyin(value, { mode, type: 'array', toneType: 'none', v: true })
    .join('').replace(/^[a-z]/, ch => ch.toUpperCase())
  const lastName = spell(han.slice(0, n), 'surname')
  const firstName = spell(han.slice(n), 'normal')
  return [lastName, firstName].every(v => /^[a-z]{2,80}$/i.test(v)) ? { lastName, firstName } : null
}

export async function romanizeStreet(text) {
  // Keep complete non-Chinese runs such as 8-1, #05-02 and 2B.
  const { pinyin } = await loadPinyin()
  const input = latinText(text).replace(/重慶/g, '重庆').replace(/長沙/g, '长沙').replace(/長安/g, '长安')
  const parts = pinyin(input, { toneType: 'none', type: 'array', nonZh: 'consecutive', v: true })
  return parts.map(part => part.trim()).filter(Boolean).join(' ').replace(/\s+([.,:)]|\/)/g, '$1')
    .replace(/([(\/#])\s+/g, '$1').replace(/\s+/g, ' ').trim()
}

const localHints = {
  CN: ['省或直辖市', '城市或区县', '可输入中文街道、门牌、楼栋和房号。', '6 位数字'],
  TW: ['县市', '乡镇市区', '可输入繁体或简体。街道写路、段、巷、弄、号、楼，核对当地惯用拼写。', '按实际地址填写 3+3 码，如 110001'],
  KR: ['市或道', '市、郡或区', '地名可搜韩文或英文。街道按道路名地址的英文写法，写楼号、路名和房号。', '5 位数字，保留开头的 0'],
  MY: ['州或直辖区', '城市或邮区', '按邮寄地址填城市。街道写门牌、Jalan 路名和 Taman 花园名，保留楼层和单元。', '5 位数字，保留开头的 0'],
  AU: ['州或领地', '城市或郊区', '州可搜 NSW、VIC 等缩写。请填实际 Suburb，街道按单元号/门牌号、路名、街道类型填写。', '4 位数字，保留开头的 0'],
  HK: ['地区', '分区', '按本地英文地址写楼室、大厦、街道和门牌。请核对粤语地名的惯用拼写。', '没有邮编时请向客服确认注册商要求'],
  MO: ['地区', '堂区或城市', '按地址的英文或葡文拼写填写街道、楼宇及单位。', '没有邮编时请向客服确认注册商要求'],
  JP: ['都道府县', '市区町村', '街道用日语罗马字，含町名、丁目、番地和室号。可参考百人町的 Hyakunincho 写法。', '7 位数字，可粘贴带短横线的邮编'],
  US: ['州', '城市', '填写门牌、街名和单元号，如 10 Main St Apt 2。', '5 位数字或 ZIP+4'],
  CA: ['省或地区', '城市', '填写房号、门牌和街名，如 2-10 King St。', '如 M5V 2T6'],
  GB: ['地区', '邮政城镇', '城市填 Post Town，街道填门牌、路名和公寓号。', '如 SW1A 1AA'],
  SG: ['地区', '城市', '可在两栏填 Singapore。街道写楼号、街名和单元号，如 #02-01。', '6 位数字'],
  DE: ['联邦州', '城市', '按当地邮寄顺序填写街名和门牌号。', '5 位数字'],
  FR: ['大区', '城市', '填写门牌号、街道类型和街名，如 8 rue des Fleurs。', '5 位数字'],
  IN: ['邦或中央直辖区', '城镇或城市', '请写房号、楼名、路名和社区名，使用英文拼写。', '6 位 PIN 码'],
  BR: ['州', '市镇', '填写街道、门牌、楼室和街区。可按州缩写查找。', '8 位 CEP，可含短横线']
}
export function addressGuide(code, catalog) {
  return localHints[code] || ['省、州或地区', '城市或区', '按当地邮寄顺序写街名、门牌、楼层及房号，使用英文或当地拉丁拼写。',
    catalog && catalog.zip ? '当地格式示例 ' + catalog.zip : '2 至 15 位字母或数字，可含空格。当地无邮编请向客服确认']
}
