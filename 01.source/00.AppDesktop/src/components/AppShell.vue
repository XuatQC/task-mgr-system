<template>
  <div class="shell">
    <GlobalTopBar />
    <main class="main">
      <slot />
    </main>
  </div>
</template>

<script setup lang="ts">
import GlobalTopBar from './GlobalTopBar.vue'
</script>

<style scoped>
.shell {
  display: flex;
  flex-direction: column;
  height: 100vh;
  overflow: hidden;
  background: var(--bg);
}
.main {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  flex: 1;
  min-width: 0;
}
</style>
