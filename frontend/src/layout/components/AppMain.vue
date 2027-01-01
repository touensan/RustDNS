<template>
  <section class="app-main" :class="{ 'has-footer': $store.state.settings.footerVisible }">
    <page-intro v-if="!$route.meta.link" />
    <keep-alive :include="cachedViews">
      <router-view v-if="!$route.meta.link" :key="key" />
    </keep-alive>
    <iframe-toggle />
    <copyright />
  </section>
</template>

<script>
import copyright from "./Copyright/index"
import PageIntro from "@/components/PageIntro"
import iframeToggle from "./IframeToggle/index"

export default {
  name: 'AppMain',
  components: { PageIntro, iframeToggle, copyright },
  computed: {
    cachedViews() {
      return this.$store.state.tagsView.cachedViews
    },
    key() {
      return this.$route.path
    }
  },
  watch: {
    $route() {
      this.addIframe()
    }
  },
  mounted() {
    this.addIframe()
  },
  methods: {
    addIframe() {
      const { name } = this.$route
      if (name && this.$route.meta.link) {
        this.$store.dispatch('tagsView/addIframeView', this.$route)
      }
    }
  }
}
</script>

<style lang="scss" scoped>
.app-main {
  min-height: calc(100vh - 58px);
  width: 100%;
  position: relative;
  overflow: hidden;
  background: var(--c-canvas);

  &:fullscreen,
  &:-webkit-full-screen,
  &:-moz-full-screen,
  &:-ms-fullscreen {
    background: var(--brand-surface);
    overflow-y: auto;
  }
}

.fixed-header + .app-main {
  overflow-y: auto;
  scrollbar-gutter: auto;
  height: calc(100vh - 58px);
  min-height: 0px;
}

.app-main.has-footer {
  padding-bottom: 36px;
}

.fixed-header + .app-main {
  margin-top: 58px;
}

/* 移动端fixed-header优化 */
@media screen and (max-width: 991px) {
  .fixed-header + .app-main {
    padding-bottom: max(96px, calc(constant(safe-area-inset-bottom) + 76px));
    padding-bottom: max(96px, calc(env(safe-area-inset-bottom) + 76px));
    overscroll-behavior-y: none;
  }

}

@supports (-webkit-touch-callout: none) {
  @media screen and (max-width: 991px) {
    .fixed-header + .app-main {
      padding-bottom: max(96px, calc(constant(safe-area-inset-bottom) + 76px));
      padding-bottom: max(96px, calc(env(safe-area-inset-bottom) + 76px));
      height: calc(100svh - 58px);
      height: calc(100dvh - 58px);
    }
  }
}
</style>

<style lang="scss">
::-webkit-scrollbar {
  width: 8px;
  height: 8px;
}

::-webkit-scrollbar-track {
  background-color: transparent;
}

::-webkit-scrollbar-thumb {
  background-color: rgba(128, 136, 148, .5);
  border-radius: 999px;
}
</style>
