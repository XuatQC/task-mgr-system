<template>
  <div class="filter-bar">
    <select
      class="source-select"
      :value="source"
      @change="onSource(($event.target as HTMLSelectElement).value)"
    >
      <option value="">{{ t('filter.allSources') }}</option>
      <option v-for="s in sources" :key="s" :value="s">{{ sourceLabel(s) }}</option>
    </select>

    <input
      class="search"
      type="search"
      :placeholder="t('filter.search')"
      :value="search"
      @input="onSearch(($event.target as HTMLInputElement).value)"
    />

    <label class="toggle">
      <input
        type="checkbox"
        :checked="hideDone"
        @change="$emit('hideDone', ($event.target as HTMLInputElement).checked)"
      />
      {{ t('tasks.hideDone') }}
    </label>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'

withDefaults(
  defineProps<{
    sources?: string[]
    source?: string
    search?: string
    hideDone?: boolean
  }>(),
  { sources: () => ['backlog', 'github', 'google'], source: '', search: '', hideDone: false },
)

const emit = defineEmits<{
  source: [source: string]
  search: [term: string]
  hideDone: [value: boolean]
}>()

const { t, te } = useI18n()

let timer: ReturnType<typeof setTimeout> | undefined
function onSearch(term: string) {
  if (timer) clearTimeout(timer)
  timer = setTimeout(() => emit('search', term), 300)
}
onBeforeUnmount(() => {
  if (timer) clearTimeout(timer)
})

function onSource(value: string) {
  emit('source', value)
}

function sourceLabel(source: string): string {
  const key = `source.${source}`
  return te(key) ? t(key) : source
}
</script>

<style scoped>
.filter-bar {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.85rem 1.5rem;
  background: var(--surface);
  border-bottom: 1px solid var(--border);
}
.source-select {
  min-width: 160px;
}
.search {
  flex: 1;
  max-width: 360px;
}
.toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  font-size: var(--fs-sm);
  color: var(--text-muted);
  cursor: pointer;
  white-space: nowrap;
}
.toggle input {
  width: 18px;
  height: 18px;
  accent-color: var(--primary);
}
</style>
