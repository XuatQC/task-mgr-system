<template>
  <ProjectChrome :project="project" active="tasks" @select="goProject" @add-task="goProject">
    <main class="main">
      <div class="dtopbar">
        <RouterLink :to="project ? `/project/${project.id}` : '/'">{{ t('project.tasks') }}</RouterLink>
        <span>›</span><span class="crumb-cur">{{ shownId }}</span>
        <div class="spacer"></div>
        <RouterLink class="btn" :to="project ? `/project/${project.id}` : '/'">{{ t('taskDetail.breadcrumbBack') }}</RouterLink>
      </div>

      <div class="content-grid">
        <!-- LEFT -->
        <div class="col-main">
          <div class="head-row">
            <span class="src-chip" :class="d.source">{{ srcAbbr(d.source) }} {{ sourceLabel(d.source) }}</span>
          </div>
          <h1 class="title">{{ d.title }}</h1>
          <div class="id-line">
            {{ d.external_id || ('#' + d.id) }}
            <template v-if="d.url"> · <a :href="d.url" @click.prevent="open(d.url!)">{{ t('taskDetail.openOn', { src: sourceLabel(d.source) }) }}</a></template>
          </div>

          <div class="badges">
            <span class="badge status"><span class="lbl">{{ t('taskDetail.statusLabel') }}</span> {{ statusLabel(d.status) }}</span>
            <span v-if="d.priority" class="badge prio"><span class="lbl">{{ t('taskDetail.priorityLabel') }}</span> {{ priorityLabel(d.priority) }}</span>
            <span v-if="d.due_date" class="badge due"><span class="lbl">{{ t('taskDetail.dueLabel') }}</span> {{ formatDate(d.due_date) }}</span>
            <span class="badge plain"><span class="lbl">{{ t('taskDetail.projectLabel') }}</span> {{ project?.name || '—' }}</span>
          </div>

          <!-- Description + translation tabs -->
          <div class="card">
            <div class="card-h">{{ t('taskDetail.descTitle') }} <span class="tag">{{ t('taskDetail.descTag') }}</span></div>
            <div class="card-b">
              <div class="lang-tabs">
                <span class="lang-tab" :class="{ on: lang === 'orig' }" @click="lang = 'orig'">原文</span>
                <span class="lang-tab" :class="{ on: lang === 'vi' }" @click="lang = 'vi'">VI</span>
                <span class="lang-tab" :class="{ on: lang === 'ja' }" @click="lang = 'ja'">JA</span>
              </div>
              <div class="desc">{{ d.description || '—' }}</div>
              <!-- TODO(backend): per-language translations come from the translation service (not implemented). Only the source description is real. -->
              <div class="tr-note">🌐 {{ t('taskDetail.trNote') }}</div>
            </div>
          </div>

          <!-- History (placeholder) -->
          <div class="card">
            <div class="card-h">{{ t('taskDetail.history') }} <span class="tag">{{ t('taskDetail.historyTag') }}</span></div>
            <div class="card-b">
              <!-- TODO(backend): needs a task_event append-only table; placeholder timeline from mock. -->
              <div class="tl">
                <div class="tl-item"><div class="tl-dot b">●</div><div class="tl-main"><div class="tt">Status: Open → In Progress</div><div class="m">Nguyen V. A · qua incremental sync</div></div></div>
                <div class="tl-item"><div class="tl-dot a">●</div><div class="tl-main"><div class="tt">Assignee → Nguyen V. A</div><div class="m">Tran T. B</div></div></div>
                <div class="tl-item"><div class="tl-dot">●</div><div class="tl-main"><div class="tt">Task created</div><div class="m">initial sync</div></div></div>
              </div>
            </div>
          </div>
        </div>

        <!-- RIGHT -->
        <div class="col-side">
          <div class="side-card">
            <div class="side-h">{{ t('taskDetail.taskSource') }}</div>
            <div class="side-b">
              <div class="meta-row"><span class="k">Source</span><span class="v">{{ sourceLabel(d.source) }}</span></div>
              <div class="meta-row"><span class="k">External ID</span><span class="v mono">{{ d.external_id || '—' }}</span></div>
              <div class="meta-row"><span class="k">{{ t('connectors.lastSync') }}</span><span class="v">{{ formatDate(d.source_updated) }}</span></div>
              <div class="meta-row"><span class="k">Updated</span><span class="v">{{ formatDate(d.updated_at) }}</span></div>
            </div>
            <button class="raw-btn">{{ t('taskDetail.viewRaw') }}</button>
          </div>

          <!-- TODO(backend): mapping trace + identity federation need raw-JSON storage + member federation (not implemented). -->
          <div class="side-card">
            <div class="side-h">{{ t('taskDetail.mappingTrace') }}</div>
            <div class="side-b">
              <div class="map-field">Status</div>
              <div class="map-row"><span class="map-raw">"{{ d.status }}"</span><span class="map-arrow">→</span><span class="map-canon">{{ statusLabel(d.status) }}</span></div>
              <div class="map-field">Priority</div>
              <div class="map-row"><span class="map-raw">{{ d.priority || 'null' }}</span><span class="map-arrow">→</span><span class="map-canon">{{ d.priority ? priorityLabel(d.priority) : '—' }}</span></div>
            </div>
            <div class="warn-note">⚠ <span><b>Complexity / Role</b> = UNDERIVABLE (Phase 4).</span></div>
          </div>

          <div class="side-card">
            <div class="side-h">{{ t('taskDetail.identity') }}</div>
            <div class="side-b">
              <div class="meta-row"><span class="k">{{ t('taskDetail.member') }}</span><span class="v">Nguyen V. A</span></div>
              <div class="meta-row"><span class="k">{{ t('taskDetail.match') }}</span><span class="v" style="color:var(--green)">{{ t('taskDetail.confirmed') }}</span></div>
            </div>
          </div>
        </div>
      </div>
    </main>
  </ProjectChrome>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import { openUrl } from '@tauri-apps/plugin-opener'
import ProjectChrome from '../components/ProjectChrome.vue'
import { listTasks, listProjects } from '../api/tasks'
import type { Task, Project } from '../types'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const taskId = computed(() => Number(route.params.id))
const task = ref<Task | null>(null)
const project = ref<Project | null>(null)
const lang = ref<'orig' | 'vi' | 'ja'>('orig')

// Fallback demo task so the layout still matches the mock when the id has no
// backing row (e.g. a synthetic id opened from a placeholder notification).
const DEMO: Task = {
  id: 318,
  source: 'github',
  external_id: 'saishunkan/core#318',
  project_id: null,
  title: 'Login screen crashes when refresh token expires mid-session',
  description:
    'When the refresh token expires mid-session, the login screen crashes instead of redirecting the user back to the sign-in page.',
  url: null,
  status: 'open',
  relation: 'assigned',
  priority: 'high',
  due_date: '2026-07-16',
  completed_at: null,
  source_updated: '2026-07-15T09:42:00Z',
  created_at: '2026-07-14T15:40:00Z',
  updated_at: '2026-07-15T09:42:00Z',
}

const d = computed<Task>(() => task.value ?? DEMO)
const shownId = computed(() => d.value.external_id || '#' + d.value.id)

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
function formatDate(v: string | null): string {
  return v ? new Date(v).toLocaleString() : '—'
}
async function open(url: string) {
  await openUrl(url)
}
function goProject() {
  if (project.value) router.push(`/project/${project.value.id}`)
  else router.push('/')
}

onMounted(async () => {
  try {
    const all = await listTasks({})
    task.value = all.find((x) => x.id === taskId.value) ?? null
    if (task.value?.project_id != null) {
      const projects = await listProjects()
      project.value = projects.find((p) => p.id === task.value!.project_id) ?? null
    }
  } catch {
    task.value = null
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
.desc {
  font-size: 13.5px;
  color: var(--text);
}
.lang-tabs {
  display: flex;
  gap: 6px;
  margin-bottom: 12px;
}
.lang-tab {
  font-size: 12px;
  font-weight: 600;
  padding: 5px 11px;
  border-radius: 7px;
  background: var(--gray-weak);
  color: var(--text-2);
  cursor: pointer;
}
.lang-tab.on {
  background: var(--purple-weak);
  color: var(--purple);
}
.tr-note {
  font-size: 11.5px;
  color: var(--text-3);
  margin-top: 10px;
}
.tl {
  padding-left: 6px;
}
.tl-item {
  display: flex;
  gap: 12px;
  padding-bottom: 16px;
  position: relative;
}
.tl-item:last-child {
  padding-bottom: 0;
}
.tl-item::before {
  content: "";
  position: absolute;
  left: 8px;
  top: 20px;
  bottom: -4px;
  width: 2px;
  background: var(--border);
}
.tl-item:last-child::before {
  display: none;
}
.tl-dot {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: var(--surface);
  border: 2px solid var(--border-strong);
  flex-shrink: 0;
  display: grid;
  place-items: center;
  font-size: 9px;
  z-index: 1;
}
.tl-dot.b {
  border-color: var(--brand);
  color: var(--brand);
}
.tl-dot.a {
  border-color: var(--amber);
  color: var(--amber);
}
.tl-main .tt {
  font-size: 13px;
  font-weight: 550;
}
.tl-main .m {
  font-size: 11.5px;
  color: var(--text-3);
  margin-top: 1px;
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
.map-row {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  gap: 8px;
  align-items: center;
  padding: 9px 0;
  border-bottom: 1px solid var(--border);
  font-size: 12px;
}
.map-row:last-child {
  border-bottom: none;
}
.map-raw {
  font-family: var(--mono);
  font-size: 11.5px;
  color: var(--text-2);
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: 5px;
  padding: 3px 7px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.map-arrow {
  color: var(--text-3);
}
.map-canon {
  font-weight: 600;
}
.map-field {
  font-size: 11px;
  color: var(--text-3);
  text-transform: uppercase;
  letter-spacing: 0.3px;
  font-weight: 600;
  margin-top: 8px;
}
.warn-note {
  display: flex;
  gap: 8px;
  font-size: 11.5px;
  color: var(--amber);
  background: var(--amber-weak);
  padding: 9px 11px;
  border-radius: 8px;
  margin: 10px 15px 14px;
}
.raw-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  width: calc(100% - 30px);
  margin: 0 15px 14px;
  justify-content: center;
  padding: 9px;
  border: 1px dashed var(--border-strong);
  border-radius: 8px;
  background: var(--surface-2);
  color: var(--text-2);
  font-size: 12px;
  font-weight: 550;
  cursor: pointer;
  font-family: inherit;
}
.raw-btn:hover {
  border-color: var(--brand);
  color: var(--brand);
}
@media (max-width: 980px) {
  .content-grid {
    grid-template-columns: 1fr;
  }
}
</style>
