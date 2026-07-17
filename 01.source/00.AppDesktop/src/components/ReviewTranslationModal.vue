<template>
  <div class="overlay" @click.self="$emit('close')">
    <div class="modal" role="dialog" aria-modal="true">
      <header class="modal-head">
        <span class="head-ico"><Icon name="languages" :size="18" /></span>
        <div class="head-text">
          <h2>{{ t('reviewTranslation.title') }}</h2>
          <p class="head-sub">{{ t('reviewTranslation.subtitle') }}</p>
        </div>
        <button type="button" class="btn-icon" :aria-label="t('todo.cancel')" @click="$emit('close')">
          <Icon name="x" :size="18" />
        </button>
      </header>

      <div class="body">
        <!-- Title -->
        <section class="tr-block" v-if="titleTr !== null">
          <div class="tr-head"><span class="tr-label">{{ t('reviewTranslation.titleField') }}</span></div>
          <input v-model="titleTr" type="text" />
          <div class="preview">
            <span class="preview-tag">{{ t('reviewTranslation.preview') }}</span>
            <span class="preview-val">{{ assembleTitle(currentTitle, titleTr) }}</span>
          </div>
        </section>

        <!-- Description -->
        <section class="tr-block" v-if="descTr !== null" :class="{ off: !descInclude }">
          <div class="tr-head">
            <span class="tr-label">{{ t('reviewTranslation.descriptionField') }}</span>
            <label class="toggle">
              <input type="checkbox" v-model="descInclude" />
              <span class="track"><span class="thumb"></span></span>
            </label>
          </div>
          <textarea v-model="descTr" :disabled="!descInclude"></textarea>
        </section>

        <!-- Comments -->
        <section class="tr-block" v-for="c in commentTrs" :key="c.id" :class="{ off: !c.include }">
          <div class="tr-head">
            <span class="tr-label">{{ t('reviewTranslation.commentField') }}</span>
            <label class="toggle">
              <input type="checkbox" v-model="c.include" />
              <span class="track"><span class="thumb"></span></span>
            </label>
          </div>
          <textarea v-model="c.text" :disabled="!c.include"></textarea>
        </section>

        <!-- Options -->
        <section class="opts">
          <div class="opt">
            <span class="opt-label"><Icon name="bell" :size="15" />{{ t('reviewTranslation.notify') }}</span>
            <div ref="notifyRoot" class="combo" :class="{ focus: notifyOpen }">
              <div class="combo-field" @click="focusNotify">
                <span v-for="u in selectedUsers" :key="u.id" class="token">
                  <span class="token-av" :style="avatarStyle(u.name)">{{ initials(u.name) }}</span>
                  {{ u.name }}
                  <button type="button" class="token-x" :aria-label="t('todo.cancel')" @click.stop="removeNotify(u.id)">
                    <Icon name="x" :size="12" />
                  </button>
                </span>
                <input
                  ref="notifyInput"
                  v-model="notifyQuery"
                  class="combo-input"
                  type="text"
                  role="combobox"
                  aria-autocomplete="list"
                  :aria-expanded="notifyOpen"
                  :placeholder="selectedUsers.length ? '' : t('reviewTranslation.notifyPlaceholder')"
                  @focus="notifyOpen = true"
                  @keydown="onNotifyKey"
                />
              </div>
              <ul v-if="notifyOpen && filteredUsers.length" class="combo-list" role="listbox">
                <li
                  v-for="(u, i) in filteredUsers"
                  :key="u.id"
                  class="combo-opt"
                  :class="{ active: i === activeIndex }"
                  role="option"
                  :aria-selected="i === activeIndex"
                  @mousedown.prevent="addNotify(u.id)"
                  @mouseenter="activeIndex = i"
                >
                  <span class="token-av" :style="avatarStyle(u.name)">{{ initials(u.name) }}</span>
                  {{ u.name }}
                </li>
              </ul>
              <div v-else-if="notifyOpen && notifyQuery" class="combo-none">{{ t('reviewTranslation.noMatch') }}</div>
            </div>
          </div>

          <div class="opt">
            <span class="opt-label"><Icon name="userSwitch" :size="15" />{{ t('reviewTranslation.transferTo') }}</span>
            <select v-model="assigneeId">
              <option :value="null">{{ t('reviewTranslation.keepAssignee') }}</option>
              <option v-for="u in users" :key="u.id" :value="u.id">{{ u.name }}</option>
            </select>
          </div>
        </section>

        <p v-if="error" class="alert-error">
          <Icon name="alert" :size="15" />{{ error }}
        </p>
      </div>

      <footer class="actions">
        <button type="button" class="btn btn-ghost" @click="$emit('close')">{{ t('todo.cancel') }}</button>
        <button type="button" class="btn btn-primary" :disabled="submitting || !hasSomething" @click="onSubmit">
          <Icon name="send" :size="15" />
          {{ submitting ? t('reviewTranslation.submitting') : t('reviewTranslation.submit') }}
        </button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted, onUnmounted, nextTick } from 'vue'
import { useI18n } from 'vue-i18n'
import Icon from './Icon.vue'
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

// ----- Notify: Backlog-style typeahead (type → suggestions → pick as token) -----
const notifyRoot = ref<HTMLElement | null>(null)
const notifyInput = ref<HTMLInputElement | null>(null)
const notifyQuery = ref('')
const notifyOpen = ref(false)
const activeIndex = ref(0)

const selectedUsers = computed(() => props.users.filter((u) => notifyIds.value.includes(u.id)))
const filteredUsers = computed(() => {
  const q = notifyQuery.value.trim().toLowerCase()
  return props.users.filter(
    (u) => !notifyIds.value.includes(u.id) && (!q || u.name.toLowerCase().includes(q)),
  )
})

function focusNotify() {
  notifyOpen.value = true
  notifyInput.value?.focus()
}
function addNotify(id: number) {
  if (!notifyIds.value.includes(id)) notifyIds.value.push(id)
  notifyQuery.value = ''
  activeIndex.value = 0
  nextTick(() => notifyInput.value?.focus())
}
function removeNotify(id: number) {
  const i = notifyIds.value.indexOf(id)
  if (i !== -1) notifyIds.value.splice(i, 1)
}
function onNotifyKey(e: KeyboardEvent) {
  const list = filteredUsers.value
  if (e.key === 'ArrowDown') {
    e.preventDefault(); notifyOpen.value = true
    activeIndex.value = Math.min(activeIndex.value + 1, list.length - 1)
  } else if (e.key === 'ArrowUp') {
    e.preventDefault(); activeIndex.value = Math.max(activeIndex.value - 1, 0)
  } else if (e.key === 'Enter') {
    if (notifyOpen.value && list[activeIndex.value]) { e.preventDefault(); addNotify(list[activeIndex.value].id) }
  } else if (e.key === 'Escape') {
    notifyOpen.value = false
  } else if (e.key === 'Backspace' && !notifyQuery.value && selectedUsers.value.length) {
    removeNotify(selectedUsers.value[selectedUsers.value.length - 1].id)
  }
}
function onDocPointer(e: PointerEvent) {
  if (notifyRoot.value && !notifyRoot.value.contains(e.target as Node)) notifyOpen.value = false
}
onMounted(() => document.addEventListener('pointerdown', onDocPointer))
onUnmounted(() => document.removeEventListener('pointerdown', onDocPointer))

// Token avatars — deterministic initials + tint from the user name.
const AVATAR_TINTS = [
  ['var(--brand-weak)', 'var(--brand)'],
  ['var(--purple-weak)', 'var(--purple)'],
  ['var(--green-weak)', 'var(--green)'],
  ['var(--amber-weak)', 'var(--amber)'],
  ['var(--red-weak)', 'var(--red)'],
]
function initials(name: string): string {
  const parts = (name || '').trim().split(/\s+/).filter(Boolean)
  if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase()
  return (name || '?').slice(0, 2).toUpperCase()
}
function avatarStyle(name: string): Record<string, string> {
  let h = 0
  for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) >>> 0
  const [bg, fg] = AVATAR_TINTS[h % AVATAR_TINTS.length]
  return { background: bg, color: fg }
}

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
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(16, 24, 40, 0.55);
  backdrop-filter: blur(2px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  z-index: 100;
}
.modal {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  width: 640px;
  max-width: 100%;
  max-height: 90vh;
  display: flex;
  flex-direction: column;
  box-shadow: var(--shadow-lg);
  animation: pop 180ms ease;
}
@keyframes pop {
  from { opacity: 0; transform: translateY(8px) scale(0.985); }
  to { opacity: 1; transform: none; }
}

/* ---------- Header ---------- */
.modal-head {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 18px;
  border-bottom: 1px solid var(--border);
}
.head-ico {
  width: 34px;
  height: 34px;
  border-radius: 9px;
  display: grid;
  place-items: center;
  background: var(--brand-weak);
  color: var(--brand);
  flex-shrink: 0;
}
.head-text { flex: 1; min-width: 0; }
.modal-head h2 { font-size: 15.5px; font-weight: 700; }
.head-sub { margin: 2px 0 0; font-size: 12px; color: var(--text-3); }

/* ---------- Body ---------- */
.body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px 18px;
  overflow-y: auto;
}

/* ---------- Translation block ---------- */
.tr-block {
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 11px 12px;
  transition: opacity 140ms ease;
}
.tr-block.off { opacity: 0.55; }
.tr-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 8px;
}
.tr-label {
  font-size: 11.5px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.4px;
  color: var(--text-3);
}
.tr-block input,
.tr-block textarea {
  width: 100%;
  background: var(--surface);
  font-size: 15px;
  line-height: 1.6;
}
.tr-block textarea { min-height: 120px; }
.preview {
  display: flex;
  gap: 7px;
  margin-top: 8px;
  font-size: 12px;
  color: var(--text-2);
  line-height: 1.5;
}
.preview-tag {
  flex-shrink: 0;
  font-weight: 650;
  color: var(--text-3);
}
.preview-val { color: var(--text); }

/* ---------- Toggle switch ---------- */
.toggle { display: inline-flex; align-items: center; cursor: pointer; }
.toggle input { position: absolute; opacity: 0; width: 0; height: 0; }
.track {
  width: 38px;
  height: 22px;
  border-radius: 20px;
  background: var(--border-strong);
  position: relative;
  transition: background 150ms ease;
}
.thumb {
  position: absolute;
  top: 2.5px;
  left: 2.5px;
  width: 17px;
  height: 17px;
  border-radius: 50%;
  background: #fff;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
  transition: transform 150ms ease;
}
.toggle input:checked + .track { background: var(--brand); }
.toggle input:checked + .track .thumb { transform: translateX(16px); }
.toggle input:focus-visible + .track { box-shadow: 0 0 0 3px var(--ring); }

/* ---------- Options ---------- */
.opts {
  display: flex;
  flex-direction: column;
  gap: 14px;
  border-top: 1px solid var(--border);
  padding-top: 14px;
}
.opt { display: flex; flex-direction: column; gap: 8px; }
.opt-label {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-size: var(--fs-sm);
  font-weight: 600;
  color: var(--text-2);
}
.opt-label :deep(.icon) { color: var(--text-3); }
.opt-empty { font-size: 13px; color: var(--text-3); }
.opt select { width: 100%; }

/* ---------- Notify typeahead (combobox) ---------- */
.combo { position: relative; }
.combo-field {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 5px 8px;
  border: 1px solid var(--border-strong);
  border-radius: 8px;
  background: var(--surface-2);
  cursor: text;
  transition: border-color 150ms ease, box-shadow 150ms ease, background 150ms ease;
}
.combo.focus .combo-field {
  border-color: var(--brand);
  background: var(--surface);
  box-shadow: 0 0 0 3px var(--ring);
}
.token {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 3px 4px 3px 4px;
  border-radius: 20px;
  background: var(--brand-weak);
  color: var(--brand);
  font-size: 12.5px;
  font-weight: 600;
}
.token-av {
  width: 20px;
  height: 20px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-size: 9.5px;
  font-weight: 700;
}
.token-x {
  display: grid;
  place-items: center;
  border: none;
  background: transparent;
  color: var(--brand);
  cursor: pointer;
  padding: 2px;
  border-radius: 50%;
  opacity: 0.7;
}
.token-x:hover { opacity: 1; background: rgba(0, 0, 0, 0.08); }
.combo-input {
  flex: 1;
  min-width: 120px;
  border: none !important;
  background: transparent !important;
  box-shadow: none !important;
  padding: 4px 2px !important;
  font-size: var(--fs-base);
}
.combo-list {
  position: absolute;
  z-index: 10;
  top: calc(100% + 4px);
  left: 0;
  right: 0;
  margin: 0;
  padding: 4px;
  list-style: none;
  max-height: 210px;
  overflow-y: auto;
  background: var(--surface);
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  box-shadow: var(--shadow-lg);
}
.combo-opt {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 7px 9px;
  border-radius: 7px;
  font-size: 13px;
  color: var(--text);
  cursor: pointer;
}
.combo-opt.active { background: var(--brand-weak); color: var(--brand); }
.combo-none {
  position: absolute;
  z-index: 10;
  top: calc(100% + 4px);
  left: 0;
  right: 0;
  padding: 10px 12px;
  background: var(--surface);
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  box-shadow: var(--shadow-lg);
  font-size: 12.5px;
  color: var(--text-3);
}

/* ---------- Error ---------- */
.alert-error {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0;
  padding: 9px 11px;
  border-radius: 9px;
  background: var(--red-weak);
  color: var(--red);
  font-size: var(--fs-sm);
  font-weight: 550;
}

/* ---------- Actions ---------- */
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.6rem;
  padding: 14px 18px;
  border-top: 1px solid var(--border);
}

@media (prefers-reduced-motion: reduce) {
  .modal { animation: none; }
}
</style>
