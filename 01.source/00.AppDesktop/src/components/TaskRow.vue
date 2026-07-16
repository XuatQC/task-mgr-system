<template>
  <div class="task-row" :class="{ done: task.status === 'done' }">
    <input
      type="checkbox"
      class="check"
      :checked="task.status === 'done'"
      @change="$emit('toggle', task.id, task.status)"
    />
    <span
      v-if="task.priority"
      class="prio-dot"
      :class="task.priority"
      :title="task.priority"
      aria-hidden="true"
    ></span>
    <span data-test="title" class="title" :class="{ done: task.status === 'done' }">
      {{ task.title }}
    </span>
    <span
      v-if="projectName"
      class="chip project"
      :style="{ background: chipColor(task.project_id ?? projectName), color: '#fff' }"
    >
      {{ projectName }}
    </span>
    <span data-test="source-badge" class="badge source">{{ task.source }}</span>
    <span v-if="task.due_date" class="badge due">{{ task.due_date }}</span>
    <div class="actions">
      <button
        v-if="task.url"
        type="button"
        class="btn-icon"
        title="Open"
        @click="$emit('open-url', task.url)"
      >
        ↗
      </button>
      <button
        v-if="task.relation === 'manual'"
        type="button"
        class="btn-icon danger"
        title="Delete"
        @click="$emit('delete', task.id)"
      >
        ×
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Task } from '../types'
import { chipColor } from '../utils/palette'

defineProps<{ task: Task; projectName?: string }>()
defineEmits<{
  toggle: [id: number, status: string]
  'open-url': [url: string]
  delete: [id: number]
}>()
</script>

<style scoped>
.task-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.95rem 1.15rem;
  border-bottom: 1px solid var(--border);
  transition: background 130ms ease;
}
.task-row:last-child {
  border-bottom: none;
}
.task-row:hover {
  background: var(--surface-2);
}
.check {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  accent-color: var(--primary);
  cursor: pointer;
}
.prio-dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  flex-shrink: 0;
}
.prio-dot.high {
  background: var(--danger);
}
.prio-dot.normal {
  background: var(--warn-weak-text);
}
.prio-dot.low {
  background: var(--info-weak-text);
}
.title {
  flex: 1;
  font-size: var(--fs-base);
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.title.done {
  text-decoration: line-through;
  color: var(--text-faint);
}
.chip,
.badge {
  flex-shrink: 0;
  font-size: var(--fs-xs);
  font-weight: 600;
  padding: 0.2rem 0.55rem;
  border-radius: 999px;
  background: var(--surface-2);
  border: 1px solid var(--border);
  color: var(--text-muted);
}
.chip.project {
  border: none;
}
.badge.source {
  text-transform: capitalize;
}
.actions {
  display: flex;
  gap: 0.15rem;
  flex-shrink: 0;
  opacity: 0;
  transition: opacity 130ms ease;
}
.task-row:hover .actions,
.task-row:focus-within .actions {
  opacity: 1;
}
</style>
