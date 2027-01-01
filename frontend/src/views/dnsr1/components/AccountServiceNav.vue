<template>
  <nav class="svc-nav" :aria-label="menu.title" :class="'svc-nav-' + service">
    <router-link v-for="item in menu.items" :key="item[0]" :to="'/account/' + service + '/' + item[0]"
      :class="{ 'is-current': item[0] === current }" :aria-current="item[0] === current ? 'page' : null">
      <i :class="'el-icon-' + item[3]" aria-hidden="true" />{{ item[1] }}
    </router-link>
  </nav>
</template>

<script>
import { accountServices } from '@/utils/accountServices'
import '@/assets/styles/account-services.css'

export default {
  name: 'AccountServiceNav',
  props: { service: { type: String, required: true } },
  computed: {
    menu() { return accountServices[this.service] },
    current() { return this.$route.meta.servicePage || this.menu.items[0][0] }
  }
}
</script>
