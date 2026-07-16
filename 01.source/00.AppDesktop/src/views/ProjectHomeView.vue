<template>
  <ProjectChrome :project="project" :active="pane" :task-count="openCount" @select="pane = $event" @add-task="showTodo = true">
    <main class="main">
      <!-- HOME -->
      <section v-show="pane === 'home'">
        <div class="main-h"><h2>{{ t('project.recentUpdates') }}</h2><span class="rss">{{ t('project.recentTag') }}</span></div>
        <!-- TODO(backend): activity feed needs a task_event (append-only) table; using placeholder rows from the mock. -->
        <div class="day">{{ t('project.today') }}</div>
        <div class="feed">
          <div v-for="(f, i) in feedToday" :key="i" class="fi">
            <div class="fav" :style="{ background: f.color }">{{ f.who.slice(0, 2) }}</div>
            <div class="fmain">
              <div class="fl1"><b>{{ f.who }}</b> <span class="ev" :class="f.ev">{{ f.ev }}</span> {{ f.action }}</div>
              <span class="flink"><span class="sq github">G</span> {{ f.task }}</span>
            </div>
            <div class="fwhen">{{ f.when }}</div>
          </div>
        </div>
      </section>

      <!-- TASKS -->
      <section v-show="pane === 'tasks'">
        <div class="main-h"><h2>{{ t('project.tasks') }}</h2></div>
        <div class="filters">
          <span class="chip" :class="{ on: taskFilter === 'open' }" @click="taskFilter = 'open'">{{ t('project.statusOpen') }}</span>
          <span class="chip" :class="{ on: taskFilter === 'closed' }" @click="taskFilter = 'closed'">{{ t('project.statusClosed') }}</span>
          <span class="chip" :class="{ on: taskFilter === 'all' }" @click="taskFilter = 'all'">{{ t('project.statusAll') }}</span>
          <input class="search" v-model="search" :placeholder="t('project.searchTask')" />
        </div>
        <div class="list">
          <div class="lh">{{ t('project.openCount', { n: openCount }) }}</div>
          <div v-if="filteredTasks.length === 0" class="placeholder">{{ t('project.tasksEmpty') }}</div>
          <a
            v-for="task in filteredTasks"
            :key="task.id"
            class="ti"
            :href="task.url || undefined"
            @click.prevent="openTask(task)"
          >
            <span class="sqs" :class="task.source">{{ srcAbbr(task.source) }}</span>
            <span class="tt">{{ task.title }}</span>
            <span class="st" :class="statusClass(task.status)">{{ statusLabel(task.status) }}</span>
            <span class="due" :class="dueClass(task)">{{ dueLabel(task) }}</span>
            <span class="tid">{{ task.external_id || ('#' + task.id) }}</span>
          </a>
        </div>
      </section>

      <!-- REMINDERS -->
      <section v-show="pane === 'reminders'">
        <div class="main-h"><h2>{{ t('project.reminders') }}</h2></div>
        <div class="card" style="max-width:620px">
          <div class="card-h">⏰ {{ t('reminders.ruleConfig') }} <span style="margin-left:auto"><RouterLink to="/reminders" class="link">{{ t('reminders.title') }} →</RouterLink></span></div>
          <div class="card-b">
            <div class="mr"><span class="k">{{ t('reminders.near') }}</span><span class="v" style="color:var(--green)">{{ t('reminders.enabled') }}</span></div>
            <div class="mr"><span class="k">{{ t('reminders.over') }}</span><span class="v" style="color:var(--green)">{{ t('reminders.enabled') }}</span></div>
            <div class="mr"><span class="k">{{ t('reminders.noup') }}</span><span class="v" style="color:var(--green)">{{ t('reminders.enabled') }}</span></div>
            <div class="mr"><span class="k">{{ t('reminders.wait') }}</span><span class="v" style="color:var(--text-3)">{{ t('reminders.phase2') }}</span></div>
          </div>
        </div>
      </section>

      <!-- TRANSLATION -->
      <section v-show="pane === 'translation'">
        <div class="main-h"><h2>{{ t('project.translation') }}</h2></div>
        <div class="card" style="max-width:620px">
          <div class="card-h">🌐 {{ t('translation.title') }} <span style="margin-left:auto"><RouterLink to="/translation" class="link">{{ t('translation.title') }} →</RouterLink></span></div>
          <div class="card-b">
            <div class="mr"><span class="k">{{ t('translation.provider') }}</span><span class="v">Claude (no-train DPA)</span></div>
            <div class="mr"><span class="k">{{ t('translation.monthlyBudget') }}</span><span class="v">$8,40 / $20,00</span></div>
          </div>
        </div>
      </section>

      <!-- MEMBERS -->
      <section v-show="pane === 'members'">
        <div class="main-h"><h2>{{ t('project.members') }}</h2></div>
        <div class="card" style="max-width:560px"><div class="card-h">👥 {{ t('project.members') }}</div><div class="card-b">
          <div class="mr"><span class="k">Nguyen V. A</span><span class="v mono">gh:nguyenva · bl:nguyen.va</span></div>
          <div class="mr"><span class="k">Tran T. B</span><span class="v mono">gh:tranb · bl:tran.tb</span></div>
          <div class="mr"><span class="k">Le C</span><span class="v mono">gh:lec</span></div>
        </div></div>
      </section>

      <!-- SETTINGS -->
      <section v-show="pane === 'settings'">
        <div class="main-h"><h2>{{ t('project.settings') }}</h2></div>
        <div class="card" style="max-width:560px"><div class="card-h">⚙ {{ t('project.settings') }}</div><div class="card-b">
          <div class="mr"><span class="k">{{ t('todo.title') }}</span><span class="v">{{ project?.name }}</span></div>
          <div class="mr"><span class="k">Timezone</span><span class="v">Asia/Tokyo</span></div>
          <div class="mr"><span class="k">{{ t('connectors.colSource') }}</span><span class="v">{{ project?.source }}</span></div>
        </div></div>
      </section>

      <NewTodoModal v-if="showTodo" :projects="projects" @save="onSaveTodo" @close="showTodo = false" />
    </main>

    <template v-if="pane === 'home'" #right>
      <div class="wtitle">{{ t('project.statusWidget') }}</div>
      <div class="widget">
        <div class="closed-bar">
          <span :style="{ width: openPct + '%', background: '#e07a6e' }"></span>
          <span :style="{ width: donePct + '%', background: '#9ac43a' }"></span>
        </div>
        <div class="closed-lbl">{{ donePct }}% {{ t('project.closed') }}</div>
        <div class="stgrid">
          <div class="stcell"><span class="pill" style="background:#e07a6e">{{ t('project.open') }}</span><span class="num">{{ openCount }}</span></div>
          <div class="stcell"><span class="pill" style="background:#9ac43a">{{ t('project.doneStatus') }}</span><span class="num">{{ doneCount }}</span></div>
        </div>
      </div>

      <div class="wtitle">{{ t('project.syncWidget') }}</div>
      <div class="widget">
        <div class="sync-row"><span class="k">{{ t('connectors.colSource') }}</span><span class="v">{{ project?.source }}</span></div>
        <div class="sync-row"><span class="k">{{ t('connectors.mechanism') }}</span><span class="v">Polling 5'</span></div>
        <div class="sync-row"><span class="k">{{ t('connectors.lastSync') }}</span><span class="v">{{ lastSync }}</span></div>
      </div>

      <div class="wtitle">{{ t('project.attention') }}</div>
      <div class="widget">
        <div class="sync-row"><span class="k">{{ t('project.overdue') }}</span><span class="v" style="color:var(--red)">{{ overdueCount }}</span></div>
        <div class="sync-row"><span class="k">{{ t('project.dueToday') }}</span><span class="v" style="color:var(--amber)">{{ todayCount }}</span></div>
      </div>
    </template>
  </ProjectChrome>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import ProjectChrome from '../components/ProjectChrome.vue'
import NewTodoModal from '../components/NewTodoModal.vue'
import { listTasks, listProjects, createTodo } from '../api/tasks'
import { getSyncStatus } from '../api/sync'
import { formatDate, formatDateTime } from '../utils/datetime'
import type { Task, Project, NewTodo } from '../types'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const projectId = computed(() => Number(route.params.id))
const project = ref<Project | null>(null)
const projects = ref<Project[]>([])
const tasks = ref<Task[]>([])
const pane = ref('home')
const showTodo = ref(false)
const taskFilter = ref<'open' | 'closed' | 'all'>('open')
const search = ref('')
const lastSync = ref('—')

const feedToday = [
  { who: 'Nguyen V. A', color: '#7a5bf0', ev: 'status', action: 'Open → In Progress', task: '#318 Login screen crashes', when: '2h' },
  { who: 'Tran T. B', color: '#1f9d55', ev: 'status', action: '→ Review', task: '#331 Improve error handling', when: '3h' },
  { who: 'Nguyen V. A', color: '#7a5bf0', ev: 'created', action: 'created task', task: '#324 Add rate-limit backoff', when: '08:50' },
]

const openTasks = computed(() => tasks.value.filter((task) => task.status === 'open'))
const openCount = computed(() => openTasks.value.length)
const doneCount = computed(() => tasks.value.filter((task) => task.status === 'done').length)
const total = computed(() => tasks.value.length)
const donePct = computed(() => (total.value ? Math.round((doneCount.value / total.value) * 100) : 0))
const openPct = computed(() => 100 - donePct.value)

const now = new Date()
const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate())
const endToday = new Date(startToday.getTime() + 24 * 3600 * 1000)
const overdueCount = computed(() => openTasks.value.filter((task) => task.due_date && new Date(task.due_date) < startToday).length)
const todayCount = computed(() => openTasks.value.filter((task) => task.due_date && new Date(task.due_date) >= startToday && new Date(task.due_date) < endToday).length)

const filteredTasks = computed(() => {
  let list = tasks.value
  if (taskFilter.value === 'open') list = list.filter((task) => task.status === 'open')
  else if (taskFilter.value === 'closed') list = list.filter((task) => task.status !== 'open')
  const q = search.value.trim().toLowerCase()
  if (q) list = list.filter((task) => task.title.toLowerCase().includes(q))
  return list
})

function srcAbbr(source: string): string {
  if (source === 'github') return 'G'
  if (source === 'backlog') return 'B'
  if (source === 'google') return 'C'
  return source.slice(0, 1).toUpperCase()
}
function statusClass(status: string): string {
  return status === 'done' ? 'done' : status === 'archived' ? 'review' : 'open'
}
function statusLabel(status: string): string {
  if (status === 'done') return t('project.doneStatus')
  if (status === 'archived') return t('project.statusClosed')
  return t('project.open')
}
function dueLabel(task: Task): string {
  if (!task.due_date) return '—'
  const due = new Date(task.due_date)
  const diffDays = Math.round((due.getTime() - startToday.getTime()) / (24 * 3600 * 1000))
  if (diffDays < 0) return t('project.overdue')
  if (diffDays === 0) return t('project.today')
  return formatDate(task.due_date)
}
function dueClass(task: Task): string {
  if (!task.due_date) return 'mut'
  const due = new Date(task.due_date)
  if (due < startToday) return 'over'
  if (due < endToday) return 'soon'
  return 'mut'
}
async function openTask(task: Task) {
  router.push(`/task/${task.id}`)
}

async function onSaveTodo(todo: NewTodo) {
  await createTodo({ ...todo, project_id: todo.project_id ?? projectId.value })
  showTodo.value = false
  await loadData()
}

async function loadData() {
  const [projs, ts] = await Promise.all([
    listProjects(),
    listTasks({ project_id: projectId.value }),
  ])
  projects.value = projs
  project.value = projs.find((p) => p.id === projectId.value) ?? null
  tasks.value = ts
  try {
    const status = await getSyncStatus()
    const row = project.value ? status.find((s) => s.source === project.value!.source) : undefined
    lastSync.value = row?.last_synced_at ? formatDateTime(row.last_synced_at) : t('status.never')
  } catch {
    lastSync.value = t('status.never')
  }
}

onMounted(loadData)
watch(projectId, loadData)
</script>

<style scoped>
.main {
  overflow-y: auto;
  padding: 20px 24px 40px;
}
.main-h {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
}
.main-h h2 {
  font-size: 17px;
  font-weight: 700;
}
.main-h .rss {
  font-size: 12.5px;
  color: var(--text-3);
}
.link {
  font-size: 12px;
  font-weight: 600;
  color: var(--brand);
}
.day {
  font-size: 12.5px;
  font-weight: 700;
  color: var(--text-2);
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 9px 14px;
  margin: 16px 0 10px;
}
.feed {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  overflow: hidden;
}
.fi {
  display: flex;
  gap: 12px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border);
}
.fi:last-child {
  border-bottom: none;
}
.fav {
  width: 32px;
  height: 32px;
  border-radius: 50%;
  color: #fff;
  display: grid;
  place-items: center;
  font-size: 11px;
  font-weight: 700;
  flex-shrink: 0;
}
.fmain {
  flex: 1;
  min-width: 0;
}
.fl1 {
  font-size: 13px;
}
.ev {
  font-size: 10.5px;
  font-weight: 700;
  padding: 2px 8px;
  border-radius: 20px;
  text-transform: uppercase;
  letter-spacing: 0.3px;
  margin: 0 2px;
}
.ev.status {
  background: var(--brand-weak);
  color: var(--brand);
}
.ev.created {
  background: var(--green-weak);
  color: var(--green);
}
.flink {
  font-size: 13px;
  color: var(--brand);
  font-weight: 550;
  margin-top: 4px;
  display: inline-block;
}
.flink .sq {
  width: 16px;
  height: 16px;
  font-size: 9px;
  vertical-align: -3px;
}
.fwhen {
  font-size: 11.5px;
  color: var(--text-3);
  flex-shrink: 0;
  white-space: nowrap;
}
.filters {
  display: flex;
  gap: 8px;
  align-items: center;
  margin-bottom: 14px;
  flex-wrap: wrap;
}
.search {
  margin-left: auto;
  font-size: 12.5px;
  min-width: 180px;
}
.list {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  overflow: hidden;
  box-shadow: var(--shadow);
}
.lh {
  display: flex;
  align-items: center;
  padding: 10px 16px;
  background: var(--surface-2);
  border-bottom: 1px solid var(--border);
  font-size: 11px;
  font-weight: 600;
  color: var(--text-3);
  text-transform: uppercase;
  letter-spacing: 0.4px;
}
.ti {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border);
  cursor: pointer;
}
.ti:last-child {
  border-bottom: none;
}
.ti:hover {
  background: var(--surface-2);
}
.sqs {
  width: 22px;
  height: 22px;
  font-size: 11px;
}
.ti .tt {
  flex: 1;
  font-weight: 550;
  font-size: 13.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.ti .tid {
  font-family: var(--mono);
  font-size: 11px;
  color: var(--text-3);
  flex-shrink: 0;
  width: 70px;
  text-align: right;
}
.st {
  font-size: 11px;
  font-weight: 600;
  padding: 3px 9px;
  border-radius: 20px;
  flex-shrink: 0;
}
.st.open {
  background: var(--gray-weak);
  color: var(--text-2);
}
.st.review {
  background: var(--amber-weak);
  color: var(--amber);
}
.st.done {
  background: var(--green-weak);
  color: var(--green);
}
.due {
  font-size: 11.5px;
  font-weight: 600;
  flex-shrink: 0;
  width: 92px;
  text-align: right;
}
.due.soon {
  color: var(--amber);
}
.due.over {
  color: var(--red);
}
.due.mut {
  color: var(--text-3);
  font-weight: 400;
}
.placeholder {
  text-align: center;
  padding: 40px 20px;
  color: var(--text-3);
}
.card .mr {
  display: flex;
  justify-content: space-between;
  padding: 9px 0;
  border-bottom: 1px solid var(--border);
  font-size: 12.5px;
}
.card .mr:last-child {
  border-bottom: none;
}
.card .mr .k {
  color: var(--text-3);
}
.card .mr .v {
  font-weight: 600;
}
.wtitle {
  font-size: 12px;
  font-weight: 700;
  color: var(--text-2);
  text-transform: uppercase;
  letter-spacing: 0.4px;
  margin: 16px 2px 8px;
}
.wtitle:first-child {
  margin-top: 0;
}
.widget {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 14px;
  box-shadow: var(--shadow);
}
.closed-bar {
  height: 12px;
  border-radius: 20px;
  overflow: hidden;
  display: flex;
  margin-bottom: 6px;
}
.closed-bar > span {
  height: 100%;
}
.closed-lbl {
  font-size: 11px;
  color: var(--text-3);
  text-align: right;
  margin-bottom: 12px;
}
.stgrid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 9px;
}
.stcell {
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.stcell .pill {
  font-size: 10.5px;
  font-weight: 600;
  padding: 3px 9px;
  border-radius: 20px;
  align-self: flex-start;
  color: #fff;
}
.stcell .num {
  font-size: 18px;
  font-weight: 750;
}
.sync-row {
  display: flex;
  justify-content: space-between;
  padding: 7px 0;
  border-bottom: 1px solid var(--border);
  font-size: 12px;
}
.sync-row:last-child {
  border-bottom: none;
}
.sync-row .k {
  color: var(--text-3);
}
.sync-row .v {
  font-weight: 600;
}
</style>
