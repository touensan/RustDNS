<template>
  <div>
    <el-form-item v-for="f in fields" :key="f.key" :label="f.name" :required="f.required">
      <el-select v-if="Object.keys(f.options).length" v-model="values[f.key]" style="width:100%">
        <el-option v-for="(label, code) in f.options" :key="code" :label="String(label && label.label != null ? label.label : label)" :value="String(label && label.value != null ? label.value : code)" />
      </el-select>
      <el-input v-else v-model.trim="values[f.key]" :type="f.type === 'textarea' ? 'textarea' : 'text'" :show-password="/secret|token|key|password|pwd|credential/i.test(f.key)" autocomplete="new-password" :placeholder="f.hint" />
    </el-form-item>
  </div>
</template>
<script>
export default { props: { fields: Array, values: Object } }
</script>
