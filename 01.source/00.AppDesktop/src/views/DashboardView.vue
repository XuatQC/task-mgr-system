<template>
  <AppShell>
    <header class="topbar">
      <div>
        <h1>{{ t('dashboard.title') }}</h1>
        <div class="meta">{{ t('dashboard.subtitle') }}</div>
      </div>
      <div class="spacer"></div>
      <RouterLink class="btn" to="/connectors">🔄 {{ t('dashboard.syncNow') }}</RouterLink>
    </header>

    <div class="content">
      <!-- Summary strip -->
      <div class="summary">
        <div class="s"><div class="k">{{ t('dashboard.summaryProjects') }}</div><div class="v">{{ projects.length }}</div></div>
        <div class="sep"></div>
        <div class="s"><div class="k">{{ t('dashboard.summaryOpen') }}</div><div class="v">{{ totalOpen }}</div></div>
        <div class="sep"></div>
        <div class="s"><div class="k">{{ t('dashboard.summaryOverdue') }}</div><div class="v" :class="{ red: totalOverdue > 0 }">{{ totalOverdue }}</div></div>
        <div class="sep"></div>
        <div class="s"><div class="k">{{ t('dashboard.summarySources') }}</div><div class="v">{{ sourceCount }}</div></div>
      </div>

      <div class="sec-h">
        <h2>{{ t('dashboard.projectsHeading') }}</h2><span class="n">· {{ projects.length }}</span>
        <input class="search" v-model="search" :placeholder="t('dashboard.searchProjects')" />
      </div>

      <div v-if="filteredProjects.length === 0" class="empty">{{ t('dashboard.empty') }}</div>

      <div v-else class="pgrid">
        <RouterLink
          v-for="p in filteredProjects"
          :key="p.id"
          class="pcard"
          :to="`/project/${p.id}`"
        >
          <div class="pc-head">
            <div class="pkey" :style="{ background: gradientFor(p) }">{{ initials(p.name) }}</div>
            <div style="flex:1">
              <div class="pc-title">{{ p.name }}</div>
              <div class="pc-sub">
                {{ sourceLabel(p.source) }} ·
                <span class="srcs"><span class="sq" :class="p.source">{{ srcAbbr(p.source) }}</span></span>
                {{ p.external_key }}
              </div>
            </div>
          </div>
          <div class="pc-stats">
            <div class="pstat"><div class="n">{{ stats[p.id]?.total ?? 0 }}</div><div class="l">{{ t('dashboard.total') }}</div></div>
            <div class="pstat"><div class="n" :class="{ red: (stats[p.id]?.overdue ?? 0) > 0 }">{{ stats[p.id]?.overdue ?? 0 }}</div><div class="l">{{ t('dashboard.overdue') }}</div></div>
            <div class="pstat"><div class="n" :class="{ amber: (stats[p.id]?.today ?? 0) > 0 }">{{ stats[p.id]?.today ?? 0 }}</div><div class="l">{{ t('dashboard.today') }}</div></div>
            <div class="pstat"><div class="n" :class="{ green: (stats[p.id]?.done7d ?? 0) > 0 }">{{ stats[p.id]?.done7d ?? 0 }}</div><div class="l">{{ t('dashboard.done7d') }}</div></div>
          </div>
          <div class="pc-prog">
            <div class="pl"><span>{{ t('dashboard.progress') }}</span><span>{{ progressPct(p.id) }}%</span></div>
            <div class="pbar"><i :style="{ width: progressPct(p.id) + '%' }"></i></div>
          </div>
          <div class="last-sync"><span class="dot" style="background:var(--green)"></span> {{ t('dashboard.syncedAgo') }} · {{ syncedLabel(p.source) }}</div>
        </RouterLink>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { listTasks, listProjects } from '../api/tasks'
import { getSyncStatus, type SyncStatus } from '../api/sync'
import { formatDateTime } from '../utils/datetime'
import type { Task, Project } from '../types'

const { t } = useI18n()

const projects = ref<Project[]>([])
const tasks = ref<Task[]>([])
const syncStatus = ref<SyncStatus[]>([])
const search = ref('')

interface ProjStats {
  total: number
  open: number
  done: number
  overdue: number
  today: number
  done7d: number
}

const GRADIENTS = [
  'linear-gradient(135deg,#3b6fe0,#7a5bf0)',
  'linear-gradient(135deg,#1f9d55,#3b6fe0)',
  'linear-gradient(135deg,#c47f16,#d0392b)',
  'linear-gradient(135deg,#7a5bf0,#d0392b)',
  'linear-gradient(135deg,#1b8ae0,#1f9d55)',
]

function gradientFor(p: Project): string {
  return GRADIENTS[p.id % GRADIENTS.length]
}
function initials(name: string): string {
  const clean = (name || '?').trim()
  return clean.slice(0, 2).toUpperCase()
}
function srcAbbr(source: string): string {
  if (source === 'github') return 'G'
  if (source === 'backlog') return 'B'
  if (source === 'google') return 'C'
  return source.slice(0, 1).toUpperCase()
}
function sourceLabel(source: string): string {
  const key = `source.${source}`
  const label = t(key)
  return label === key ? source : label
}

const stats = computed<Record<number, ProjStats>>(() => {
  const now = new Date()
  const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate())
  const endToday = new Date(startToday.getTime() + 24 * 3600 * 1000)
  const weekAgo = new Date(now.getTime() - 7 * 24 * 3600 * 1000)
  const map: Record<number, ProjStats> = {}
  for (const p of projects.value) {
    map[p.id] = { total: 0, open: 0, done: 0, overdue: 0, today: 0, done7d: 0 }
  }
  for (const task of tasks.value) {
    if (task.project_id == null || !map[task.project_id]) continue
    const s = map[task.project_id]
    s.total++
    if (task.status === 'open') {
      s.open++
      if (task.due_date) {
        const due = new Date(task.due_date)
        if (due < startToday) s.overdue++
        else if (due >= startToday && due < endToday) s.today++
      }
    }
    if (task.status === 'done') {
      s.done++
      if (task.completed_at && new Date(task.completed_at) >= weekAgo) s.done7d++
    }
  }
  return map
})

const totalOpen = computed(() => Object.values(stats.value).reduce((a, s) => a + s.open, 0))
const totalOverdue = computed(() => Object.values(stats.value).reduce((a, s) => a + s.overdue, 0))
const sourceCount = computed(() => new Set(projects.value.map((p) => p.source)).size)

const filteredProjects = computed(() => {
  const q = search.value.trim().toLowerCase()
  if (!q) return projects.value
  return projects.value.filter(
    (p) => p.name.toLowerCase().includes(q) || p.external_key.toLowerCase().includes(q),
  )
})

function progressPct(id: number): number {
  const s = stats.value[id]
  if (!s || s.total === 0) return 0
  return Math.round((s.done / s.total) * 100)
}
function syncedLabel(source: string): string {
  const row = syncStatus.value.find((s) => s.source === source)
  if (!row || !row.last_synced_at) return t('status.never')
  return formatDateTime(row.last_synced_at)
}

onMounted(async () => {
  const [ps, ts] = await Promise.all([listProjects(), listTasks({})])
  projects.value = ps
  tasks.value = ts
  try {
    syncStatus.value = await getSyncStatus()
  } catch {
    syncStatus.value = []
  }
})
</script>

<style scoped>
.summary {
  display: flex;
  gap: 26px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 14px 20px;
  margin-bottom: 20px;
  box-shadow: var(--shadow);
}
.summary .s .k {
  font-size: 11.5px;
  color: var(--text-3);
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.4px;
}
.summary .s .v {
  font-size: 22px;
  font-weight: 750;
  margin-top: 2px;
  letter-spacing: -0.4px;
}
.summary .s .v.red {
  color: var(--red);
}
.summary .sep {
  width: 1px;
  background: var(--border);
}
.sec-h {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 12px;
}
.sec-h h2 {
  font-size: 14px;
  font-weight: 650;
}
.sec-h .n {
  font-size: 12px;
  color: var(--text-3);
  font-weight: 600;
}
.search {
  margin-left: auto;
  font-size: 12.5px;
  min-width: 200px;
}
.empty {
  text-align: center;
  padding: 48px 20px;
  color: var(--text-3);
}
.pgrid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 14px;
}
.pcard {
  display: block;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  overflow: hidden;
  transition: 0.12s;
}
.pcard:hover {
  border-color: var(--brand);
  transform: translateY(-1px);
}
.pc-head {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 16px 12px;
}
.pkey {
  width: 42px;
  height: 42px;
  border-radius: 10px;
  display: grid;
  place-items: center;
  font-weight: 750;
  font-size: 15px;
  color: #fff;
  flex-shrink: 0;
  letter-spacing: -0.3px;
}
.pc-title {
  font-weight: 650;
  font-size: 15px;
}
.pc-sub {
  font-size: 11.5px;
  color: var(--text-3);
  margin-top: 2px;
  display: flex;
  align-items: center;
  gap: 6px;
}
.srcs {
  display: flex;
  gap: 4px;
}
.pc-sub .sq {
  width: 17px;
  height: 17px;
  font-size: 9px;
}
.pc-stats {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  border-top: 1px solid var(--border);
}
.pstat {
  padding: 12px 8px;
  text-align: center;
  border-right: 1px solid var(--border);
}
.pstat:last-child {
  border-right: none;
}
.pstat .n {
  font-size: 18px;
  font-weight: 700;
}
.pstat .l {
  font-size: 10.5px;
  color: var(--text-3);
  margin-top: 1px;
}
.pstat .n.red {
  color: var(--red);
}
.pstat .n.amber {
  color: var(--amber);
}
.pstat .n.green {
  color: var(--green);
}
.pc-prog {
  padding: 0 16px 14px;
}
.pbar {
  height: 6px;
  background: var(--gray-weak);
  border-radius: 20px;
  overflow: hidden;
  margin-top: 2px;
}
.pbar > i {
  display: block;
  height: 100%;
  background: var(--green);
  border-radius: 20px;
}
.pc-prog .pl {
  display: flex;
  justify-content: space-between;
  font-size: 11px;
  color: var(--text-3);
  padding: 8px 0 3px;
}
.last-sync {
  padding: 8px 16px;
  border-top: 1px solid var(--border);
  background: var(--surface-2);
  font-size: 11px;
  color: var(--text-3);
  display: flex;
  align-items: center;
  gap: 6px;
}
</style>
