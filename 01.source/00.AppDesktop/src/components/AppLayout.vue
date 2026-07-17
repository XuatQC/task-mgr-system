<template>
  <div class="app-layout">
    <aside class="sidebar"><slot name="sidebar" /></aside>
    <section class="main"><slot /></section>
  </div>
</template>

<script setup lang="ts"></script>

<style scoped>
.app-layout {
  display: flex;
  height: 100vh;
  background: var(--bg);
}
.sidebar {
  width: 248px;
  flex-shrink: 0;
  overflow-y: auto;
}
.main {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  min-width: 0;
}
</style>
