<template>
    <div :class="['sidebar-theme-wrapper', {'has-logo':showLogo}, settings.sideTheme]" :style="{ backgroundColor: settings.sideTheme === 'theme-dark' ? darkMenuBackground : variables.menuLightBackground }">
        <logo v-if="showLogo" :collapse="isCollapse" />
        <el-scrollbar :class="settings.sideTheme" wrap-class="scrollbar-wrapper">
            <el-menu
                :default-active="activeMenu"
                :collapse="isCollapse"
                :background-color="settings.sideTheme === 'theme-dark' ? darkMenuBackground : variables.menuLightBackground"
                :text-color="settings.sideTheme === 'theme-dark' ? variables.menuColor : variables.menuLightColor"
                :unique-opened="false"
                :active-text-color="settings.theme"
                :collapse-transition="false"
                mode="vertical"
            >
                <template v-for="(route, index) in displaySidebarRouters">
                    <div
                        v-if="route.sidebarSection"
                        :key="route.path + '-section'"
                        class="sidebar-section-title"
                    >
                        {{ route.title }}
                    </div>
                    <sidebar-item
                        v-else
                        :key="route.path + (route.name || '')"
                        :item="route"
                        :base-path="route.path"
                    />
                </template>
            </el-menu>
        </el-scrollbar>
    </div>
</template>

<script>
import { mapGetters, mapState } from "vuex"
import path from "path"
import { isExternal } from "@/utils/validate"
import Logo from "./Logo"
import SidebarItem from "./SidebarItem"
import variables from "@/assets/styles/variables.scss"

export default {
    components: { SidebarItem, Logo },
    computed: {
        ...mapState(["settings"]),
        ...mapGetters(["sidebarRouters", "sidebar", "roles", "permissions"]),
        displaySidebarRouters() {
            const routes = []
            const account = []
            ;(this.sidebarRouters || []).forEach(route => {
                if (this.isUserHiddenDashboard(route)) {
                    return
                }
                if (this.isAccountSection(route)) {
                    account.push({
                        path: route.path + "-section",
                        sidebarSection: true,
                        title: route.meta && route.meta.title || "我的账户"
                    })
                    ;(route.children || []).forEach(child => {
                        if (!child.hidden) {
                            account.push(Object.assign({}, child, {
                                path: this.resolveChildPath(route.path, child.path)
                            }))
                        }
                    })
                    return
                }
                routes.push(route)
            })
            return this.groupAdminRoutes(routes).concat(account).map(route => {
                if (!route.children || route.hidden) return route
                const leaves = []
                const collect = (items, base) => items.forEach(item => {
                    if (item.hidden) return
                    const full = this.resolveChildPath(base, item.path)
                    if ((item.children || []).some(child => !child.hidden)) collect(item.children, full)
                    else leaves.push({ ...item, path: full, children: undefined, alwaysShow: false })
                })
                collect(route.children, route.path)
                return { ...route, children: leaves }
            })
        },
        activeMenu() {
            const route = this.$route
            const { meta, path } = route
            // if set path, the sidebar will highlight the path you set
            if (meta.activeMenu) {
                return meta.activeMenu
            }
            return path === "/index/" ? "/index" : path
        },
        showLogo() {
            return this.$store.state.settings.sidebarLogo
        },
        variables() {
            return variables
        },
        darkMenuBackground() {
            return this.settings.brandTheme && this.settings.brandTheme.navigation
                ? this.settings.brandTheme.navigation
                : variables.menuBackground
        },
        isCollapse() {
            return !this.sidebar.opened
        },
        isAdmin() {
            const roles = this.roles || []
            const permissions = this.permissions || []
            return roles.indexOf("admin") > -1 || roles.indexOf("demo_admin") > -1 ||
                permissions.indexOf("*:*:*") > -1 ||
                permissions.indexOf("dnsr1:dashboard:admin:view") > -1
        }
    },
    methods: {
        // Daily work first, maintenance last. Order inside each group follows the menu settings.
        groupAdminRoutes(routes) {
            const upkeep = ["/system", "/monitor", "/logs", "/tool"]
            const maintenance = routes.filter(route => !route.hidden && upkeep.indexOf(route.path) > -1)
            if (!maintenance.length) return routes
            const daily = routes.filter(route => maintenance.indexOf(route) === -1)
            // Only a few entries remain, so they sit directly under the heading instead of inside folders.
            const entries = []
            maintenance.forEach(group => (group.children || []).forEach(child => {
                if (!child.hidden) entries.push({ ...child, path: this.resolveChildPath(group.path, child.path) })
            }))
            if (!entries.length) return daily
            return daily.concat({ path: "/maintenance-section", sidebarSection: true, title: "系统维护" }, entries)
        },
        isUserHiddenDashboard(route) {
            return route && route.path === "/index" && !this.isAdmin
        },
        isAccountSection(route) {
            const title = route && route.meta && route.meta.title
            return route && !route.hidden && (route.path === "/account" || title === "我的账户")
        },
        resolveChildPath(basePath, routePath) {
            if (isExternal(routePath)) {
                return routePath
            }
            if (isExternal(basePath)) {
                return basePath
            }
            return path.resolve(basePath, routePath)
        }
    }
}
</script>
