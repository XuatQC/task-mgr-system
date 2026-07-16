<template>
  <div class="proj">
    <GlobalTopBar />

    <!-- Project header bar -->
    <div class="pbar">
      <div class="pico" :style="{ background: gradient }">{{ initials }}</div>
      <div>
        <span class="pname">{{ project?.name || '—' }}</span>
        <span class="pkey">· {{ sourceLabel }} {{ project?.external_key ? '· ' + project.external_key : '' }}</span>
      </div>
      <div class="spacer"></div>
      <div class="members">
        <div class="m" style="background:#3b6fe0">NA</div>
        <div class="m" style="background:#1f9d55">TB</div>
        <div class="m" style="background:#c47f16">LC</div>
        <div class="m more">+5</div>
      </div>
      <RouterLink class="btn" to="/connectors" style="margin-left:12px">🔄 {{ t('project.syncNow') }}</RouterLink>
    </div>

    <!-- Body: left menu | main (+ optional right) -->
    <div class="wrap" :class="{ 'no-right': !$slots.right }">
      <nav class="pmenu">
        <button class="pm-add" @click="$emit('add-task')">＋ {{ t('project.addTask') }}</button>
        <button
          v-for="item in items"
          :key="item.key"
          class="pm-item"
          :class="{ active: item.key === active }"
          @click="$emit('select', item.key)"
        >
          <span class="ic">{{ item.icon }}</span> {{ item.label }}
          <span v-if="item.count != null" class="c">{{ item.count }}</span>
        </button>
      </nav>
      <slot />
      <aside v-if="$slots.right" class="right"><slot name="right" /></aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import GlobalTopBar from './GlobalTopBar.vue'
import type { Project } from '../types'

const props = defineProps<{
  project: Project | null
  active: string
  taskCount?: number
}>()
defineEmits<{ (e: 'select', key: string): void; (e: 'add-task'): void }>()

const { t } = useI18n()

const items = computed(() => [
  { key: 'home', icon: '🏠', label: t('project.home'), count: null as number | null },
  { key: 'tasks', icon: '📋', label: t('project.tasks'), count: props.taskCount ?? null },
  { key: 'reminders', icon: '⏰', label: t('project.reminders'), count: null },
  { key: 'translation', icon: '🌐', label: t('project.translation'), count: null },
  { key: 'members', icon: '👥', label: t('project.members'), count: null },
  { key: 'settings', icon: '⚙', label: t('project.settings'), count: null },
])

const GRADIENTS = [
  'linear-gradient(135deg,#3b6fe0,#7a5bf0)',
  'linear-gradient(135deg,#1f9d55,#3b6fe0)',
  'linear-gradient(135deg,#c47f16,#d0392b)',
]
const gradient = computed(() => GRADIENTS[(props.project?.id ?? 0) % GRADIENTS.length])
const initials = computed(() => (props.project?.name || '?').trim().slice(0, 2).toUpperCase())
const sourceLabel = computed(() => {
  const src = props.project?.source
  if (!src) return ''
  const key = `source.${src}`
  const label = t(key)
  return label === key ? src : label
})
</script>

<style scoped>
.proj {
  display: flex;
  flex-direction: column;
  height: 100vh;
  overflow: hidden;
  background: var(--bg);
}
.pbar {
  display: flex;
  align-items: center;
  gap: 12px;
  background: var(--surface);
  border-bottom: 1px solid var(--border);
  padding: 12px 18px;
  flex-shrink: 0;
}
.pico {
  width: 30px;
  height: 30px;
  border-radius: 8px;
  color: #fff;
  display: grid;
  place-items: center;
  font-weight: 700;
  font-size: 13px;
}
.pname {
  font-size: 16px;
  font-weight: 700;
}
.pkey {
  font-size: 12px;
  color: var(--text-3);
  font-weight: 500;
  margin-left: 2px;
}
.members {
  display: flex;
  align-items: center;
}
.members .m {
  width: 28px;
  height: 28px;
  border-radius: 50%;
  border: 2px solid var(--surface);
  display: grid;
  place-items: center;
  font-size: 10.5px;
  font-weight: 700;
  color: #fff;
  margin-left: -7px;
}
.members .more {
  background: var(--gray-weak);
  color: var(--text-2);
}
.wrap {
  flex: 1;
  display: grid;
  grid-template-columns: 196px 1fr 320px;
  overflow: hidden;
}
.wrap.no-right {
  grid-template-columns: 196px 1fr;
}
.pmenu {
  background: var(--surface);
  border-right: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  overflow-y: auto;
}
.pm-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 11px 16px;
  color: var(--text-2);
  cursor: pointer;
  font-size: 14px;
  font-weight: 550;
  border-left: 3px solid transparent;
  background: none;
  border-top: none;
  border-right: none;
  border-bottom: none;
  text-align: left;
  font-family: inherit;
  width: 100%;
}
.pm-item:hover {
  background: var(--gray-weak);
  color: var(--text);
}
.pm-item.active {
  background: var(--brand-weak);
  border-left-color: var(--brand);
  color: var(--brand);
  font-weight: 650;
}
.pm-item .ic {
  width: 20px;
  text-align: center;
  font-size: 15px;
}
.pm-item .c {
  margin-left: auto;
  font-size: 11px;
  font-weight: 700;
  background: var(--gray-weak);
  color: var(--text-3);
  border-radius: 20px;
  padding: 1px 8px;
}
.pm-item.active .c {
  background: var(--surface);
  color: var(--brand);
}
.pm-add {
  margin: 12px 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  background: var(--brand);
  color: #fff;
  border: none;
  border-radius: 8px;
  padding: 10px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  font-family: inherit;
}
.pm-add:hover {
  filter: brightness(1.06);
}
.right {
  background: var(--surface-2);
  border-left: 1px solid var(--border);
  overflow-y: auto;
  padding: 18px 16px;
}
</style>
