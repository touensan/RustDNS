<template>
  <div class="navbar" :class="'nav' + navType">
    <hamburger id="hamburger-container" :is-active="sidebar.opened" class="hamburger-container" @toggleClick="toggleSideBar" />

    <breadcrumb v-if="navType == 1 && device !== 'mobile'" id="breadcrumb-container" class="breadcrumb-container" />
    <router-link v-if="device === 'mobile'" class="mobile-brand" to="/index">
      <site-wordmark :label="$store.state.settings.siteName" :logo="$store.state.settings.siteLogo">
        <img :src="$store.state.settings.siteLogo || '/favicon.svg'" alt="" />
        {{ $store.state.settings.siteName }}
      </site-wordmark>
    </router-link>
    <div class="right-menu">
      <header-search v-if="device !== 'mobile'" />
      <template v-if="device!=='mobile'">
        <el-tooltip content="全屏" effect="dark" placement="bottom">
          <screenfull id="screenfull" class="right-menu-item hover-effect" />
        </el-tooltip>
      </template>

      <button type="button" class="mode-switch" :aria-label="modeLabel" :title="modeLabel" @click="toggleMode">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.8" aria-hidden="true">
          <path v-if="night" d="M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5" />
          <path v-else d="M21 13A9 9 0 0 1 11 3a9 9 0 1 0 10 10Z" />
        </svg>
      </button>
      <el-dropdown class="avatar-container right-menu-item hover-effect" trigger="hover">
        <div class="avatar-wrapper">
          <img :src="avatar" class="user-avatar" @error="onAvatarError">
          <span class="user-nickname"> {{ displayName }} </span>
        </div>
        <el-dropdown-menu slot="dropdown">
          <router-link to="/user/profile">
            <el-dropdown-item>个人中心</el-dropdown-item>
          </router-link>
          <el-dropdown-item divided @click.native="logout">
            <span>退出登录</span>
          </el-dropdown-item>
        </el-dropdown-menu>
      </el-dropdown>
    </div>
  </div>
</template>

<script>
import { mapGetters } from 'vuex'
import Breadcrumb from '@/components/Breadcrumb'
import Hamburger from '@/components/Hamburger'
import HeaderSearch from '@/components/HeaderSearch'
import Screenfull from '@/components/Screenfull'

export default {
  components: {
    Breadcrumb,
    Hamburger,
    Screenfull,
    HeaderSearch
  },
  data() {
    return { night: document.documentElement.dataset.consoleMode === 'night' }
  },
  computed: {
    modeLabel() { return this.night ? '切换到日间模式' : '切换到夜间模式' },
    ...mapGetters([
      'sidebar',
      'avatar',
      'device',
      'nickName',
      'name'
    ]),
    displayName() {
      return this.nickName || this.name || '用户'
    },
    navType: {
      get() {
        return this.$store.state.settings.navType
      }
    }
  },
  methods: {
    toggleMode() {
      this.night = !this.night
      const mode = this.night ? 'night' : 'day'
      document.documentElement.dataset.consoleMode = mode
      try { localStorage.setItem('rustdns.mode', mode) } catch (_) { /* Private browsing */ }
    },
    onAvatarError(event) {
      event.target.src = '/dnsr1/frontend/static/img/user.png'
    },
    toggleSideBar() {
      this.$store.dispatch('app/toggleSideBar')
    },
    logout() {
      this.$confirm('确定注销并退出系统吗？', '提示', {
        confirmButtonText: '确定',
        cancelButtonText: '取消',
        type: 'warning'
      }).then(() => {
        this.$store.dispatch('LogOut').then(() => {
          location.href = '/index'
        })
      }).catch(() => {})
    }
  }
}
</script>

<style lang="scss" scoped>
.navbar {
  height: 58px;
  overflow: hidden;
  position: relative;
  background: var(--brand-surface);
  border-bottom: 1px solid var(--console-line);
  box-shadow: none;
  display: flex;
  align-items: center;
  padding: 0 16px;
  box-sizing: border-box;

  .hamburger-container {
    width: 36px;
    height: 36px;
    line-height: 36px;
    cursor: pointer;
    border-radius: var(--r-md);
    transition: background .22s cubic-bezier(.2, .8, .2, 1), color .22s cubic-bezier(.2, .8, .2, 1), transform .22s cubic-bezier(.2, .8, .2, 1);
    -webkit-tap-highlight-color:transparent;
    display: flex;
    align-items: center;
    flex-shrink: 0;
    justify-content: center;
    margin-right: 10px;
    color: var(--brand-text);

    &:hover {
      background: var(--brand-surface);
      color: var(--brand-text);
      transform: none;
      box-shadow: none;
    }
  }

  .breadcrumb-container {
    flex-shrink: 0;
  }

  .right-menu {
    height: 100%;
    line-height: 58px;
    display: flex;
    align-items: center;
    margin-left: auto;
    gap: 8px;

    &:focus {
      outline: none;
    }

    .right-menu-item {
      display: inline-block;
      width: 36px;
      height: 36px;
      line-height: 36px;
      font-size: 18px;
      color: var(--brand-muted);
      vertical-align: text-bottom;
      border-radius: var(--r-md);
      text-align: center;

      &.hover-effect {
        cursor: pointer;
        transition: background .22s cubic-bezier(.2, .8, .2, 1), color .22s cubic-bezier(.2, .8, .2, 1), transform .22s cubic-bezier(.2, .8, .2, 1);

        &:hover {
          background: var(--brand-surface);
          color: var(--brand-text);
          transform: none;
          box-shadow: none;
        }
      }
    }

    .avatar-container {
      width: auto;
      padding: 0 10px;

      .avatar-wrapper {
        display: flex;
        align-items: center;
        gap: 8px;
        height: 36px;

        .user-avatar {
          cursor: pointer;
          width: 32px;
          height: 32px;
          border-radius: var(--r-md);
          object-fit: cover;
          box-shadow: none;
        }

        .user-nickname{
          font-size: 14px;
          font-weight: 600;
          color: var(--brand-text);
          line-height: 1;
        }
      }
    }
  }
}

@media (max-width: 640px) {
  .navbar {
    padding: 0 10px;

    .right-menu {
      gap: 4px;

      .avatar-container {
        padding: 0 2px;

        .user-nickname {
          display: none;
        }
      }
    }
  }
}
</style>
