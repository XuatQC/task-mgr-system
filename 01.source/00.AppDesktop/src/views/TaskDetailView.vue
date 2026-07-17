<template>
  <ProjectChrome :project="project" active="tasks" @select="goProject" @add-task="goProject">
    <main class="main">
      <div class="dtopbar">
        <RouterLink class="crumb-link" :to="project ? `/project/${project.id}` : '/'">{{ t('project.tasks') }}</RouterLink>
        <Icon name="chevronRight" :size="14" class="crumb-sep" />
        <span class="crumb-cur">{{ shownId }}</span>
        <div class="spacer"></div>
        <RouterLink class="btn btn-ghost sm" :to="project ? `/project/${project.id}` : '/'">
          {{ t('taskDetail.breadcrumbBack') }}
        </RouterLink>
      </div>

      <div v-if="!task" class="content-grid">
        <div class="col-main">
          <div class="empty-block">
            <Icon name="file" :size="26" />
            <p>{{ t('taskDetail.notFound') }}</p>
          </div>
        </div>
      </div>

      <div v-else class="content-grid">
        <!-- LEFT -->
        <div class="col-main">
          <header class="hero">
            <div class="hero-top">
              <span class="src-chip">
                <span class="sqs" :class="task.source" style="width: 22px; height: 22px; font-size: 11px">{{ srcAbbr(task.source) }}</span>
                {{ sourceLabel(task.source) }}
              </span>
              <span class="badge status-pill" :class="statusTone(task.status)">
                <span class="dot" :class="statusTone(task.status)"></span>{{ statusLabel(task.status) }}
              </span>
            </div>

            <h1 class="title">{{ shownTitle }}</h1>

            <div class="id-line">
              <span class="mono">{{ shownId }}</span>
              <template v-if="openTarget">
                <span class="id-dot">·</span>
                <a class="open-link" href="#" @click.prevent="open(openTarget!)">
                  {{ t('taskDetail.openOn', { src: sourceLabel(task.source) }) }}<Icon name="external" :size="13" />
                </a>
              </template>
            </div>

            <div class="meta-strip">
              <div v-if="task.priority" class="meta-item">
                <Icon name="flag" :size="15" class="mi-ico prio" />
                <span class="mi-k">{{ t('taskDetail.priorityLabel') }}</span>
                <span class="mi-v">{{ priorityLabel(task.priority) }}</span>
              </div>
              <div v-if="task.due_date" class="meta-item">
                <Icon name="calendar" :size="15" class="mi-ico due" />
                <span class="mi-k">{{ t('taskDetail.dueLabel') }}</span>
                <span class="mi-v">{{ formatDate(task.due_date) }}</span>
              </div>
              <div class="meta-item">
                <Icon name="folder" :size="15" class="mi-ico" />
                <span class="mi-k">{{ t('taskDetail.projectLabel') }}</span>
                <span class="mi-v">{{ project?.name || '—' }}</span>
              </div>
            </div>
          </header>

          <div v-if="isBacklog && cliOk === false" class="note warn cli-note">
            <Icon name="alert" :size="16" class="i" />
            <span>{{ t('taskDetail.cliMissing') }}</span>
          </div>

          <!-- Description -->
          <section class="card">
            <div class="card-h">
              <Icon name="file" :size="16" class="ch-ico" />
              <span>{{ t('taskDetail.descTitle') }}</span>
              <button
                v-if="isBacklog"
                type="button"
                class="btn btn-primary tr-btn"
                :disabled="translating || cliOk === false"
                @click="onTranslate"
              >
                <Icon name="globe" :size="16" />
                {{ translating ? t('taskDetail.translating') : t('taskDetail.translate') }}
              </button>
            </div>
            <div class="card-b">
              <div v-if="shownDesc" class="desc">{{ shownDesc }}</div>
              <div v-else class="desc-empty">—</div>
            </div>
          </section>

          <!-- Comments (backlog only) -->
          <section v-if="isBacklog" class="card">
            <div class="card-h">
              <Icon name="comment" :size="16" class="ch-ico" />
              <span>{{ t('taskDetail.comments') }}</span>
              <span v-if="comments.length" class="count-pill">{{ comments.length }}</span>
            </div>
            <div class="card-b">
              <div v-if="comments.length === 0" class="cmt-empty">
                <Icon name="comment" :size="22" />
                <span>{{ t('taskDetail.noComments') }}</span>
              </div>
              <div v-else class="cmt-list">
                <article v-for="c in comments" :key="c.id" class="cmt">
                  <div class="avatar" :style="avatarStyle(c.author)">{{ initials(c.author) }}</div>
                  <div class="cmt-main">
                    <div class="cmt-head">
                      <span class="cmt-author">{{ c.author || '—' }}</span>
                      <span class="cmt-time">{{ formatDateTime(c.created) }}</span>
                      <button
                        v-if="c.content"
                        type="button"
                        class="btn sm tr-btn cmt-tr"
                        :disabled="translatingCommentId !== null || cliOk === false"
                        @click="onTranslateComment(c)"
                      >
                        <Icon name="globe" :size="14" />
                        {{ translatingCommentId === c.id ? t('taskDetail.translating') : t('taskDetail.translate') }}
                      </button>
                    </div>
                    <div class="cmt-body">{{ c.content || '—' }}</div>
                  </div>
                </article>
              </div>
            </div>
          </section>
        </div>

        <!-- RIGHT -->
        <aside class="col-side">
          <div class="side-card">
            <div class="side-h">
              <Icon name="link" :size="15" />{{ t('taskDetail.taskSource') }}
            </div>
            <div class="side-b">
              <div class="meta-row">
                <span class="k"><Icon name="link" :size="14" />Source</span>
                <span class="v">{{ sourceLabel(task.source) }}</span>
              </div>
              <div class="meta-row">
                <span class="k"><Icon name="file" :size="14" />External ID</span>
                <span class="v mono">{{ task.external_id || '—' }}</span>
              </div>
              <div class="meta-row">
                <span class="k"><Icon name="clock" :size="14" />{{ t('connectors.lastSync') }}</span>
                <span class="v">{{ formatDateTime(task.source_updated) }}</span>
              </div>
              <div class="meta-row">
                <span class="k"><Icon name="clock" :size="14" />Updated</span>
                <span class="v">{{ formatDateTime(task.updated_at) }}</span>
              </div>
            </div>
          </div>
        </aside>
      </div>

      <transition name="toast">
        <div v-if="toast" class="toast">
          <Icon name="check" :size="16" />{{ toast }}
        </div>
      </transition>
    </main>

    <ReviewTranslationModal
      v-if="showModal"
      ref="modalRef"
      v-bind="modalProps"
      @close="showModal = false"
      @submit="onModalSubmit"
    />
  </ProjectChrome>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import { openUrl } from '@tauri-apps/plugin-opener'
import ProjectChrome from '../components/ProjectChrome.vue'
import ReviewTranslationModal from '../components/ReviewTranslationModal.vue'
import Icon from '../components/Icon.vue'
import { listTasks, listProjects } from '../api/tasks'
import { getBacklogIssue, getBacklogProjectUsers, translateTexts, submitBacklogTranslation, checkClaudeCli } from '../api/backlog'
import { descriptionSource } from '../utils/translation'
import { formatDate, formatDateTime } from '../utils/datetime'
import type { Task, Project, BacklogIssueDetail, BacklogComment, BacklogUser, SubmitTranslationPayload } from '../types'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const taskId = computed(() => Number(route.params.id))
const task = ref<Task | null>(null)
const project = ref<Project | null>(null)
const detail = ref<BacklogIssueDetail | null>(null)
const comments = ref<BacklogComment[]>([])
const users = ref<BacklogUser[]>([])
const cliOk = ref<boolean | null>(null)
const translating = ref(false)
const translatingCommentId = ref<number | null>(null)
const showModal = ref(false)
const modalRef = ref<InstanceType<typeof ReviewTranslationModal> | null>(null)
const modalProps = ref<any>(null)
const toast = ref('')

const isBacklog = computed(() => task.value?.source === 'backlog')
const shownTitle = computed(() => detail.value?.summary ?? task.value?.title ?? '')
const shownDesc = computed(() => detail.value?.description ?? task.value?.description ?? '')
const shownId = computed(() => task.value?.external_id || '#' + (task.value?.id ?? ''))
const openTarget = computed<string | null>(() => detail.value?.url ?? task.value?.url ?? null)

function flash(m: string) {
  toast.value = m
  setTimeout(() => { if (toast.value === m) toast.value = '' }, 3000)
}
function isLockedErr(e: unknown) { return String(e).toLowerCase().includes('locked') }

function srcAbbr(source: string): string {
  if (source === 'github') return 'GH'
  if (source === 'backlog') return 'B'
  if (source === 'google') return 'C'
  return source.slice(0, 1).toUpperCase()
}
function sourceLabel(source: string): string {
  const key = `source.${source}`
  const label = t(key)
  return label === key ? source : label
}
function statusLabel(status: string): string {
  if (status === 'done') return t('project.doneStatus')
  if (status === 'archived') return t('project.statusClosed')
  return t('project.open')
}
// Maps a task status to a semantic badge tone class.
function statusTone(status: string): string {
  if (status === 'done') return 'ok'
  if (status === 'archived') return 'off'
  return 'sync'
}
function priorityLabel(p: string): string {
  const key = `priority.${p}`
  const label = t(key)
  return label === key ? p : label
}

// ----- Comment avatars: deterministic initials + tint from the author name -----
const AVATAR_TINTS = [
  ['var(--brand-weak)', 'var(--brand)'],
  ['var(--purple-weak)', 'var(--purple)'],
  ['var(--green-weak)', 'var(--green)'],
  ['var(--amber-weak)', 'var(--amber)'],
  ['var(--red-weak)', 'var(--red)'],
]
function initials(name: string | null | undefined): string {
  const n = (name || '').trim()
  if (!n) return '?'
  const parts = n.split(/\s+/).filter(Boolean)
  if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase()
  return n.slice(0, 2).toUpperCase()
}
function avatarStyle(name: string | null | undefined): Record<string, string> {
  const n = (name || '?')
  let h = 0
  for (let i = 0; i < n.length; i++) h = (h * 31 + n.charCodeAt(i)) >>> 0
  const [bg, fg] = AVATAR_TINTS[h % AVATAR_TINTS.length]
  return { background: bg, color: fg }
}

async function loadBacklog() {
  try {
    const p = await getBacklogIssue(taskId.value)
    detail.value = p.detail
    comments.value = p.comments
  } catch (e) {
    // Login required → go straight to the password screen.
    if (isLockedErr(e)) { router.push('/unlock') } else { flash(String(e)) }
  }
}

async function onTranslate() {
  if (!task.value || !detail.value || !shownDesc.value) return
  translating.value = true
  try {
    // Description button translates ONLY the description. Title and each comment
    // have their own flows; batching them here made a single call generate the
    // whole issue and dominated latency.
    // Translate only the source-language part; a bilingual description already
    // carries its translation below the "==" line. Fetch users in parallel.
    const [results, projectUsers] = await Promise.all([
      translateTexts([{ id: 'desc', text: descriptionSource(shownDesc.value) }]),
      getBacklogProjectUsers(taskId.value, detail.value.project_id),
    ])
    const map = new Map(results.map((r) => [r.id, r.translated]))
    users.value = projectUsers
    modalProps.value = {
      taskId: taskId.value,
      currentTitle: shownTitle.value,
      currentAssigneeId: detail.value.assignee_id,
      titleTranslation: null,
      descriptionTranslation: map.get('desc') ?? null,
      commentTranslations: [],
      users: users.value,
    }
    showModal.value = true
  } catch (e) {
    if (isLockedErr(e)) router.push('/unlock')
    else flash(String(e))
  } finally {
    translating.value = false
  }
}

async function onTranslateComment(c: BacklogComment) {
  if (!task.value || !detail.value || !c.content) return
  translatingCommentId.value = c.id
  try {
    const [results, projectUsers] = await Promise.all([
      translateTexts([{ id: 'c:' + c.id, text: c.content }]),
      getBacklogProjectUsers(taskId.value, detail.value.project_id),
    ])
    const map = new Map(results.map((r) => [r.id, r.translated]))
    users.value = projectUsers
    modalProps.value = {
      taskId: taskId.value,
      currentTitle: shownTitle.value,
      currentAssigneeId: detail.value.assignee_id,
      titleTranslation: null,
      descriptionTranslation: null,
      commentTranslations: map.has('c:' + c.id)
        ? [{ id: 'c:' + c.id, text: map.get('c:' + c.id)! }]
        : [],
      users: users.value,
    }
    showModal.value = true
  } catch (e) {
    if (isLockedErr(e)) router.push('/unlock')
    else flash(String(e))
  } finally {
    translatingCommentId.value = null
  }
}

async function onModalSubmit(payload: SubmitTranslationPayload) {
  try {
    await submitBacklogTranslation(payload)
    showModal.value = false
    flash(t('taskDetail.submitDone'))
    if (payload.new_title && task.value) task.value.title = payload.new_title
    await loadBacklog()
  } catch (e) {
    if (isLockedErr(e)) { router.push('/unlock'); return }
    modalRef.value?.fail(String(e))
  }
}

async function open(url: string) { await openUrl(url) }
function goProject() {
  if (project.value) router.push(`/project/${project.value.id}`)
  else router.push('/')
}

onMounted(async () => {
  const all = await listTasks({})
  task.value = all.find((x) => x.id === taskId.value) ?? null
  if (task.value?.project_id != null) {
    const ps = await listProjects()
    project.value = ps.find((p) => p.id === task.value!.project_id) ?? null
  }
  if (isBacklog.value) {
    checkClaudeCli().then((v) => (cliOk.value = v)).catch(() => (cliOk.value = false))
    await loadBacklog()
  }
})
</script>

<style scoped>
.main {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  min-width: 0;
}
.dtopbar {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 11px 24px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
  font-size: 12.5px;
  color: var(--text-3);
  flex-shrink: 0;
}
.crumb-link {
  color: var(--text-3);
  transition: color 140ms ease;
}
.crumb-link:hover {
  color: var(--brand);
}
.crumb-sep {
  color: var(--text-3);
  opacity: 0.65;
}
.crumb-cur {
  color: var(--text);
  font-weight: 600;
}
.content-grid {
  overflow-y: auto;
  padding: 24px;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 320px;
  gap: 22px;
  align-items: start;
  flex: 1;
  min-width: 0;
}

/* ---------- Hero header ---------- */
.hero {
  margin-bottom: 20px;
}
.hero-top {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 12px;
}
.src-chip {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--text-2);
}
.status-pill {
  gap: 6px;
}
.status-pill .dot.ok { background: var(--green); }
.status-pill .dot.sync { background: var(--brand); }
.status-pill .dot.off { background: var(--text-3); }
h1.title {
  font-size: 23px;
  font-weight: 700;
  letter-spacing: -0.4px;
  line-height: 1.32;
  color: var(--text);
}
.id-line {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
  color: var(--text-3);
  margin-top: 7px;
}
.id-dot { opacity: 0.6; }
.open-link {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  color: var(--brand);
  font-weight: 550;
  transition: filter 140ms ease;
}
.open-link:hover { filter: brightness(1.1); text-decoration: underline; }

/* ---------- Meta strip ---------- */
.meta-strip {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 16px;
}
.meta-item {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 9px;
  padding: 6px 11px;
  font-size: 12.5px;
}
.mi-ico { color: var(--text-3); }
.mi-ico.prio { color: var(--amber); }
.mi-ico.due { color: var(--red); }
.mi-k { color: var(--text-3); }
.mi-v { color: var(--text); font-weight: 600; }

.cli-note {
  margin-bottom: 18px;
  align-items: center;
}

/* ---------- Cards ---------- */
.card { margin-bottom: 18px; }
.card-h .ch-ico { color: var(--text-3); }
.count-pill {
  margin-left: auto;
  min-width: 20px;
  height: 20px;
  padding: 0 6px;
  border-radius: 20px;
  background: var(--gray-weak);
  color: var(--text-2);
  font-size: 11.5px;
  font-weight: 700;
  display: inline-grid;
  place-items: center;
}
.tr-btn { margin-left: auto; font-weight: 650; }
.tr-btn:not(.sm) {
  padding: 8px 16px;
  font-size: var(--fs-base);
  box-shadow: 0 1px 2px rgba(59, 111, 224, 0.25);
}
.desc {
  font-size: 13.5px;
  line-height: 1.65;
  color: var(--text);
  white-space: pre-wrap;
  max-width: 72ch;
}
.desc-empty { color: var(--text-3); }

/* ---------- Comments ---------- */
.cmt-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 20px 0;
  color: var(--text-3);
  font-size: 13px;
}
.cmt-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.cmt {
  display: flex;
  gap: 12px;
  padding: 14px 0;
  border-bottom: 1px solid var(--border);
}
.cmt:first-child { padding-top: 2px; }
.cmt:last-child { border-bottom: none; padding-bottom: 0; }
.avatar {
  width: 34px;
  height: 34px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-size: 12px;
  font-weight: 700;
  flex-shrink: 0;
}
.cmt-main { flex: 1; min-width: 0; }
.cmt-head {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 5px;
}
.cmt-author { font-size: 12.5px; font-weight: 650; color: var(--text); }
.cmt-time { font-size: 11.5px; color: var(--text-3); }
.cmt-tr {
  margin-left: auto;
  color: var(--brand);
  background: var(--brand-weak);
  border-color: transparent;
  font-weight: 600;
}
.cmt-tr:hover { background: var(--brand); color: #fff; border-color: var(--brand); }
.cmt-body {
  font-size: 13px;
  line-height: 1.6;
  color: var(--text);
  white-space: pre-wrap;
}

/* ---------- Sidebar ---------- */
.side-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  overflow: hidden;
  position: sticky;
  top: 0;
}
.side-h {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 12px 15px;
  border-bottom: 1px solid var(--border);
  font-size: 11.5px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.4px;
  color: var(--text-3);
}
.side-b { padding: 4px 15px 10px; }
.meta-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid var(--border);
  font-size: 12.5px;
}
.meta-row:last-child { border-bottom: none; }
.meta-row .k {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  color: var(--text-3);
  flex-shrink: 0;
}
.meta-row .k :deep(.icon) { color: var(--text-3); }
.meta-row .v {
  text-align: right;
  font-weight: 600;
  color: var(--text);
  overflow: hidden;
  text-overflow: ellipsis;
}

/* ---------- Empty / not found ---------- */
.empty-block {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 60px 0;
  color: var(--text-3);
  font-size: 14px;
}

/* ---------- Toast ---------- */
.toast {
  position: fixed;
  bottom: 20px;
  left: 50%;
  transform: translateX(-50%);
  display: inline-flex;
  align-items: center;
  gap: 8px;
  background: var(--text);
  color: var(--surface);
  padding: 10px 18px;
  border-radius: 10px;
  font-size: 13px;
  font-weight: 550;
  box-shadow: var(--shadow-lg);
  z-index: 50;
}
.toast :deep(.icon) { color: var(--green); }
.toast-enter-active,
.toast-leave-active { transition: opacity 180ms ease, transform 180ms ease; }
.toast-enter-from,
.toast-leave-to { opacity: 0; transform: translate(-50%, 10px); }

@media (max-width: 980px) {
  .content-grid { grid-template-columns: 1fr; }
  .side-card { position: static; }
}
</style>
