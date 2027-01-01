import store from '@/store'
import { applySeoForRoute, buildSeoTitle } from '@/utils/seo'

/**
 * 动态修改标题
 */
export function useDynamicTitle() {
  const title = store.state.settings.dynamicTitle ? store.state.settings.title : ''
  const route = title ? { meta: { title } } : null
  document.title = buildSeoTitle(route, store.state.settings)
  applySeoForRoute(route, store.state.settings)
}
