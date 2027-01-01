const HEX_COLOR = /^#[0-9a-f]{6}$/i

export const DEFAULT_BRAND_THEME_PRESET = 'rustdns'

// Complete visual systems: references contribute color relationships only;
// no third-party or watermarked artwork is bundled with DNSR1.
export const BRAND_THEME_PRESETS = [
  {
    code: 'rustdns', category: 'business', name: '明黄（默认）',
    description: '炭灰与明黄，适合日常解析管理。',
    primary: '#303640', secondary: '#454A52', accent: '#FFDA32', highlight: '#FFDA32',
    background: '#F6F7F9', surface: '#FFFFFF', text: '#202428', navigation: '#24262B'
  },
  {
    code: 'cloud-blue', category: 'business', name: '云端蓝',
    description: '清晰可信的蓝青渐变，适合域名、云服务与企业工具。',
    primary: '#0A84FF', secondary: '#5AC8FA', accent: '#00A88B', highlight: '#E3A72F',
    background: '#F4F8FC', surface: '#FFFFFF', text: '#172033', navigation: '#17233D'
  },
  {
    code: 'business-indigo', category: 'business', name: '商务靛青',
    description: '沉稳有秩序，适合 SaaS 与企业服务后台。',
    primary: '#4F46E5', secondary: '#7C3AED', accent: '#D99016', highlight: '#E4B344',
    background: '#F6F7FC', surface: '#FFFFFF', text: '#1E1B4B', navigation: '#242047'
  },
  {
    code: 'jade-green', category: 'business', name: '青玉绿',
    description: '克制清爽，适合安全、运维与企业服务。',
    primary: '#0F8F83', secondary: '#31B99A', accent: '#D89A2B', highlight: '#E4B654',
    background: '#F2F9F7', surface: '#FFFFFF', text: '#18332F', navigation: '#173A36'
  },
  {
    code: 'obsidian', category: 'business', name: '曜石灰',
    description: '中性专业，适合希望弱化平台色彩的品牌。',
    primary: '#334155', secondary: '#64748B', accent: '#0EA5E9', highlight: '#D29B45',
    background: '#F4F6F8', surface: '#FFFFFF', text: '#0F172A', navigation: '#172033'
  },
  {
    code: 'danxia-red', category: 'business', name: '丹霞红',
    description: '温暖有辨识度，适合本地服务与成熟品牌。',
    primary: '#C2413A', secondary: '#E76F51', accent: '#C78B1B', highlight: '#E2B155',
    background: '#FBF6F3', surface: '#FFFFFF', text: '#3B211F', navigation: '#402825'
  },
  {
    code: 'gold-jade', category: 'oriental', name: '金盏碧绿',
    description: '明快金黄与通透碧绿，生机鲜明但不轻浮。',
    primary: '#2ADE9F', secondary: '#FCC307', accent: '#0F8F83', highlight: '#FCC307',
    background: '#F7FBF4', surface: '#FFFFFF', text: '#17342E', navigation: '#173B36'
  },
  {
    code: 'lilac-willow', category: 'oriental', name: '丁香柳芽',
    description: '柔和丁香紫搭配柳芽绿，雅致舒展。',
    primary: '#96C24E', secondary: '#C1A1CA', accent: '#8E6AA0', highlight: '#D5A63B',
    background: '#F8FAF3', surface: '#FFFFFF', text: '#293320', navigation: '#35432D'
  },
  {
    code: 'spring-bean', category: 'oriental', name: '报春豆青',
    description: '报春粉与豆青相映，亲和又具商业活力。',
    primary: '#7EB77E', secondary: '#EC8AA4', accent: '#CE5C7B', highlight: '#E8B04B',
    background: '#FBF7F7', surface: '#FFFFFF', text: '#29372D', navigation: '#304739'
  },
  {
    code: 'pine-plum', category: 'oriental', name: '松花苏梅',
    description: '松花绿与苏梅粉，柔润清新、层次细腻。',
    primary: '#B5D673', secondary: '#DE7694', accent: '#9A3F60', highlight: '#D29C3E',
    background: '#FBF9F4', surface: '#FFFFFF', text: '#303725', navigation: '#3C4A31'
  },
  {
    code: 'cyan-gardenia', category: 'oriental', name: '碧青栀子',
    description: '碧青与栀子金形成清朗、稳妥的冷暖对照。',
    primary: '#5CB3CC', secondary: '#EBC65A', accent: '#C79A22', highlight: '#EBC65A',
    background: '#F5FAFB', surface: '#FFFFFF', text: '#20343B', navigation: '#243E48'
  },
  {
    code: 'camellia-peacock', category: 'oriental', name: '茶花孔雀',
    description: '茶花红点亮孔雀绿，传统色里带现代张力。',
    primary: '#40A070', secondary: '#EE424D', accent: '#C62F3D', highlight: '#E5A63A',
    background: '#F7FAF7', surface: '#FFFFFF', text: '#20362B', navigation: '#244534'
  },
  {
    code: 'crane-heart', category: 'oriental', name: '鹤顶无心',
    description: '鹤顶红配无心绿，古朴温厚、辨识度强。',
    primary: '#BC3823', secondary: '#BFD1B2', accent: '#6C8C5B', highlight: '#D29A56',
    background: '#FAF7F4', surface: '#FFFFFF', text: '#39241F', navigation: '#432A24'
  },
  {
    code: 'sky-flesh', category: 'oriental', name: '井天浅粉',
    description: '井天蓝与浅肉粉，低饱和、轻盈而专业。',
    primary: '#C3D7DF', secondary: '#EEDECC', accent: '#7DA7BA', highlight: '#D69B66',
    background: '#F8FAFA', surface: '#FFFFFF', text: '#29383E', navigation: '#36505B'
  },
  {
    code: 'indigo-camel', category: 'oriental', name: '花青驼绒',
    description: '深花青衬托驼绒粉橙，沉稳中有温度。',
    primary: '#0E3265', secondary: '#F5B087', accent: '#D77D58', highlight: '#F5B087',
    background: '#F8F7F6', surface: '#FFFFFF', text: '#16243A', navigation: '#0E3265'
  },
  {
    code: 'french-blue-goose', category: 'oriental', name: '法蓝鹅黄',
    description: '法蓝与嫩鹅黄明净醒目，适合年轻商业品牌。',
    primary: '#30AECF', secondary: '#F2C867', accent: '#167D9D', highlight: '#F2C867',
    background: '#F6FAFB', surface: '#FFFFFF', text: '#183640', navigation: '#174250'
  },
  {
    code: 'spring-cyan', category: 'oriental', name: '报春碧青',
    description: '报春红与碧青互补，轻快、醒目且富有亲和力。',
    primary: '#5CC5CC', secondary: '#EC8AA4', accent: '#C95777', highlight: '#EAB44F',
    background: '#FAF8FA', surface: '#FFFFFF', text: '#25353A', navigation: '#29434A'
  },
  {
    code: 'eggshell-hibiscus', category: 'oriental', name: '木槿蛋壳',
    description: '木槿紫与蛋壳黄，雅致温暖、文化感鲜明。',
    primary: '#A381BA', secondary: '#F8F587', accent: '#7D5A96', highlight: '#DDAA3F',
    background: '#FAF9F4', surface: '#FFFFFF', text: '#2E2635', navigation: '#3C3144'
  },
  {
    code: 'mint-moist-red', category: 'oriental', name: '粉绿润红',
    description: '粉绿与润红轻柔融合，适合亲和型消费品牌。',
    primary: '#83CBAC', secondary: '#F7CDBC', accent: '#C97D72', highlight: '#DEA05A',
    background: '#F8FBF9', surface: '#FFFFFF', text: '#263831', navigation: '#2F493E'
  }
]

const PRESET_MAP = BRAND_THEME_PRESETS.reduce((result, item) => {
  result[item.code] = item
  return result
}, {})

export const DEFAULT_BRAND_THEME = Object.assign({}, PRESET_MAP[DEFAULT_BRAND_THEME_PRESET])

function cleanColor(value, fallback) {
  const color = String(value || '').trim().toUpperCase()
  return HEX_COLOR.test(color) ? color : fallback
}

function rgbArray(color) {
  const value = cleanColor(color, '#000000').slice(1)
  return [0, 2, 4].map(index => parseInt(value.slice(index, index + 2), 16))
}

function colorToRgb(color) {
  return rgbArray(color).join(', ')
}

function toHex(value) {
  return Math.max(0, Math.min(255, Math.round(value))).toString(16).padStart(2, '0')
}

function mixColor(first, second, secondWeight) {
  const a = rgbArray(first)
  const b = rgbArray(second)
  const weight = Math.max(0, Math.min(1, Number(secondWeight) || 0))
  return `#${a.map((value, index) => toHex(value * (1 - weight) + b[index] * weight)).join('')}`.toUpperCase()
}

function colorLuminance(color) {
  return rgbArray(color).map(value => {
    const channel = value / 255
    return channel <= 0.03928 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4)
  }).reduce((sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index], 0)
}

function readableForeground(color) {
  const luminance = colorLuminance(color)
  // Near-black is deliberately used for bright Chinese-color gradients so
  // small button labels keep at least AA contrast instead of merely choosing
  // the slightly better of two still-insufficient foregrounds.
  const dark = '#031216'
  const whiteContrast = 1.05 / (luminance + 0.05)
  const darkContrast = (luminance + 0.05) / (colorLuminance(dark) + 0.05)
  return darkContrast > whiteContrast ? dark : '#FFFFFF'
}

function contrastRatio(first, second) {
  const firstLuminance = colorLuminance(first)
  const secondLuminance = colorLuminance(second)
  const lighter = Math.max(firstLuminance, secondLuminance)
  const darker = Math.min(firstLuminance, secondLuminance)
  return (lighter + 0.05) / (darker + 0.05)
}

// Preset swatches describe a complete palette, not the endpoints of one large
// gradient. Build a dedicated action colour from the primary swatch and keep
// its gradient inside the same colour family. This preserves the character of
// pale traditional colours while keeping white button labels readable.
function accessibleActionColor(primary, navigation) {
  let action = primary
  for (let weight = 0; weight <= 0.72 && contrastRatio(action, '#FFFFFF') < 4.5; weight += 0.06) {
    action = mixColor(primary, navigation, weight)
  }
  return action
}

export function brandActionColors(source = {}) {
  const theme = brandThemeFromSite(source)
  const action = accessibleActionColor(theme.primary, theme.navigation)
  return { action, actionEnd: mixColor(action, theme.navigation, 0.08) }
}

export function brandThemeFromSite(site = {}) {
  const configuredPreset = String(site.brandThemePreset || site.preset || DEFAULT_BRAND_THEME_PRESET).trim()
  const preset = PRESET_MAP[configuredPreset] || DEFAULT_BRAND_THEME
  return {
    preset: PRESET_MAP[configuredPreset] ? configuredPreset : 'custom',
    primary: cleanColor(site.brandPrimaryColor || site.primary, preset.primary),
    secondary: cleanColor(site.brandSecondaryColor || site.secondary, preset.secondary),
    accent: cleanColor(site.brandAccentColor || site.accent, preset.accent),
    highlight: cleanColor(site.brandHighlightColor || site.highlight, preset.highlight),
    background: cleanColor(site.brandBackgroundColor || site.background, preset.background),
    surface: cleanColor(site.brandSurfaceColor || site.surface, preset.surface),
    text: cleanColor(site.brandTextColor || site.text, preset.text),
    navigation: cleanColor(site.brandNavigationColor || site.navigation, preset.navigation)
  }
}

export function presetBrandTheme(code) {
  const preset = PRESET_MAP[code] || DEFAULT_BRAND_THEME
  return {
    preset: preset.code,
    primary: preset.primary,
    secondary: preset.secondary,
    accent: preset.accent,
    highlight: preset.highlight,
    background: preset.background,
    surface: preset.surface,
    text: preset.text,
    navigation: preset.navigation
  }
}

export function applyBrandTheme(source = {}) {
  const theme = brandThemeFromSite(source)
  if (typeof document === 'undefined') return theme

  const { action, actionEnd } = brandActionColors(theme)
  const primaryDeep = mixColor(theme.primary, theme.navigation, 0.42)
  const primarySoft = mixColor(theme.background, theme.primary, 0.12)
  const secondarySoft = mixColor(theme.background, theme.secondary, 0.15)
  const accentSoft = mixColor(theme.background, theme.accent, 0.13)
  const highlightSoft = mixColor(theme.background, theme.highlight, 0.16)
  const border = mixColor(theme.background, theme.primary, 0.2)
  // Auxiliary copy remains visually secondary while retaining AA contrast
  // against every bundled preset background.
  const muted = mixColor(theme.text, theme.background, 0.3)
  const heroMiddle = mixColor(theme.navigation, action, 0.28)
  const heroEnd = mixColor(theme.navigation, action, 0.12)
  const root = document.documentElement
  const values = {
    '--brand-primary': theme.primary,
    '--brand-primary-rgb': colorToRgb(theme.primary),
    '--brand-primary-deep': primaryDeep,
    '--brand-primary-deep-rgb': colorToRgb(primaryDeep),
    '--brand-primary-soft': primarySoft,
    '--brand-action': action,
    '--brand-action-rgb': colorToRgb(action),
    '--brand-action-end': actionEnd,
    '--brand-secondary': theme.secondary,
    '--brand-secondary-rgb': colorToRgb(theme.secondary),
    '--brand-secondary-soft': secondarySoft,
    '--brand-accent': theme.accent,
    '--brand-accent-rgb': colorToRgb(theme.accent),
    '--brand-accent-soft': accentSoft,
    '--brand-highlight': theme.highlight,
    '--brand-highlight-rgb': colorToRgb(theme.highlight),
    '--brand-highlight-soft': highlightSoft,
    '--brand-background': theme.background,
    '--brand-background-rgb': colorToRgb(theme.background),
    '--brand-surface': theme.surface,
    '--brand-surface-rgb': colorToRgb(theme.surface),
    '--brand-text': theme.text,
    '--brand-text-rgb': colorToRgb(theme.text),
    '--brand-muted': muted,
    '--brand-navigation': theme.navigation,
    '--brand-navigation-rgb': colorToRgb(theme.navigation),
    '--brand-border': border,
    '--brand-on-primary': '#FFFFFF',
    '--brand-on-action': '#FFFFFF',
    '--brand-on-secondary': readableForeground(theme.secondary),
    '--brand-on-accent': readableForeground(theme.accent),
    '--brand-on-navigation': readableForeground(theme.navigation),
    '--brand-gradient': `linear-gradient(135deg, ${action} 0%, ${actionEnd} 100%)`,
    '--brand-gradient-soft': `linear-gradient(145deg, ${theme.background} 0%, ${primarySoft} 100%)`,
    '--brand-gradient-hero': `linear-gradient(118deg, ${theme.navigation} 0%, ${heroMiddle} 58%, ${heroEnd} 115%)`
  }
  Object.keys(values).forEach(key => root.style.setProperty(key, values[key]))
  return theme
}
