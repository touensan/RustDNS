import { mainland } from './registrationChina'
import { latinText } from './registrationAddress'

// Only use ISO alpha-2 entries accepted by the registration API. Phone prefixes are suggestions,
// never grounds to infer a registrant's address. A dash means there is no single local default.
const calling = `
CN86 HK852 MO853 TW886 JP81 US1 SG65 GB44 CA1 AU61 DE49 KR82
AD376 AE971 AF93 AG1 AI1 AL355 AM374 AO244 AQ- AR54 AS1 AT43 AW297 AX358 AZ994
BA387 BB1 BD880 BE32 BF226 BG359 BH973 BI257 BJ229 BL590 BM1 BN673 BO591 BQ599 BR55 BS1 BT975 BV- BW267 BY375 BZ501
CC61 CD243 CF236 CG242 CH41 CI225 CK682 CL56 CM237 CO57 CR506 CU53 CV238 CW599 CX61 CY357 CZ420
DJ253 DK45 DM1 DO1 DZ213 EC593 EE372 EG20 EH212 ER291 ES34 ET251 FI358 FJ679 FK500 FM691 FO298 FR33
GA241 GD1 GE995 GF594 GG44 GH233 GI350 GL299 GM220 GN224 GP590 GQ240 GR30 GS500 GT502 GU1 GW245 GY592
HM- HN504 HR385 HT509 HU36 ID62 IE353 IL972 IM44 IN91 IO246 IQ964 IR98 IS354 IT39 JE44 JM1 JO962
KE254 KG996 KH855 KI686 KM269 KN1 KP850 KW965 KY1 KZ7 LA856 LB961 LC1 LI423 LK94 LR231 LS266 LT370 LU352 LV371 LY218
MA212 MC377 MD373 ME382 MF590 MG261 MH692 MK389 ML223 MM95 MN976 MP1 MQ596 MR222 MS1 MT356 MU230 MV960 MW265 MX52 MY60 MZ258
NA264 NC687 NE227 NF672 NG234 NI505 NL31 NO47 NP977 NR674 NU683 NZ64 OM968
PA507 PE51 PF689 PG675 PH63 PK92 PL48 PM508 PN64 PR1 PS970 PT351 PW680 PY595 QA974 RE262 RO40 RS381 RU7 RW250
SA966 SB677 SC248 SD249 SE46 SH290 SI386 SJ47 SK421 SL232 SM378 SN221 SO252 SR597 SS211 ST239 SV503 SX1 SY963 SZ268
TC1 TD235 TF- TG228 TH66 TJ992 TK690 TL670 TM993 TN216 TO676 TR90 TT1 TV688 TZ255
UA380 UG256 UM- UY598 UZ998 VA39 VC1 VE58 VG1 VI1 VN84 VU678 WF681 WS685 YE967 YT262 ZA27 ZM260 ZW263
`
function names(locale) {
  return typeof Intl !== 'undefined' && Intl.DisplayNames && new Intl.DisplayNames([locale], { type: 'region' })
}
const zh = names('zh-CN'), en = names('en')
const common = { CN: '中国大陆', HK: '中国香港', MO: '中国澳门', TW: '中国台湾', JP: '日本', US: '美国', SG: '新加坡', GB: '英国', CA: '加拿大', AU: '澳大利亚', DE: '德国', KR: '韩国', MY: '马来西亚' }
export const countries = calling.trim().split(/\s+/).map(item => {
  const code = item.slice(0, 2), dial = item.slice(2).replace('-', '')
  const name = common[code] || (zh ? zh.of(code) : code)
  const local = { GB: 'UK', KR: '대한민국 한국 南韩', AU: '澳洲', MY: '马来西亚 大马', TW: '臺灣 台灣', HK: '香港', MO: '澳門' }
  const search = [name, code, local[code], en && en.of(code), dial && '+' + dial].join(' ').toLowerCase()
  return { code, dial, name, search }
})

// Romanized suggestions are editable. A place name is never a substitute for the user's street address.
const areas = {
  CN: Object.values(mainland).map(lines => lines[0]).join('|'),
  JP: '东京都 Tokyo|大阪府 Osaka|北海道 Hokkaido|京都府 Kyoto|神奈川县 Kanagawa|青森县 Aomori|岩手县 Iwate|宫城县 Miyagi|秋田县 Akita|山形县 Yamagata|福岛县 Fukushima|茨城县 Ibaraki|栃木县 Tochigi|群马县 Gunma|埼玉县 Saitama|千叶县 Chiba|新潟县 Niigata|富山县 Toyama|石川县 Ishikawa|福井县 Fukui|山梨县 Yamanashi|长野县 Nagano|岐阜县 Gifu|静冈县 Shizuoka|爱知县 Aichi|三重县 Mie|滋贺县 Shiga|兵库县 Hyogo|奈良县 Nara|和歌山县 Wakayama|鸟取县 Tottori|岛根县 Shimane|冈山县 Okayama|广岛县 Hiroshima|山口县 Yamaguchi|德岛县 Tokushima|香川县 Kagawa|爱媛县 Ehime|高知县 Kochi|福冈县 Fukuoka|佐贺县 Saga|长崎县 Nagasaki|熊本县 Kumamoto|大分县 Oita|宫崎县 Miyazaki|鹿儿岛县 Kagoshima|冲绳县 Okinawa',
  US: '加利福尼亚 California|纽约 New York|华盛顿 Washington|得克萨斯 Texas|亚拉巴马 Alabama|阿拉斯加 Alaska|亚利桑那 Arizona|阿肯色 Arkansas|科罗拉多 Colorado|康涅狄格 Connecticut|特拉华 Delaware|华盛顿特区 District of Columbia|佛罗里达 Florida|佐治亚 Georgia|夏威夷 Hawaii|爱达荷 Idaho|伊利诺伊 Illinois|印第安纳 Indiana|艾奥瓦 Iowa|堪萨斯 Kansas|肯塔基 Kentucky|路易斯安那 Louisiana|缅因 Maine|马里兰 Maryland|马萨诸塞 Massachusetts|密歇根 Michigan|明尼苏达 Minnesota|密西西比 Mississippi|密苏里 Missouri|蒙大拿 Montana|内布拉斯加 Nebraska|内华达 Nevada|新罕布什尔 New Hampshire|新泽西 New Jersey|新墨西哥 New Mexico|北卡罗来纳 North Carolina|北达科他 North Dakota|俄亥俄 Ohio|俄克拉荷马 Oklahoma|俄勒冈 Oregon|宾夕法尼亚 Pennsylvania|罗得岛 Rhode Island|南卡罗来纳 South Carolina|南达科他 South Dakota|田纳西 Tennessee|犹他 Utah|佛蒙特 Vermont|弗吉尼亚 Virginia|西弗吉尼亚 West Virginia|威斯康星 Wisconsin|怀俄明 Wyoming',
  HK: '香港 Hong Kong|九龙 Kowloon|新界 New Territories', MO: '澳门 Macao', SG: '新加坡 Singapore',
  GB: '英格兰 England|苏格兰 Scotland|威尔士 Wales|北爱尔兰 Northern Ireland',
  CA: '安大略 Ontario|不列颠哥伦比亚 British Columbia|魁北克 Quebec|阿尔伯塔 Alberta|曼尼托巴 Manitoba|新不伦瑞克 New Brunswick|纽芬兰与拉布拉多 Newfoundland and Labrador|新斯科舍 Nova Scotia|爱德华王子岛 Prince Edward Island|萨斯喀彻温 Saskatchewan|西北地区 Northwest Territories|努纳武特 Nunavut|育空 Yukon',
  DE: '柏林 Berlin|巴伐利亚 Bavaria|汉堡 Hamburg|黑森 Hesse|北莱茵威斯特法伦 North Rhine Westphalia',
  FR: '法兰西岛 Ile de France', IN: '德里 Delhi|马哈拉施特拉 Maharashtra|卡纳塔克 Karnataka',
  TH: '曼谷 Bangkok|清迈 Chiang Mai'
}
const cities = {
  Tokyo: '新宿区 Shinjuku Ku|涩谷区 Shibuya Ku|港区 Minato Ku|千代田区 Chiyoda Ku|中央区 Chuo Ku|台东区 Taito Ku|文京区 Bunkyo Ku|丰岛区 Toshima Ku|江东区 Koto Ku|墨田区 Sumida Ku|品川区 Shinagawa Ku|目黑区 Meguro Ku|大田区 Ota Ku|世田谷区 Setagaya Ku|中野区 Nakano Ku|杉并区 Suginami Ku|北区 Kita Ku|荒川区 Arakawa Ku|板桥区 Itabashi Ku|练马区 Nerima Ku|足立区 Adachi Ku|葛饰区 Katsushika Ku|江户川区 Edogawa Ku|八王子市 Hachioji',
  Osaka: '大阪市 Osaka|堺市 Sakai', Kyoto: '京都市 Kyoto', Kanagawa: '横滨 Yokohama|川崎 Kawasaki', Hokkaido: '札幌 Sapporo', Aichi: '名古屋 Nagoya',
  'Hong Kong': '中西区 Central and Western|湾仔 Wan Chai|东区 Eastern|南区 Southern',
  Kowloon: '油尖旺 Yau Tsim Mong|深水埗 Sham Shui Po|九龙城 Kowloon City|黄大仙 Wong Tai Sin|观塘 Kwun Tong',
  'New Territories': '沙田 Sha Tin|大埔 Tai Po|荃湾 Tsuen Wan|屯门 Tuen Mun|元朗 Yuen Long|北区 North|西贡 Sai Kung|葵青 Kwai Tsing|离岛 Islands',
  California: '旧金山 San Francisco|洛杉矶 Los Angeles|圣何塞 San Jose|圣迭戈 San Diego', 'New York': '纽约 New York|布法罗 Buffalo',
  Washington: '西雅图 Seattle', Texas: '奥斯汀 Austin|达拉斯 Dallas|休斯敦 Houston',
  Ontario: '多伦多 Toronto|渥太华 Ottawa', 'British Columbia': '温哥华 Vancouver', Quebec: '蒙特利尔 Montreal',
  England: '伦敦 London|曼彻斯特 Manchester|伯明翰 Birmingham', Scotland: '爱丁堡 Edinburgh|格拉斯哥 Glasgow',
  'Ile de France': '巴黎 Paris', Bavaria: '慕尼黑 Munich', Hesse: '法兰克福 Frankfurt'
}
export function regionKey(text) {
  return latinText(String(text || '')).toLowerCase().replace(/[\s.-]/g, '').replace(/東/g, '东').replace(/臺/g, '台')
}

function option(raw, code, parent = '') {
  const [pair, ...aliases] = raw.split(':')
  const split = pair.indexOf(' ')
  const label = pair.slice(0, split)
  const value = pair.slice(split + 1)
  // Use the dataset's own aliases for mainland names, e.g. 长沙市 → 长沙 but 长沙县 stays 长沙县.
  if (code !== 'CN') {
    const short = label.replace(/[省市区县都府]$/, '')
    if (short.length >= 2 && short !== label) aliases.push(short)
  }
  return { label, value, parent, keys: [label, value, ...aliases].map(regionKey) }
}

// Never silently pick the first partial match or a homonym in a different prefecture.
export function exactPlace(rows, text) {
  const key = regionKey(text)
  if (!key) return
  // Postcodes filter the options but are never submitted as a city or used to infer one.
  if (/^\d+$/.test(key)) return
  const exact = rows.filter(row => row.keys.includes(key))
  const full = exact.filter(row => row.label === key || regionKey(row.value) === key)
  if (full.length === 1) return full[0]
  if (exact.length === 1) return exact[0]
}

function catalogOption(item) {
  const [label, value, ...aliases] = typeof item === 'string' ? [item, item] : item
  const postal = aliases.filter(k => /^\d+$/.test(k))
  return { label, value, keys: [...new Set([label, value, ...aliases].map(regionKey))], postal }
}

export function provinces(code, catalog) {
  const raw = areas[code]
  const local = typeof raw === 'string' ? raw.split('|').map(line => option(line, code)) : []
  if (!catalog) return local
  const names = code === 'DE' ? { Bayern: 'Bavaria', Hessen: 'Hesse', 'Nordrhein Westfalen': 'North Rhine Westphalia' } : {}
  const rows = new Map(local.map(row => [regionKey(row.value), row]))
  for (const item of catalog.states) {
    const row = catalogOption(item)
    const key = regionKey(names[row.value] || row.value)
    const known = rows.get(key)
    if (known) known.keys.push(...row.keys)
    else rows.set(key, row)
  }
  return Array.from(rows.values())
}

export function localities(code, province, catalog) {
  if (!province) return []
  if (code !== 'CN') {
    const choices = catalog && catalog.cities[province.value]
    if (Array.isArray(choices)) return choices.map(catalogOption)
    const raw = cities[province.value]
    return typeof raw === 'string' ? raw.split('|').map(line => option(line, code)) : []
  }
  const lines = mainland[province.value].slice(1)
  const towns = [], districts = []
  for (const line of lines) {
    const [city, ...children] = line.split('|')
    const row = option(city, code)
    towns.push(row)
    for (const part of children) districts.push(option(part, code, lines.length === 1 ? '' : row.label))
  }
  return towns.concat(districts)
}
// Samples never supply a house number or street for the user.
export const examples = {
  CN: ['Guangdong', 'Shenzhen', '例如中山路 8 号 2 栋 301 室'],
  JP: ['Tokyo', 'Shinjuku Ku', '门牌号在前，百人町可写作 1-2-3 Hyakunincho'],
  US: ['California', 'San Francisco', '门牌号、街名、房号，如 10 Main St Apt 2'],
  GB: ['England', 'London', '门牌号和街名，如 10 High Street'],
  CA: ['Ontario', 'Toronto', '房号、门牌号和街名，如 2-10 King St'],
  HK: ['Kowloon', 'Yau Tsim Mong', '室、楼层、大厦及街道的英文名'],
  MO: ['Macao', 'Macao', '室、楼层、大厦及街道的英文名'],
  TW: ['Taipei City', 'Xinyi District', '信义路五段 7 号可写作 No. 7, Sec. 5, Xinyi Rd.'],
  SG: ['Singapore', 'Singapore', '楼号、街名和单元号，如 8 River Rd #02-01'],
  AU: ['New South Wales', 'Sydney', '单元号、门牌号和街名，如 3/8 George St'],
  DE: ['Berlin', 'Berlin', '街名和门牌号，如 Hauptstrasse 8'],
  KR: ['Seoul', 'Gangnam Gu', '楼号、路名和单元号，如 101 Teheran-ro Apt 302'],
  MY: ['Selangor', 'Petaling Jaya', '门牌号、路名和花园名，如 8 Jalan SS 2/55']
}
