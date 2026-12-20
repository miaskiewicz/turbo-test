<script lang="ts">
export function choose(value: boolean) {
  if (value) return 'yes'
  return 'no'
}
export default { props: { shown: Boolean } }
</script>
<template>
  <p v-if="shown">yes</p>
  <p v-else>no</p>
</template>
<style>.marker { color: red }</style>
