<template>
  <ProjectChrome :project="project" active="tasks" @select="goProject" @add-task="goProject">
    <main class="main">
      <div class="dtopbar">
        <RouterLink :to="project ? `/project/${project.id}` : '/'">{{ t('project.tasks') }}</RouterLink>
        <span>›</span><span class="crumb-cur">{{ shownId }}</span>
        <div class="spacer"></div>
        <RouterLink class="btn" :to="project ? `/project/${project.id}` : '/'">{{ t('taskDetail.breadcrumbBack') }}</RouterLink>
      </div>

      <div v-if="!task" class="content-grid">
        <div class="col-main"><p class="muted">{{ t('taskDetail.notFound') }}</p></div>
      </div>

      <div v-else class="content-grid">
        <!-- LEFT -->
        <div class="col-main">
          <div class="head-row">
            <span class="src-chip" :class="task.source">{{ srcAbbr(task.source) }} {{ sourceLabel(task.source) }}</span>
          </div>
          <h1 class="title">{{ shownTitle }}</h1>
          <div class="id-line">
            {{ shownId }}
            <template v-if="openTarget"> · <a href="#" @click.prevent="open(openTarget!)">{{ t('taskDetail.openOn', { src: sourceLabel(task.source) }) }}</a></template>
          </div>

          <div class="badges">
            <span class="badge status"><span class="lbl">{{ t('taskDetail.statusLabel') }}</span> {{ statusLabel(task.status) }}</span>
            <span v-if="task.priority" class="badge prio"><span class="lbl">{{ t('taskDetail.priorityLabel') }}</span> {{ priorityLabel(task.priority) }}</span>
            <span v-if="task.due_date" class="badge due"><span class="lbl">{{ t('taskDetail.dueLabel') }}</span> {{ formatDate(task.due_date) }}</span>
            <span class="badge plain"><span class="lbl">{{ t('taskDetail.projectLabel') }}</span> {{ project?.name || '—' }}</span>
          </div>

          <div v-if="isBacklog && cliOk === false" class="warn-note">⚠ <span>{{ t('taskDetail.cliMissing') }}</span></div>

          <!-- Description -->
          <div class="card">
            <div class="card-h">
              <span>{{ t('taskDetail.descTitle') }}</span>
              <button
                v-if="isBacklog"
                type="button"
                class="btn btn-primary tr-btn"
                :disabled="translating || cliOk === false"
                @click="onTranslate"
              >
                🌐 {{ translating ? t('taskDetail.translating') : t('taskDetail.translate') }}
              </button>
            </div>
            <div class="card-b">
              <div class="desc">{{ shownDesc || '—' }}</div>
            </div>
          </div>

          <!-- Comments (backlog only) -->
          <div v-if="isBacklog" class="card">
            <div class="card-h"><span>{{ t('taskDetail.comments') }}</span></div>
            <div class="card-b">
              <div v-if="comments.length === 0" class="muted">{{ t('taskDetail.noComments') }}</div>
              <div v-else class="cmt-list">
                <div v-for="c in comments" :key="c.id" class="cmt">
                  <div class="cmt-head">
                    <span class="cmt-author">{{ c.author || '—' }}</span>
                    <div class="cmt-head-right">
                      <span class="cmt-time">{{ formatDateTime(c.created) }}</span>
                      <button
                        v-if="c.content"
                        type="button"
                        class="btn btn-primary tr-btn"
                        :disabled="translatingCommentId !== null || cliOk === false"
                        @click="onTranslateComment(c)"
                      >
                        🌐 {{ translatingCommentId === c.id ? t('taskDetail.translating') : t('taskDetail.translate') }}
                      </button>
                    </div>
                  </div>
                  <div class="cmt-body">{{ c.content || '—' }}</div>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- RIGHT -->
        <div class="col-side">
          <div class="side-card">
            <div class="side-h">{{ t('taskDetail.taskSource') }}</div>
            <div class="side-b">
              <div class="meta-row"><span class="k">Source</span><span class="v">{{ sourceLabel(task.source) }}</span></div>
              <div class="meta-row"><span class="k">External ID</span><span class="v mono">{{ task.external_id || '—' }}</span></div>
              <div class="meta-row"><span class="k">{{ t('connectors.lastSync') }}</span><span class="v">{{ formatDateTime(task.source_updated) }}</span></div>
              <div class="meta-row"><span class="k">Updated</span><span class="v">{{ formatDateTime(task.updated_at) }}</span></div>
            </div>
          </div>
        </div>
      </div>

      <div v-if="toast" class="toast">{{ toast }}</div>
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
function priorityLabel(p: string): string {
  const key = `priority.${p}`
  const label = t(key)
  return label === key ? p : label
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
  gap: 8px;
  padding: 12px 24px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
  font-size: 12.5px;
  color: var(--text-3);
  flex-shrink: 0;
}
.dtopbar a {
  color: var(--text-3);
}
.dtopbar a:hover {
  color: var(--brand);
}
.crumb-cur {
  color: var(--text);
  font-weight: 600;
}
.content-grid {
  overflow-y: auto;
  padding: 24px;
  display: grid;
  grid-template-columns: 1fr 340px;
  gap: 22px;
  align-items: start;
  flex: 1;
  min-width: 0;
}
.head-row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  margin-bottom: 14px;
}
.src-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  font-weight: 600;
  padding: 4px 10px;
  border-radius: 7px;
  flex-shrink: 0;
}
.src-chip.github {
  background: #1a1f27;
  color: #fff;
}
.src-chip.backlog {
  background: #e8f4ff;
  color: #1b8ae0;
}
h1.title {
  font-size: 22px;
  font-weight: 700;
  letter-spacing: -0.4px;
  line-height: 1.3;
}
.id-line {
  font-family: var(--mono);
  font-size: 12.5px;
  color: var(--text-3);
  margin-top: 4px;
}
.id-line a {
  color: var(--brand);
}
.badges {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  margin: 14px 0 22px;
}
.badges .badge {
  padding: 5px 11px;
}
.badges .lbl {
  color: var(--text-3);
  font-weight: 500;
}
.badge.status {
  background: var(--brand-weak);
  color: var(--brand);
}
.badge.prio {
  background: var(--amber-weak);
  color: var(--amber);
}
.badge.due {
  background: var(--red-weak);
  color: var(--red);
}
.badge.plain {
  background: var(--gray-weak);
  color: var(--text-2);
}
.card {
  margin-bottom: 18px;
}
.card-h {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.tr-btn {
  font-size: 12px;
  padding: 5px 12px;
}
.desc {
  font-size: 13.5px;
  color: var(--text);
  white-space: pre-wrap;
}
.muted {
  font-size: 13px;
  color: var(--text-3);
}
.cmt-list {
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.cmt {
  border-bottom: 1px solid var(--border);
  padding-bottom: 12px;
}
.cmt:last-child {
  border-bottom: none;
  padding-bottom: 0;
}
.cmt-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 4px;
}
.cmt-head-right {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-shrink: 0;
}
.cmt-author {
  font-size: 12.5px;
  font-weight: 600;
}
.cmt-time {
  font-size: 11.5px;
  color: var(--text-3);
}
.cmt-body {
  font-size: 13px;
  color: var(--text);
  white-space: pre-wrap;
}
.side-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  margin-bottom: 16px;
}
.side-h {
  padding: 12px 15px;
  border-bottom: 1px solid var(--border);
  font-size: 12px;
  font-weight: 650;
  text-transform: uppercase;
  letter-spacing: 0.4px;
  color: var(--text-3);
}
.side-b {
  padding: 6px 15px 12px;
}
.meta-row {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 9px 0;
  border-bottom: 1px solid var(--border);
  font-size: 12.5px;
}
.meta-row:last-child {
  border-bottom: none;
}
.meta-row .k {
  color: var(--text-3);
  flex-shrink: 0;
}
.meta-row .v {
  text-align: right;
  font-weight: 550;
}
.warn-note {
  display: flex;
  gap: 8px;
  font-size: 12px;
  color: var(--amber);
  background: var(--amber-weak);
  padding: 9px 11px;
  border-radius: 8px;
  margin-bottom: 16px;
}
.warn-note a {
  color: var(--brand);
  font-weight: 600;
}
.toast {
  position: fixed;
  bottom: 20px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--text);
  color: var(--surface);
  padding: 10px 18px;
  border-radius: 8px;
  font-size: 13px;
  box-shadow: var(--shadow-lg);
  z-index: 50;
}
@media (max-width: 980px) {
  .content-grid {
    grid-template-columns: 1fr;
  }
}
</style>
