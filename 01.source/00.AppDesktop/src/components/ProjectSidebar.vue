<template>
  <aside class="sidebar">
    <div class="brand">{{ t('app.name') }}</div>
    <div class="section-label">{{ t('sidebar.projects') }}</div>
    <ul>
      <li
        data-test="all-item"
        :class="{ active: selected == null }"
        @click="$emit('select', null)"
      >
        <span class="dot all" aria-hidden="true"></span>
        <span class="name">{{ t('filter.all') }}</span>
      </li>
      <template v-for="group in grouped" :key="group.source">
        <li class="group-label">{{ sourceLabel(group.source) }}</li>
        <li
          v-for="project in group.projects"
          :key="project.id"
          data-test="project-item"
          :class="{ active: selected === project.id }"
          @click="$emit('select', project.id)"
        >
          <span
            class="dot"
            :style="{ background: project.color || chipColor(project.id) }"
          ></span>
          <span class="name">{{ project.name }}</span>
          <span v-if="counts[project.id]" class="count">{{ counts[project.id] }}</span>
        </li>
      </template>
    </ul>
    <button type="button" class="settings-link" @click="$emit('open-settings')">
      ⚙ {{ t('sidebar.settings') }}
    </button>
  </aside>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Project } from '../types'
import { chipColor } from '../utils/palette'

const props = withDefaults(
  defineProps<{
    projects: Project[]
    counts?: Record<number, number>
    selected?: number | null
  }>(),
  { counts: () => ({}), selected: null },
)

defineEmits<{ select: [projectId: number | null]; 'open-settings': [] }>()

const { t, te } = useI18n()

const grouped = computed(() => {
  const bySource = new Map<string, Project[]>()
  for (const p of props.projects) {
    if (!bySource.has(p.source)) bySource.set(p.source, [])
    bySource.get(p.source)!.push(p)
  }
  return Array.from(bySource.entries()).map(([source, projects]) => ({ source, projects }))
})

function sourceLabel(source: string): string {
  const key = `source.${source}`
  return te(key) ? t(key) : source
}
</script>

<style scoped>
.sidebar {
  height: 100%;
  background: var(--surface);
  border-right: 1px solid var(--border);
  padding: 1.25rem 0.85rem;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
}
.brand {
  font-size: var(--fs-md);
  font-weight: 700;
  letter-spacing: -0.01em;
  padding: 0 0.6rem 1rem;
  color: var(--text);
}
.section-label {
  font-size: var(--fs-xs);
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--text-faint);
  padding: 0 0.6rem 0.5rem;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  flex: 1;
}
li {
  padding: 0.6rem 0.7rem;
  border-radius: var(--radius-sm);
  cursor: pointer;
  display: flex;
  align-items: center;
  gap: 0.6rem;
  font-size: var(--fs-base);
  color: var(--text);
  transition: background 130ms ease;
}
li.group-label {
  cursor: default;
  padding: 0.75rem 0.6rem 0.25rem;
  font-size: var(--fs-xs);
  font-weight: 700;
  text-transform: capitalize;
  color: var(--text-faint);
}
li.group-label:hover {
  background: transparent;
}
li:hover {
  background: var(--surface-2);
}
li.active {
  background: var(--primary-weak);
  color: var(--primary-weak-text);
  font-weight: 600;
}
.name {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.count {
  flex-shrink: 0;
  font-size: var(--fs-xs);
  font-weight: 700;
  min-width: 22px;
  text-align: center;
  padding: 0.1rem 0.45rem;
  border-radius: 999px;
  background: var(--surface-2);
  color: var(--text-muted);
}
.dot {
  width: 11px;
  height: 11px;
  border-radius: 50%;
  display: inline-block;
  flex-shrink: 0;
}
.dot.all {
  background: linear-gradient(135deg, var(--primary), var(--info-weak-text));
}
.settings-link {
  margin-top: 0.75rem;
  border: none;
  background: transparent;
  color: var(--text-muted);
  font-size: var(--fs-sm);
  font-weight: 600;
  text-align: left;
  padding: 0.6rem 0.7rem;
  border-radius: var(--radius-sm);
  cursor: pointer;
}
.settings-link:hover {
  background: var(--surface-2);
  color: var(--text);
}
</style>
