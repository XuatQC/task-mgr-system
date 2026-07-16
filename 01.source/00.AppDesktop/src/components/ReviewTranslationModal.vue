<template>
  <div class="overlay" @click.self="$emit('close')">
    <div class="modal wide" role="dialog" aria-modal="true">
      <header class="modal-head">
        <h2>{{ t('reviewTranslation.title') }}</h2>
        <button type="button" class="btn-icon" @click="$emit('close')">×</button>
      </header>

      <div class="body">
        <div class="field" v-if="titleTr !== null">
          <span class="field-label">{{ t('reviewTranslation.titleField') }}</span>
          <input v-model="titleTr" type="text" />
          <div class="preview">{{ t('reviewTranslation.preview') }}: {{ assembleTitle(currentTitle, titleTr) }}</div>
        </div>

        <div class="field" v-if="descTr !== null">
          <label class="chk"><input type="checkbox" v-model="descInclude" /> {{ t('reviewTranslation.descriptionField') }}</label>
          <textarea v-model="descTr" :disabled="!descInclude"></textarea>
        </div>

        <div class="field" v-for="c in commentTrs" :key="c.id">
          <label class="chk"><input type="checkbox" v-model="c.include" /> {{ t('reviewTranslation.commentField') }}</label>
          <textarea v-model="c.text" :disabled="!c.include"></textarea>
        </div>

        <div class="row">
          <div class="field">
            <span class="field-label">{{ t('reviewTranslation.notify') }}</span>
            <select multiple v-model="notifyIds" class="multi">
              <option v-for="u in users" :key="u.id" :value="u.id">{{ u.name }}</option>
            </select>
          </div>
          <div class="field">
            <span class="field-label">{{ t('reviewTranslation.transferTo') }}</span>
            <select v-model="assigneeId">
              <option :value="null">{{ t('reviewTranslation.keepAssignee') }}</option>
              <option v-for="u in users" :key="u.id" :value="u.id">{{ u.name }}</option>
            </select>
          </div>
        </div>

        <p v-if="error" class="pw-error">{{ error }}</p>
      </div>

      <div class="actions">
        <button type="button" class="btn btn-ghost" @click="$emit('close')">{{ t('todo.cancel') }}</button>
        <button type="button" class="btn btn-primary" :disabled="submitting || !hasSomething" @click="onSubmit">
          {{ submitting ? t('reviewTranslation.submitting') : t('reviewTranslation.submit') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { assembleTitle } from '../utils/translation'
import type { BacklogUser, SubmitTranslationPayload } from '../types'

const props = defineProps<{
  taskId: number
  currentTitle: string
  currentAssigneeId: number | null
  titleTranslation: string | null
  descriptionTranslation: string | null
  commentTranslations: { id: string; text: string }[]
  users: BacklogUser[]
}>()
const emit = defineEmits<{ close: []; submit: [payload: SubmitTranslationPayload] }>()
const { t } = useI18n()

const titleTr = ref<string | null>(props.titleTranslation)
const descTr = ref<string | null>(props.descriptionTranslation)
const descInclude = ref(props.descriptionTranslation !== null)
const commentTrs = reactive(props.commentTranslations.map((c) => ({ ...c, include: true })))
const notifyIds = ref<number[]>([])
const assigneeId = ref<number | null>(props.currentAssigneeId)
const submitting = ref(false)
const error = ref('')

const includedComments = computed(() => {
  const out: string[] = []
  if (descInclude.value && descTr.value && descTr.value.trim()) out.push(descTr.value.trim())
  for (const c of commentTrs) if (c.include && c.text.trim()) out.push(c.text.trim())
  return out
})
const newTitle = computed<string | null>(() => {
  if (!titleTr.value || !titleTr.value.trim()) return null
  const assembled = assembleTitle(props.currentTitle, titleTr.value)
  return assembled === props.currentTitle ? null : assembled
})
const assigneeChanged = computed(() =>
  assigneeId.value !== null && assigneeId.value !== props.currentAssigneeId ? assigneeId.value : null,
)
const hasSomething = computed(
  () => newTitle.value !== null || assigneeChanged.value !== null || includedComments.value.length > 0,
)

function onSubmit() {
  if (!hasSomething.value) return
  submitting.value = true
  error.value = ''
  emit('submit', {
    task_id: props.taskId,
    new_title: newTitle.value,
    comments: includedComments.value,
    assignee_id: assigneeChanged.value,
    notified_user_ids: notifyIds.value,
  })
}
defineExpose({
  fail(msg: string) { submitting.value = false; error.value = msg },
})
</script>

<style scoped>
.overlay { position: fixed; inset: 0; background: rgba(16,24,40,.5); display: flex; align-items: center; justify-content: center; padding: 1rem; }
.modal { background: var(--surface); padding: 1.5rem; border-radius: var(--radius-lg); width: 640px; max-width: 100%; box-shadow: var(--shadow-lg); }
.modal.wide { width: 680px; }
.modal-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 1rem; }
.body { display: flex; flex-direction: column; gap: 1rem; max-height: 62vh; overflow-y: auto; }
.field { display: flex; flex-direction: column; gap: .35rem; }
.row { display: flex; gap: 1rem; }
.row .field { flex: 1; }
.preview { font-size: 12px; color: var(--text-3); }
.chk { display: flex; gap: .5rem; align-items: center; font-size: 13px; font-weight: 600; }
.multi { min-height: 96px; }
.actions { display: flex; justify-content: flex-end; gap: .6rem; margin-top: 1rem; }
.pw-error { color: var(--red); margin: 0; font-size: var(--fs-sm); }
</style>
