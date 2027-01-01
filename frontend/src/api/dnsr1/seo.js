import request from '@/utils/request'

const root = '/dnsr1/seo/admin'
const sites = root + '/sites'
const articles = root + '/articles'

export const listSeoSites = params => request({ url: sites + '/list', method: 'get', params })
export const getSeoSite = id => request({ url: sites + '/' + id, method: 'get' })
export const listSeoSiteDomains = id => request({ url: sites + '/' + id + '/domains', method: 'get' })
export const saveSeoSiteDomains = (id, data) => request({ url: sites + '/' + id + '/domains', method: 'put', data })
export const addSeoSite = data => request({ url: sites, method: 'post', data })
export const updateSeoSite = data => request({ url: sites, method: 'put', data })
export const deleteSeoSite = id => request({ url: sites + '/' + id, method: 'delete' })
export const publishSeoSite = id => request({ url: sites + '/' + id + '/publish', method: 'post', timeout: 120000 })
export const publishAllSeoSites = () => request({ url: sites + '/publish-all', method: 'post', timeout: 300000 })
export const getSeoStorage = () => request({ url: root + '/storage', method: 'get' })
export const listSeoArticles = params => request({ url: articles + '/list', method: 'get', params })
export const getSeoArticle = id => request({ url: articles + '/' + id, method: 'get' })
export const addSeoArticle = data => request({ url: articles, method: 'post', data })
export const updateSeoArticle = data => request({ url: articles, method: 'put', data })
export const deleteSeoArticle = id => request({ url: articles + '/' + id, method: 'delete' })
export const publishSeoArticle = id => request({ url: articles + '/' + id + '/publish', method: 'post', timeout: 120000 })
export const unpublishSeoArticle = id => request({ url: articles + '/' + id + '/unpublish', method: 'post', timeout: 120000 })
