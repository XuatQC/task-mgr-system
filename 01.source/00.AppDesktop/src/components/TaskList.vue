<template>
  <div v-if="tasks.length === 0" class="empty">
    <div class="empty-mark" aria-hidden="true">✓</div>
    <p>{{ emptyText || defaultEmpty }}</p>
  </div>
  <div v-else class="task-list">
    <template v-for="task in tasks" :key="task.id">
      <slot name="row" :task="task">
        <TaskRow
          :task="task"
          @toggle="(id, status) => $emit('toggle', id, status)"
          @open-url="(url) => $emit('open-url', url)"
          @delete="(id) => $emit('delete', id)"
        />
      </slot>
    </template>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Task } from '../types'
import TaskRow from './TaskRow.vue'

withDefaults(defineProps<{ tasks: Task[]; emptyText?: string }>(), {
  emptyText: '',
})
defineEmits<{
  toggle: [id: number, status: string]
  'open-url': [url: string]
  delete: [id: number]
}>()

const { t } = useI18n()
const defaultEmpty = t('tasks.empty')
</script>

<style scoped>
.task-list {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  overflow: hidden;
  box-shadow: var(--shadow-sm);
}
.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.75rem;
  padding: 4rem 1rem;
  color: var(--text-faint);
  text-align: center;
}
.empty p {
  margin: 0;
  font-size: var(--fs-md);
}
.empty-mark {
  width: 64px;
  height: 64px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 2rem;
  color: var(--primary);
  background: var(--primary-weak);
  border-radius: 50%;
}
</style>
