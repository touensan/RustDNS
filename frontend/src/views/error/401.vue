<template>
  <error-page code="401" kicker="没有权限" title="你不能打开这个页面" text="当前账号没有这项权限。需要使用时，请联系站长开通。" />
</template>

<script>
import ErrorPage from './404'

export default {
  name: 'Page401',
  components: { ErrorPage }
}
</script>
