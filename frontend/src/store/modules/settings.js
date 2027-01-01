import { brandLogo, brandName } from '@/utils/siteBrand'
import defaultSettings from '@/settings'
import { useDynamicTitle } from '@/utils/dynamicTitle'
import { DEFAULT_OG_IMAGE } from '@/utils/seo'
import { applyBrandTheme, brandThemeFromSite } from '@/utils/brandTheme'

const { sideTheme, showSettings, navType, tagsView, tagsViewPersist, tagsIcon, fixedHeader, sidebarLogo, dynamicTitle, footerVisible, footerContent } = defaultSettings

const storageSetting = JSON.parse(localStorage.getItem('layout-setting')) || ''
const bootstrapSite = typeof window !== 'undefined' && window.__DNSR1_BOOTSTRAP_SITE__
  ? window.__DNSR1_BOOTSTRAP_SITE__
  : {}
const bootstrapName = brandName(bootstrapSite.name || bootstrapSite.siteName || defaultSettings.title)
const bootstrapTitle = bootstrapSite.title || bootstrapSite.siteTitle || bootstrapName
const bootstrapBrandTheme = brandThemeFromSite(bootstrapSite)
const state = {
  title: '',
  theme: bootstrapBrandTheme.primary,
  brandTheme: bootstrapBrandTheme,
  sideTheme: sideTheme,
  showSettings: showSettings,
  navType: navType,
  tagsView: tagsView,
  tagsViewPersist: storageSetting.tagsViewPersist === undefined ? tagsViewPersist : storageSetting.tagsViewPersist,
  tagsIcon: storageSetting.tagsIcon === undefined ? tagsIcon : storageSetting.tagsIcon,
  fixedHeader: storageSetting.fixedHeader === undefined ? fixedHeader : storageSetting.fixedHeader,
  sidebarLogo: sidebarLogo,
  dynamicTitle: storageSetting.dynamicTitle === undefined ? dynamicTitle : storageSetting.dynamicTitle,
  footerVisible: storageSetting.footerVisible === undefined ? footerVisible : storageSetting.footerVisible,
  footerContent: footerContent,
  siteName: bootstrapName,
  siteTitle: bootstrapTitle,
  siteLogo: brandLogo(bootstrapSite.logo || bootstrapSite.siteLogo || ''),
  siteDescription: bootstrapSite.description || bootstrapSite.siteDescription || '',
  siteKeywords: bootstrapSite.keywords || bootstrapSite.siteKeywords || '',
  sitePortalIntro: bootstrapSite.portalIntro || bootstrapSite.sitePortalIntro || '',
  siteOgImage: bootstrapSite.ogImage || bootstrapSite.siteOgImage || DEFAULT_OG_IMAGE
}
const mutations = {
  CHANGE_SETTING: (state, { key, value }) => {
    if (state.hasOwnProperty(key)) {
      state[key] = value
    }
  },
  SET_TITLE: (state, title) => {
    state.title = title
  },
  SET_SITE_INFO: (state, site) => {
    const name = brandName(site && site.name ? site.name : defaultSettings.title)
    const title = site && site.title ? site.title : name
    state.siteName = name
    state.siteTitle = title
    state.siteLogo = brandLogo(site && site.logo ? site.logo : '')
    document.querySelectorAll('link[rel~="icon"]').forEach(link => { link.href = state.siteLogo })
    state.siteDescription = site && site.description ? site.description : ''
    state.siteKeywords = site && site.keywords ? site.keywords : ''
    state.sitePortalIntro = site && site.portalIntro ? site.portalIntro : ''
    state.siteOgImage = site && site.ogImage ? site.ogImage : DEFAULT_OG_IMAGE
    state.brandTheme = brandThemeFromSite(site || {})
    state.theme = state.brandTheme.primary
    state.footerContent = site && site.icp ? `${name} · ${site.icp}` : `Copyright © 2026 ${name}. All Rights Reserved.`
  }
}

const actions = {
  // 修改布局设置
  changeSetting({ commit }, data) {
    commit('CHANGE_SETTING', data)
  },
  // 设置网页标题
  setTitle({ commit }, title) {
    commit('SET_TITLE', title)
    useDynamicTitle()
  },
  applySiteInfo({ commit }, site) {
    commit('SET_SITE_INFO', site || {})
    applyBrandTheme(site || {})
    useDynamicTitle()
  }
}

export default {
  namespaced: true,
  state,
  mutations,
  actions
}
