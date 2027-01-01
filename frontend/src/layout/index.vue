<template>
  <div :class="[classObj, { impersonating }]" class="app-wrapper" :style="{'--current-color': theme, '--current-color-light': theme + '1a', '--current-color-dark-bg': theme + '33'}">
    <div v-if="device==='mobile'&&sidebar.opened" class="drawer-bg" @click="handleClickOutside"/>
    <sidebar v-if="!sidebar.hide" class="sidebar-container"/>
    <div :class="{sidebarHide:sidebar.hide}" class="main-container" :data-fixed="fixedHeader ? '' : null">
      <div :class="{'fixed-header':fixedHeader}">
        <navbar />
        <impersonation-banner />
      </div>
      <app-main/>
    </div>
  </div>
</template>

<script>
import { AppMain, Navbar, Sidebar } from './components'
import ResizeMixin from './mixin/ResizeHandler'
import { mapState } from 'vuex'
import variables from '@/assets/styles/variables.scss'
import ImpersonationBanner from './components/ImpersonationBanner'
import { getImpersonation } from '@/utils/impersonation'

export default {
  name: 'Layout',
  components: {
    AppMain,
    Navbar,
    Sidebar,
    ImpersonationBanner
  },
  mixins: [ResizeMixin],
  data() {
    return { impersonating: Boolean(getImpersonation()) }
  },
  computed: {
    ...mapState({
      theme: state => state.settings.theme,
      sideTheme: state => state.settings.sideTheme,
      sidebar: state => state.app.sidebar,
      device: state => state.app.device,
      fixedHeader: state => state.settings.fixedHeader
    }),
    classObj() {
      return {
        hideSidebar: !this.sidebar.opened,
        openSidebar: this.sidebar.opened,
        withoutAnimation: this.sidebar.withoutAnimation,
        mobile: this.device === 'mobile'
      }
    },
    variables() {
      return variables
    }
  },
  methods: {
    handleClickOutside() {
      this.$store.dispatch('app/closeSideBar', { withoutAnimation: false })
    }
  }
}
</script>

<style lang="scss" scoped>
  @import "~@/assets/styles/mixin.scss";
  @import "~@/assets/styles/variables.scss";

  .app-wrapper {
    @include clearfix;
    position: relative;
    height: 100%;
    width: 100%;

    &.mobile.openSidebar {
      position: fixed;
      top: 0;
    }
  }

  .main-container[data-fixed] {
    height: 100vh;
    overflow: hidden;
  }

  .drawer-bg {
    background: var(--control-surface);
    width: 100%;
    top: 0;
    height: 100%;
    position: absolute;
    z-index: 999;
  }

  .fixed-header {
    position: fixed;
    top: 0;
    right: 0;
    z-index: 9;
    width: calc(100% - #{$base-sidebar-width});
    transition: width .32s cubic-bezier(.2, .8, .2, 1);
  }

  .hideSidebar .fixed-header {
    width: calc(100% - 60px);
  }

  .sidebarHide .fixed-header {
    width: 100%;
  }

  .mobile .fixed-header {
    width: 100%;
  }

  .impersonating .fixed-header + .app-main {
    height: calc(100vh - 104px);
    margin-top: 104px;
  }

  @supports (-webkit-touch-callout: none) {
    .impersonating .fixed-header + .app-main {
      height: calc(100dvh - 104px);
    }
  }
</style>
