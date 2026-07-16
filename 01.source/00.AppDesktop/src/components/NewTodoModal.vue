<template>
  <div class="overlay" @click.self="$emit('close')">
    <div class="modal" role="dialog" aria-modal="true">
      <header class="modal-head">
        <h2>{{ t('tasks.new') }}</h2>
        <button type="button" class="btn-icon" @click="$emit('close')">×</button>
      </header>
      <form @submit.prevent="onSubmit">
        <div class="field">
          <span class="field-label">{{ t('todo.title') }}</span>
          <input v-model="title" type="text" required />
        </div>
        <div class="field">
          <span class="field-label">{{ t('todo.description') }}</span>
          <textarea v-model="description"></textarea>
        </div>
        <div class="row">
          <div class="field">
            <span class="field-label">{{ t('todo.project') }}</span>
            <select v-model="projectId">
              <option :value="null">{{ t('todo.none') }}</option>
              <option v-for="p in projects" :key="p.id" :value="p.id">{{ p.name }}</option>
            </select>
          </div>
          <div class="field">
            <span class="field-label">{{ t('todo.priority') }}</span>
            <select v-model="priority">
              <option :value="null">{{ t('todo.none') }}</option>
              <option value="high">{{ t('priority.high') }}</option>
              <option value="normal">{{ t('priority.normal') }}</option>
              <option value="low">{{ t('priority.low') }}</option>
            </select>
          </div>
        </div>
        <div class="field">
          <span class="field-label">{{ t('todo.due') }}</span>
          <input v-model="dueDate" type="date" />
        </div>
        <div class="actions">
          <button type="button" class="btn btn-ghost" @click="$emit('close')">
            {{ t('todo.cancel') }}
          </button>
          <button type="submit" class="btn btn-primary" :disabled="!title.trim()">
            {{ t('todo.save') }}
          </button>
        </div>
      </form>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Project, NewTodo } from '../types'

defineProps<{ projects: Project[] }>()
const emit = defineEmits<{ save: [todo: NewTodo]; close: [] }>()

const { t } = useI18n()

const title = ref('')
const description = ref('')
const projectId = ref<number | null>(null)
const priority = ref<string | null>(null)
const dueDate = ref('')

function onSubmit() {
  if (!title.value.trim()) return
  const todo: NewTodo = { title: title.value.trim() }
  if (description.value.trim()) todo.description = description.value.trim()
  if (projectId.value != null) todo.project_id = projectId.value
  if (priority.value) todo.priority = priority.value
  if (dueDate.value) todo.due_date = dueDate.value
  emit('save', todo)
}
</script>

<style scoped>
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(16, 24, 40, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  animation: fade 160ms ease;
}
.modal {
  background: var(--surface);
  padding: 1.75rem;
  border-radius: var(--radius-lg);
  width: 480px;
  max-width: 100%;
  box-shadow: var(--shadow-lg);
  animation: pop 180ms ease;
}
.modal-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 1.25rem;
}
.modal-head h2 {
  font-size: var(--fs-lg);
}
form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
.row {
  display: flex;
  gap: 1rem;
}
.row .field {
  flex: 1;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.6rem;
  margin-top: 0.5rem;
}
@keyframes fade {
  from {
    opacity: 0;
  }
}
@keyframes pop {
  from {
    opacity: 0;
    transform: translateY(8px) scale(0.98);
  }
}
</style>
