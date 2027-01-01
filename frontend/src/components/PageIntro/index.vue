<template>
  <header v-if="title" class="page-intro">
    <h1>{{ title }}</h1>
    <p v-if="help">{{ help }}</p>
  </header>
</template>

<script>
import { pageHelp } from '@/utils/pageHelp'

export default {
  name: 'PageIntro',
  computed: {
    title() { return (this.$route.meta && this.$route.meta.title) || '' },
    help() { return pageHelp(this.$route.path) }
  }
}
</script>
