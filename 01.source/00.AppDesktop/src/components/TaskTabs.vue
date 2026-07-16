<template>
  <nav class="tabs">
    <button
      v-for="tab in tabs"
      :key="tab"
      data-test="tab"
      :class="{ active: modelValue === tab }"
      @click="$emit('change', tab)"
    >
      {{ t('tabs.' + tab) }}
    </button>
  </nav>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'

export type Tab = 'mine' | 'watching' | 'closed'

withDefaults(defineProps<{ modelValue?: Tab }>(), { modelValue: 'mine' })
defineEmits<{ change: [tab: Tab] }>()

const { t } = useI18n()
const tabs: Tab[] = ['mine', 'watching', 'closed']
</script>

<style scoped>
.tabs {
  display: flex;
  gap: 0.35rem;
  padding: 0.75rem 1.5rem 0;
  background: var(--surface);
  border-bottom: 1px solid var(--border);
}
.tabs button {
  border: none;
  background: transparent;
  padding: 0.65rem 1rem;
  margin-bottom: -1px;
  font-size: var(--fs-base);
  font-weight: 600;
  color: var(--text-muted);
  cursor: pointer;
  border-bottom: 2.5px solid transparent;
  transition: color 150ms ease, border-color 150ms ease;
}
.tabs button:hover {
  color: var(--text);
}
.tabs button.active {
  color: var(--primary);
  border-bottom-color: var(--primary);
}
</style>
