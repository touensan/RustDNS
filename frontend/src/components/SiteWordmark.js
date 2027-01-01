import { hasWordmark } from '@/utils/siteBrand'

// Shared by the visible header, login forms and sidebar for this document.
let played = false

const Wordmark = {
  props: { label: String, sidebar: Boolean },
  data: () => ({ src: null }),
  mounted() {
    const root = document.documentElement
    const update = animate => {
      const mode = root.dataset.consoleMode === 'night' ? 'dark' : 'light'
      this.src = '/brand/wordmark-' + mode + (animate ? '-once' : '') + '.svg'
    }
    // ResizeHandler sets the Vuex device after child components mount.
    const hiddenDrawer = this.sidebar && document.body.getBoundingClientRect().width - 1 < 992
    const eligible = !hiddenDrawer && !played
    update(eligible && !window.matchMedia('(prefers-reduced-motion: reduce)').matches)
    if (eligible) played = true
    this.theme = new MutationObserver(() => update(false))
    this.theme.observe(root, { attributes: true, attributeFilter: ['data-console-mode'] })
  },
  beforeDestroy() {
    this.theme.disconnect()
  },
  render(h) {
    return h('img', { class: 'site-wordmark', attrs: { alt: this.label, src: this.src } })
  }
}

export default {
  functional: true,
  props: { label: String, sidebar: Boolean, logo: String },
  render(h, { props, children }) {
    return hasWordmark(props.label, props.logo) ? h(Wordmark, { props: { label: props.label, sidebar: props.sidebar } }) : children
  }
}
