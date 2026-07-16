<template>
  <AppShell>
    <header class="topbar">
      <div>
        <h1>{{ t('connectors.title') }}</h1>
        <div class="meta">{{ t('connectors.syncedAll') }}: <b>{{ lastSyncedAllLabel }}</b> · {{ t('connectors.polling') }} {{ pollMinutes }}'</div>
      </div>
      <div class="spacer"></div>
      <RouterLink class="btn" to="/connectors/add">＋ {{ t('connectors.addConnector') }}</RouterLink>
      <button class="btn primary" :disabled="syncing" @click="onSyncAll">🔄 {{ t('connectors.syncAll') }}</button>
    </header>

    <div class="content">
      <!-- Summary -->
      <div class="summary">
        <div class="stat"><div class="label">{{ t('connectors.sumTotalTasks') }}</div><div class="value">{{ totalTasks }}</div></div>
        <div class="stat"><div class="label">{{ t('connectors.sumActiveSources') }}</div><div class="value">{{ activeSources }} <small>/ {{ realSources.length }}</small></div></div>
        <div class="stat"><div class="label">{{ t('connectors.sumSyncsToday') }}</div><div class="value">{{ syncsToday }} <small>{{ t('connectors.times') }}</small></div></div>
        <div class="stat"><div class="label">{{ t('connectors.sumDlq') }}</div><div class="value" style="color:var(--red)">{{ dlq.length }}</div></div>
      </div>

      <!-- Tabs -->
      <div class="tabs">
        <div class="tab" :class="{ active: tab === 'connectors' }" @click="tab = 'connectors'">{{ t('connectors.tabConnectors') }}</div>
        <div class="tab" :class="{ active: tab === 'history' }" @click="tab = 'history'">{{ t('connectors.tabHistory') }} <span class="count">({{ history.length }})</span></div>
        <div class="tab" :class="{ active: tab === 'dlq' }" @click="tab = 'dlq'">{{ t('connectors.tabDlq') }} <span class="count">({{ dlq.length }})</span></div>
      </div>

      <!-- Connectors -->
      <section v-show="tab === 'connectors'">
        <div class="cards">
          <div v-for="src in realSources" :key="src" class="card">
            <div class="card-head">
              <div class="src-ic" :class="src">{{ srcAbbr(src) }}</div>
              <div style="flex:1">
                <div class="card-title">{{ sourceLabel(src) }}</div>
                <div class="card-sub">{{ cardSub(src) }}</div>
              </div>
              <span class="badge" :class="badgeClass(src)"><span class="dot" :style="{ background: badgeDot(src) }"></span> {{ badgeLabel(src) }}</span>
            </div>
            <div class="card-body">
              <div class="kv">
                <div><div class="k">{{ t('connectors.lastSync') }}</div><div class="v">{{ lastSyncLabel(src) }}</div></div>
                <div><div class="k">{{ t('connectors.syncedTasks') }}</div><div class="v">{{ taskCount(src) }}</div></div>
                <div><div class="k">{{ t('connectors.mechanism') }}</div><div class="v">Polling · {{ pollMinutes }}'</div></div>
                <div><div class="k">{{ t('connectors.watermark') }}</div><div class="v mono">{{ watermarkLabel(src) }}</div></div>
              </div>
            </div>
            <div class="card-foot">
              <button class="btn sm primary" :disabled="syncing" @click="onSyncAll">🔄 {{ t('connectors.syncNow') }}</button>
              <button class="btn sm" @click="openConfig(src)">{{ t('connectors.configure') }}</button>
              <div class="spacer"></div>
              <button class="btn sm ghost" @click="togglePause(src)">{{ t('connectors.pause') }}</button>
            </div>
          </div>

          <!-- Notion (placeholder / out of MVP scope) -->
          <div class="card" style="opacity:.85">
            <div class="card-head">
              <div class="src-ic notion">N</div>
              <div style="flex:1">
                <div class="card-title">{{ t('source.notion') }}</div>
                <div class="card-sub">{{ t('wizard.notionSoon') }}</div>
              </div>
              <span class="badge off">{{ t('connectors.notEnabled') }}</span>
            </div>
            <div class="card-foot">
              <button class="btn sm" disabled style="opacity:.6">{{ t('connectors.activate') }}</button>
            </div>
          </div>
        </div>
      </section>

      <!-- History (placeholder) -->
      <section v-show="tab === 'history'">
        <div v-if="history.length === 0" class="empty">{{ t('connectors.emptyHistory') }}</div>
        <div v-else class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>{{ t('connectors.colTime') }}</th><th>{{ t('connectors.colSource') }}</th><th>{{ t('connectors.colType') }}</th>
                <th>{{ t('connectors.colCreated') }}</th><th>{{ t('connectors.colUpdated') }}</th><th>{{ t('connectors.colSkipped') }}</th>
                <th>{{ t('connectors.colDuration') }}</th><th>{{ t('connectors.colResult') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(h, i) in history" :key="i">
                <td>{{ h.time }}</td>
                <td><span class="src-pill"><span class="sq" :class="h.source">{{ srcAbbr(h.source) }}</span> {{ sourceLabel(h.source) }}</span></td>
                <td><span class="type-tag" :class="{ initial: h.type === 'initial' }">{{ h.type }}</span></td>
                <td class="num-good">+{{ h.created }}</td><td>{{ h.updated }}</td><td class="num-mut">{{ h.skipped }}</td>
                <td>{{ h.duration }}</td>
                <td><span class="badge" :class="h.resultClass">{{ h.result }}</span></td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <!-- DLQ (placeholder) -->
      <section v-show="tab === 'dlq'">
        <div v-if="dlq.length === 0" class="empty"><div class="big">🎉</div>{{ t('connectors.emptyDlq') }}</div>
        <div v-else class="table-wrap">
          <div v-for="(d, i) in dlq" :key="i" class="dlq-item">
            <div class="dlq-ic">!</div>
            <div class="dlq-main">
              <div><b>{{ sourceLabel(d.source) }}</b> · <span class="mono">{{ d.ref }}</span> <span class="type-tag" style="margin-left:6px">{{ d.stage }}</span></div>
              <div style="font-size:12px;color:var(--text-2);margin-top:2px">{{ d.when }} · {{ t('connectors.dlqTried') }} {{ d.tries }}</div>
              <div class="dlq-err">{{ d.error }}</div>
            </div>
            <div style="display:flex;gap:6px;flex-shrink:0">
              <button class="btn sm">{{ t('connectors.dlqRetry') }}</button>
              <button class="btn sm ghost">{{ t('connectors.dlqViewRaw') }}</button>
            </div>
          </div>
        </div>
      </section>
    </div>

    <!-- Config modal -->
    <div v-if="configModal" class="overlay" @click.self="configModal = null">
      <div class="modal">
        <div class="modal-head">
          <div class="src-ic" :class="configModal" style="width:32px;height:32px;font-size:15px">{{ srcAbbr(configModal) }}</div>
          <h3>{{ t('connectors.cfgTitle') }} — {{ sourceLabel(configModal) }}</h3>
        </div>
        <div class="modal-body">
          <div class="switch-row">
            <div><div style="font-weight:600;font-size:13px">{{ t('connectors.cfgEnable') }}</div><div style="font-size:11.5px;color:var(--text-3)">{{ t('connectors.cfgEnableDesc') }}</div></div>
            <button type="button" class="switch" :class="{ off: !cfgEnabled }" @click="cfgEnabled = !cfgEnabled"></button>
          </div>
          <div class="field">
            <label>{{ t('connectors.cfgCredential') }}</label>
            <div class="secret-ref"><span>🔐</span> keychain://{{ configModal }}/secret <span style="margin-left:auto" :style="{ color: hasSecret(configModal) ? 'var(--green)' : 'var(--text-3)' }">{{ hasSecret(configModal) ? t('connectors.cfgSaved') : '—' }}</span></div>
          </div>
          <div class="row2">
            <div class="field"><label>{{ t('connectors.cfgSpace') }}</label><input class="input" v-model="cfgSpace" /></div>
            <div class="field"><label>{{ t('connectors.cfgPolling') }}</label><input class="input" v-model="cfgPoll" /></div>
          </div>
          <div class="field">
            <label>{{ t('connectors.cfgProjects') }}</label>
            <input class="input" v-model="cfgProjects" />
            <div class="hint">{{ t('connectors.cfgProjectsHint') }}</div>
          </div>
        </div>
        <div class="modal-foot">
          <button class="btn" @click="configModal = null">{{ t('connectors.cancel') }}</button>
          <button class="btn primary" @click="saveConfig">{{ t('connectors.save') }}</button>
        </div>
      </div>
    </div>

    <div class="toast" :class="{ show: toast }">{{ toast }}</div>
  </AppShell>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink, useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { useSourcesStore, SOURCES, type SourceId } from '../stores/sources'
import { syncNow } from '../api/sync'
import { listTasks } from '../api/tasks'
import type { Task } from '../types'

const { t } = useI18n()
const router = useRouter()
const sources = useSourcesStore()

const tab = ref<'connectors' | 'history' | 'dlq'>('connectors')
const syncing = ref(false)
const tasks = ref<Task[]>([])
const toast = ref('')
const pollMinutes = 5

const realSources = SOURCES

// --- placeholder sync history + DLQ (backend not implemented) ---
// TODO(backend): There is no sync_history / DLQ table or command yet. The
// sync engine (sync/mod.rs) records only last_synced_at + last_error per
// source. Add a sync_runs table + a dead-letter queue and a
// get_sync_history_cmd / list_dlq_cmd, then replace these arrays.
const history = ref<
  { time: string; source: SourceId; type: string; created: number; updated: number; skipped: number; duration: string; result: string; resultClass: string }[]
>([])
const dlq = ref<{ source: SourceId; ref: string; stage: string; when: string; tries: number; error: string }[]>([])

const syncsToday = computed(() => history.value.length)
const totalTasks = computed(() => tasks.value.length)
const activeSources = computed(() => realSources.filter((s) => sources.statusFor(s)?.enabled).length)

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
function taskCount(source: string): number {
  return tasks.value.filter((task) => task.source === source).length
}
function hasSecret(source: string): boolean {
  return sources.hasSecret[source] ?? false
}
function cardSub(source: SourceId): string {
  const cfg = sources.configs[source] || {}
  const space = (cfg.space || cfg.spaceUrl || cfg.org || '') as string
  return space ? String(space) : '—'
}
function lastSyncLabel(source: string): string {
  const row = sources.statusFor(source)
  if (!row?.last_synced_at) return t('status.never')
  return new Date(row.last_synced_at).toLocaleString()
}
function watermarkLabel(source: string): string {
  const row = sources.statusFor(source)
  return row?.last_synced_at ? new Date(row.last_synced_at).toISOString().slice(0, 16) + 'Z' : '—'
}
const lastSyncedAllLabel = computed(() => {
  const times = sources.status.map((s) => s.last_synced_at).filter(Boolean) as string[]
  if (times.length === 0) return t('status.never')
  const sorted = times.sort()
  const latest = sorted[sorted.length - 1]
  return new Date(latest).toLocaleString()
})

function badgeClass(source: string): string {
  const row = sources.statusFor(source)
  if (!row?.enabled) return 'off'
  if (row.last_error) return 'err'
  return 'ok'
}
function badgeLabel(source: string): string {
  const row = sources.statusFor(source)
  if (!row?.enabled) return t('connectors.notEnabled')
  if (row.last_error) return t('status.error')
  return t('connectors.connected')
}
function badgeDot(source: string): string {
  const cls = badgeClass(source)
  return cls === 'ok' ? 'var(--green)' : cls === 'err' ? 'var(--red)' : 'var(--text-3)'
}

// --- config modal ---
const configModal = ref<SourceId | null>(null)
const cfgEnabled = ref(true)
const cfgSpace = ref('')
const cfgPoll = ref('5')
const cfgProjects = ref('')

function openConfig(source: SourceId) {
  configModal.value = source
  const cfg = sources.configs[source] || {}
  cfgEnabled.value = sources.statusFor(source)?.enabled ?? true
  cfgSpace.value = String(cfg.space || cfg.spaceUrl || cfg.org || '')
  cfgPoll.value = String(cfg.pollMinutes || pollMinutes)
  cfgProjects.value = String(cfg.projects || '')
}

async function saveConfig() {
  const source = configModal.value
  if (!source) return
  const cfg = { ...(sources.configs[source] || {}), space: cfgSpace.value, pollMinutes: Number(cfgPoll.value) || pollMinutes, projects: cfgProjects.value }
  try {
    await sources.save({ source, enabled: cfgEnabled.value, config_json: JSON.stringify(cfg) })
    showToast(t('connectors.savedToast'))
    configModal.value = null
  } catch (e) {
    if (String(e).toLowerCase().includes('locked')) router.push('/unlock')
  }
}

async function togglePause(source: SourceId) {
  const cfg = sources.configs[source] || {}
  const enabled = !(sources.statusFor(source)?.enabled ?? true)
  try {
    await sources.save({ source, enabled, config_json: JSON.stringify(cfg) })
  } catch (e) {
    if (String(e).toLowerCase().includes('locked')) router.push('/unlock')
  }
}

async function onSyncAll() {
  syncing.value = true
  try {
    await syncNow()
    await sources.loadStatus()
    tasks.value = await listTasks({})
  } catch (e) {
    if (String(e).toLowerCase().includes('locked')) router.push('/unlock')
  } finally {
    syncing.value = false
  }
}

let toastTimer: ReturnType<typeof setTimeout> | undefined
function showToast(msg: string) {
  toast.value = msg
  clearTimeout(toastTimer)
  toastTimer = setTimeout(() => (toast.value = ''), 2200)
}

onMounted(async () => {
  await sources.load()
  try {
    tasks.value = await listTasks({})
  } catch {
    tasks.value = []
  }
})
</script>

<style scoped>
.summary {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 12px;
  margin-bottom: 22px;
}
.stat {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 14px 16px;
}
.stat .label {
  font-size: 11.5px;
  color: var(--text-3);
  text-transform: uppercase;
  letter-spacing: 0.4px;
  font-weight: 600;
}
.stat .value {
  font-size: 24px;
  font-weight: 700;
  margin-top: 4px;
  letter-spacing: -0.3px;
}
.stat .value small {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-3);
}
.tabs {
  display: flex;
  gap: 4px;
  border-bottom: 1px solid var(--border);
  margin-bottom: 20px;
}
.tab {
  padding: 9px 14px;
  font-size: 13.5px;
  font-weight: 550;
  color: var(--text-2);
  cursor: pointer;
  border-bottom: 2px solid transparent;
  margin-bottom: -1px;
}
.tab:hover {
  color: var(--text);
}
.tab.active {
  color: var(--brand);
  border-bottom-color: var(--brand);
}
.tab .count {
  color: var(--text-3);
  font-weight: 600;
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
  gap: 14px;
}
.card-head {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 16px 12px;
}
.card-head .src-ic {
  width: 40px;
  height: 40px;
  border-radius: 9px;
  font-size: 20px;
}
.card-title {
  font-weight: 650;
  font-size: 15px;
}
.card-sub {
  font-size: 12px;
  color: var(--text-3);
  margin-top: 1px;
}
.card-body {
  padding: 0 16px 14px;
}
.kv {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px 16px;
  padding: 12px 0;
  border-top: 1px solid var(--border);
}
.kv .k {
  font-size: 11.5px;
  color: var(--text-3);
}
.kv .v {
  font-size: 13px;
  font-weight: 550;
  margin-top: 1px;
}
.card-foot {
  display: flex;
  gap: 8px;
  padding: 12px 16px;
  border-top: 1px solid var(--border);
  background: var(--surface-2);
}
.table-wrap {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  overflow: hidden;
  box-shadow: var(--shadow);
}
table {
  width: 100%;
  border-collapse: collapse;
}
th {
  text-align: left;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.4px;
  color: var(--text-3);
  font-weight: 600;
  padding: 11px 16px;
  background: var(--surface-2);
  border-bottom: 1px solid var(--border);
}
td {
  padding: 12px 16px;
  border-bottom: 1px solid var(--border);
  font-size: 13px;
}
tr:last-child td {
  border-bottom: none;
}
tr:hover td {
  background: var(--surface-2);
}
.src-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-weight: 550;
}
.src-pill .sq {
  width: 18px;
  height: 18px;
  font-size: 11px;
}
.num-good {
  color: var(--green);
  font-weight: 600;
}
.num-mut {
  color: var(--text-3);
}
.type-tag {
  font-size: 11px;
  font-weight: 600;
  padding: 2px 7px;
  border-radius: 5px;
  background: var(--gray-weak);
  color: var(--text-2);
}
.type-tag.initial {
  background: var(--brand-weak);
  color: var(--brand);
}
.dlq-item {
  display: flex;
  gap: 12px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border);
  align-items: flex-start;
}
.dlq-item:last-child {
  border-bottom: none;
}
.dlq-ic {
  width: 30px;
  height: 30px;
  border-radius: 8px;
  background: var(--red-weak);
  color: var(--red);
  display: grid;
  place-items: center;
  flex-shrink: 0;
  font-size: 15px;
}
.dlq-main {
  flex: 1;
}
.dlq-err {
  font-family: var(--mono);
  font-size: 12px;
  color: var(--red);
  background: var(--red-weak);
  padding: 6px 10px;
  border-radius: 6px;
  margin-top: 6px;
  display: inline-block;
}
.empty {
  text-align: center;
  padding: 48px 20px;
  color: var(--text-3);
}
.empty .big {
  font-size: 32px;
  margin-bottom: 8px;
}
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(15, 20, 30, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 50;
  padding: 20px;
}
.modal {
  background: var(--surface);
  border-radius: 14px;
  width: 100%;
  max-width: 480px;
  box-shadow: var(--shadow-lg);
  overflow: hidden;
}
.modal-head {
  padding: 18px 20px;
  border-bottom: 1px solid var(--border);
  display: flex;
  align-items: center;
  gap: 10px;
}
.modal-head h3 {
  font-size: 15.5px;
  font-weight: 650;
}
.modal-body {
  padding: 18px 20px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  max-height: 60vh;
  overflow-y: auto;
}
.row2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: 8px;
}
.secret-ref {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--text-2);
  background: var(--green-weak);
  padding: 8px 10px;
  border-radius: 8px;
}
.modal-foot {
  padding: 14px 20px;
  border-top: 1px solid var(--border);
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  background: var(--surface-2);
}
.toast {
  position: fixed;
  bottom: 22px;
  left: 50%;
  transform: translateX(-50%) translateY(20px);
  background: var(--text);
  color: var(--bg);
  padding: 11px 18px;
  border-radius: 10px;
  font-size: 13px;
  font-weight: 550;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
  opacity: 0;
  pointer-events: none;
  transition: 0.25s;
  z-index: 60;
}
.toast.show {
  opacity: 1;
  transform: translateX(-50%) translateY(0);
}
</style>
