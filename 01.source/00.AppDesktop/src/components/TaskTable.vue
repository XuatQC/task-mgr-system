<template>
  <div class="tasktable">
    <!-- STATUS FILTER ROW -->
    <div class="statusbar">
      <span class="lbl">{{ t('taskList.statusLabel') }}</span>
      <span
        v-for="g in statusGroups"
        :key="g.key"
        class="sfilter"
        :class="{ on: store.statusGroup === g.key }"
        @click="store.setStatusGroup(g.key)"
      >{{ g.label }}</span>
      <span class="sbdiv"></span>
      <span class="lbl">{{ t('taskList.subtaskLabel') }}</span>
      <span
        v-for="m in subtaskModes"
        :key="m.key"
        class="sfilter"
        :class="{ on: store.subtaskMode === m.key }"
        @click="store.setSubtaskMode(m.key)"
      >{{ m.label }}</span>
    </div>

    <!-- SECONDARY FILTER BAR -->
    <div class="filterbar">
      <label v-if="has('type')" class="fdrop">
        <span class="fl">{{ t('taskList.filterType') }}:</span>
        <select :value="store.typeFilter ?? ''" @change="store.setTypeFilter(selVal($event))">
          <option value="">{{ t('taskList.filterAll') }}</option>
          <option v-for="x in store.listOptions.types" :key="x" :value="x">{{ x }}</option>
        </select>
      </label>
      <label v-if="has('category')" class="fdrop">
        <span class="fl">{{ t('taskList.filterCategory') }}:</span>
        <select :value="store.categoryFilter ?? ''" @change="store.setCategoryFilter(selVal($event))">
          <option value="">{{ t('taskList.filterAll') }}</option>
          <option v-for="x in store.listOptions.categories" :key="x" :value="x">{{ x }}</option>
        </select>
      </label>
      <label v-if="has('milestone')" class="fdrop">
        <span class="fl">{{ t('taskList.filterMilestone') }}:</span>
        <select :value="store.milestoneFilter ?? ''" @change="store.setMilestoneFilter(selVal($event))">
          <option value="">{{ t('taskList.filterAll') }}</option>
          <option v-for="x in store.listOptions.milestones" :key="x" :value="x">{{ x }}</option>
        </select>
      </label>
      <label v-if="has('assignee')" class="fdrop">
        <span class="fl">{{ t('taskList.filterAssignee') }}:</span>
        <select :value="store.assigneeFilter ?? ''" @change="store.setAssigneeFilter(selVal($event))">
          <option value="">{{ t('taskList.filterAll') }}</option>
          <option v-for="a in store.listOptions.assignees" :key="a.id" :value="a.id">{{ a.name }}</option>
        </select>
      </label>
      <input
        class="kw"
        type="search"
        :placeholder="t('taskList.keyword')"
        :value="store.keyword"
        @input="store.setKeyword(inputVal($event))"
      />
      <div class="spacer"></div>

      <!-- Batch -->
      <div class="batchwrap">
        <button class="btn sm" :disabled="store.selectedIds.length === 0" @click="showBatch = !showBatch">
          ☑ {{ t('taskList.batchUpdate') }}
        </button>
        <div v-if="showBatch && store.selectedIds.length" class="menu">
          <button @click="doBatch('open')">{{ t('taskList.batchToOpen') }}</button>
          <button @click="doBatch('done')">{{ t('taskList.batchToDone') }}</button>
          <button @click="doBatch('archived')">{{ t('taskList.batchToArchived') }}</button>
        </div>
      </div>
      <button
        class="btn sm"
        data-test="batch-translate"
        :disabled="!store.canBatchTranslate || batchRunning"
        @click="askBatchTranslate"
      >⬆ {{ batchRunning ? t('taskList.batchTranslating') : t('taskList.batchTranslate') }}</button>

      <!-- View Options -->
      <div class="vowrap">
        <button class="btn sm" :class="{ on: showOptions }" data-test="view-options" @click="showOptions = !showOptions">
          ⚙ {{ t('taskList.viewOptions') }} ▾
        </button>
        <div v-if="showOptions" class="menu">
          <div class="menu-h">{{ t('taskList.viewOptionsTitle') }}</div>
          <label v-for="c in optionalCols" :key="c" class="opt">
            <input type="checkbox" :data-test="'opt-' + c" :checked="prefs[c]" @change="toggle(c)" />
            {{ colLabel(c) }}
          </label>
        </div>
      </div>
    </div>

    <!-- ACTION + PAGINATION -->
    <div class="actbar">
      <span class="pageinfo">{{ pageInfo }}</span>
      <span class="pager">
        <a v-for="p in pages" :key="p" :class="{ on: p === store.page }" @click="store.setPage(p)">{{ p }}</a>
        <a v-if="store.page < store.listTotalPages" @click="store.setPage(store.page + 1)">{{ t('taskList.next') }}</a>
      </span>
      <div class="spacer"></div>
      <span class="srclbl">{{ t('taskList.sourceLabel') }} <b>{{ source }}</b></span>
    </div>

    <!-- TABLE -->
    <div class="tablewrap">
      <table class="issues">
        <thead>
          <tr>
            <th class="c-check"><input type="checkbox" :checked="allChecked" @change="onCheckAll" /></th>
            <th v-if="vis('type')" data-col="type">{{ t('taskList.colType') }}</th>
            <th data-col="key">{{ t('taskList.colKey') }}</th>
            <th class="c-subj" data-col="subject">{{ t('taskList.colSubject') }}</th>
            <th v-if="vis('assignee')" data-col="assignee">{{ t('taskList.colAssignee') }}</th>
            <th data-col="status">{{ t('taskList.colStatus') }}</th>
            <th v-if="vis('category')" data-col="category">{{ t('taskList.colCategory') }}</th>
            <th v-if="vis('priority')" data-col="priority">{{ t('taskList.colPriority') }}</th>
            <th v-if="vis('version')" data-col="version">{{ t('taskList.colVersion') }}</th>
            <th v-if="vis('milestone')" data-col="milestone">{{ t('taskList.colMilestone') }}</th>
            <th v-if="vis('createdAt')" data-col="createdAt">{{ t('taskList.colCreatedAt') }}</th>
            <th v-if="vis('start')" data-col="start">{{ t('taskList.colStart') }}</th>
            <th v-if="vis('due')" data-col="due">{{ t('taskList.colDue') }}</th>
            <th v-if="vis('est')" data-col="est">{{ t('taskList.colEst') }}</th>
            <th v-if="vis('actual')" data-col="actual">{{ t('taskList.colActual') }}</th>
            <th data-col="updated">{{ t('taskList.colUpdated') }}</th>
            <th v-if="vis('creator')" data-col="creator">{{ t('taskList.colCreator') }}</th>
            <th v-if="vis('attach')" data-col="attach">{{ t('taskList.colAttach') }}</th>
            <th v-if="vis('bugClass')" data-col="bugClass">{{ t('taskList.colBugClass') }}</th>
            <th v-if="vis('bugCause')" data-col="bugCause">{{ t('taskList.colBugCause') }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="store.listPaged.length === 0">
            <td :colspan="30" class="empty">{{ t('taskList.empty') }}</td>
          </tr>
          <tr v-for="row in store.listPaged" :key="row.id" @click="go(row, $event)">
            <td class="c-check"><input type="checkbox" :checked="isSelected(row.id)" @change="store.toggleSelect(row.id)" /></td>
            <td v-if="vis('type')" data-col="type">
              <span
                v-if="row.is_parent || row.issue_type"
                class="itype"
                :class="row.is_parent ? 'parent' : issueTypeClass(row.issue_type)"
              >{{ row.is_parent ? t('taskList.parentBadge') : row.issue_type }}</span>
            </td>
            <td data-col="key">
              <span class="sq" :class="row.source">{{ srcAbbr(row.source) }}</span>
              <span class="kid">{{ row.external_id || ('#' + row.id) }}</span>
            </td>
            <td class="c-subj" data-col="subject"><span class="subj-txt" :title="row.title">{{ row.title }}</span></td>
            <td v-if="vis('assignee')" data-col="assignee">
              <span v-if="row.assignee_name" class="who">
                <span class="av" :style="{ background: chipColor(row.assignee_id ?? row.assignee_name) }">{{ initials(row.assignee_name) }}</span>
                <span class="nm">{{ row.assignee_name }}</span>
              </span>
              <span v-else class="unassigned">{{ t('taskList.unassigned') }}</span>
            </td>
            <td data-col="status"><span class="st" :class="statusPillClass(row)">{{ rowStatus(row) }}</span></td>
            <td v-if="vis('category')" data-col="category" class="dt">{{ row.category || '—' }}</td>
            <td v-if="vis('priority')" data-col="priority"><span class="prio" :class="prioClass(row.priority)">{{ prioArrow(row.priority) }}</span></td>
            <td v-if="vis('version')" data-col="version" class="dt">{{ row.version || '—' }}</td>
            <td v-if="vis('milestone')" data-col="milestone" class="dt">{{ row.milestone || '—' }}</td>
            <td v-if="vis('createdAt')" data-col="createdAt" class="dt mut">{{ createdLabel(row) }}</td>
            <td v-if="vis('start')" data-col="start" class="dt mut">{{ fmtDate(row.start_date) }}</td>
            <td v-if="vis('due')" data-col="due" class="dt">{{ fmtDate(row.due_date) }}</td>
            <td v-if="vis('est')" data-col="est" class="num">{{ row.estimated_hours ?? '—' }}</td>
            <td v-if="vis('actual')" data-col="actual" class="num">{{ row.actual_hours ?? '—' }}</td>
            <td data-col="updated" class="dt mut">{{ fmtDateTime(row.source_updated || row.updated_at) }}</td>
            <td v-if="vis('creator')" data-col="creator" class="dt">{{ creatorLabel(row) }}</td>
            <td v-if="vis('attach')" data-col="attach" class="attach">{{ row.has_attachments ? '📎' : '—' }}</td>
            <td v-if="vis('bugClass')" data-col="bugClass" class="dt">{{ bugClass(row) || '—' }}</td>
            <td v-if="vis('bugCause')" data-col="bugCause" class="dt">{{ bugCause(row) || '—' }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <!-- Batch translate: dialog xác nhận -->
    <div v-if="showConfirm" class="overlay" @click.self="showConfirm = false">
      <div class="confirm" role="dialog" aria-modal="true">
        <p class="confirm-msg">{{ t('taskList.batchConfirm', { n: store.selectedIds.length }) }}</p>
        <div class="confirm-actions">
          <button class="btn" @click="showConfirm = false">{{ t('todo.cancel') }}</button>
          <button class="btn btn-primary" data-test="batch-confirm-ok" @click="confirmBatchTranslate">
            {{ t('taskList.batchConfirmOk') }}
          </button>
        </div>
      </div>
    </div>

    <transition name="toast">
      <div v-if="toast" class="toast">{{ toast }}</div>
    </transition>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useTasksStore } from '../stores/tasks'
import { useColumnPrefs } from '../composables/useColumnPrefs'
import {
  columnVisible, statusPillClass, issueTypeClass, bugClass, bugCause, parseExtra,
  optionalColumnsForSource, SOURCE_COLS, srcAbbr, initials, statusLabel,
  type StatusGroup, type SubtaskMode, type ColumnId,
} from '../utils/taskTable'
import { formatDate, formatDateTime } from '../utils/datetime'
import { chipColor } from '../utils/palette'
import type { Project, Task } from '../types'

const props = defineProps<{ project: Project | null }>()
const store = useTasksStore()
const router = useRouter()
const { t } = useI18n()
const { prefs, toggle } = useColumnPrefs()

const showOptions = ref(false)
const showBatch = ref(false)
const showConfirm = ref(false)
const batchRunning = ref(false)
const toast = ref('')

const source = computed(() => props.project?.source ?? 'backlog')
const optionalCols = computed(() => optionalColumnsForSource(source.value))

onMounted(() => {
  if (props.project) store.loadProjectTasks(props.project.id)
})
watch(
  () => props.project?.id,
  (id) => {
    if (id != null) store.loadProjectTasks(id)
  },
)

const statusGroups = computed<{ key: StatusGroup; label: string }[]>(() => [
  { key: 'all', label: t('taskList.sgAll') },
  { key: 'open', label: t('taskList.sgOpen') },
  { key: 'in_progress', label: t('taskList.sgInProgress') },
  { key: 'review', label: t('taskList.sgReview') },
  { key: 'testing', label: t('taskList.sgTesting') },
  { key: 'resolved', label: t('taskList.sgResolved') },
  { key: 'reopen', label: t('taskList.sgReopen') },
  { key: 'closed', label: t('taskList.sgClosed') },
  { key: 'not_closed', label: t('taskList.sgNotClosed') },
])
const subtaskModes = computed<{ key: SubtaskMode; label: string }[]>(() => [
  { key: 'all', label: t('taskList.subAll') },
  { key: 'parent-only', label: t('taskList.subParent') },
  { key: 'hide-subtask', label: t('taskList.subHide') },
])

function vis(col: ColumnId): boolean {
  return columnVisible(col, source.value, prefs)
}
/** Nguồn có dữ liệu cho cột này không (dùng cho thanh lọc phụ, độc lập View Options). */
function has(col: ColumnId): boolean {
  return (SOURCE_COLS[source.value] ?? SOURCE_COLS.backlog).has(col)
}
function colLabel(col: ColumnId): string {
  return t('taskList.col' + col.charAt(0).toUpperCase() + col.slice(1))
}
function selVal(e: Event): string | null {
  const v = (e.target as HTMLSelectElement).value
  return v === '' ? null : v
}
function inputVal(e: Event): string {
  return (e.target as HTMLInputElement).value
}
function isSelected(id: number): boolean {
  return store.selectedIds.includes(id)
}
const allChecked = computed(() => {
  const ids = store.listPaged.map((r) => r.id)
  return ids.length > 0 && ids.every((id) => store.selectedIds.includes(id))
})
function onCheckAll(e: Event) {
  store.setSelectAll(store.listPaged.map((r) => r.id), (e.target as HTMLInputElement).checked)
}
async function doBatch(status: string) {
  showBatch.value = false
  await store.batchSetStatus(status)
}
function flash(m: string) {
  toast.value = m
  setTimeout(() => {
    if (toast.value === m) toast.value = ''
  }, 3000)
}
function askBatchTranslate() {
  if (!store.canBatchTranslate) return
  showConfirm.value = true
}
async function confirmBatchTranslate() {
  showConfirm.value = false
  batchRunning.value = true
  try {
    const res = await store.batchTranslate()
    if (res.locked) {
      router.push('/unlock')
      return
    }
    flash(t('taskList.batchResult', { ok: res.ok, failed: res.failed }))
  } finally {
    batchRunning.value = false
  }
}
const pages = computed(() => Array.from({ length: store.listTotalPages }, (_, i) => i + 1))
const pageInfo = computed(() => {
  const total = store.listFiltered.length
  const from = total === 0 ? 0 : (store.page - 1) * store.pageSize + 1
  const to = Math.min(store.page * store.pageSize, total)
  return t('taskList.pageInfo', { from, to, total })
})

function go(row: Task, e: MouseEvent) {
  if ((e.target as HTMLElement).closest('.c-check')) return
  router.push('/task/' + row.id)
}
// `srcAbbr` / `initials` / `statusLabel` được import từ ../utils/taskTable (dùng
// chung với màn chi tiết ở Plan 3). Nhãn trạng thái ưu tiên status_native, nếu
// không có thì fallback sang nhãn i18n theo status nội bộ.
function rowStatus(row: Task): string {
  return row.status_native ?? statusLabel(row.status, t)
}
function prioClass(p: string | null): string {
  if (p === 'high') return 'high'
  if (p === 'low') return 'low'
  return 'mid'
}
function prioArrow(p: string | null): string {
  if (p === 'high') return '↑'
  if (p === 'low') return '↓'
  return '→'
}
function fmtDate(v: string | null): string {
  return formatDate(v)
}
function fmtDateTime(v: string | null): string {
  return formatDateTime(v)
}
function createdLabel(row: Task): string {
  const created = parseExtra(row).created
  return created ? formatDate(created) : '—'
}
function creatorLabel(row: Task): string {
  return parseExtra(row).creator ?? '—'
}
</script>

<style scoped>
.statusbar {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  padding: 11px 18px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
  font-size: 12.5px;
}
.statusbar .lbl {
  color: var(--text-3);
  font-weight: 600;
  margin-right: 2px;
}
.sfilter {
  padding: 4px 11px;
  border-radius: 20px;
  color: var(--text-2);
  cursor: pointer;
  font-weight: 550;
  border: 1px solid transparent;
}
.sfilter:hover {
  background: var(--gray-weak);
  color: var(--text);
}
.sfilter.on {
  background: var(--green);
  color: #fff;
  font-weight: 650;
}
.sbdiv {
  width: 1px;
  height: 18px;
  background: var(--border);
  margin: 0 6px;
}
.filterbar {
  display: flex;
  align-items: center;
  gap: 9px;
  flex-wrap: wrap;
  padding: 11px 18px;
  border-bottom: 1px solid var(--border);
  background: var(--surface-2);
  position: relative;
}
.fdrop {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12.5px;
}
.fdrop .fl {
  color: var(--text-3);
}
.kw {
  font-size: 12.5px;
  width: 180px;
}
.batchwrap,
.vowrap {
  position: relative;
}
.menu {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  z-index: 20;
  background: var(--surface);
  border: 1px solid var(--border-strong);
  border-radius: 8px;
  box-shadow: var(--shadow);
  padding: 6px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 180px;
}
.menu button {
  text-align: left;
  border: none;
  background: transparent;
  padding: 7px 10px;
  border-radius: 6px;
  cursor: pointer;
  color: var(--text);
  font-size: 12.5px;
}
.menu button:hover {
  background: var(--gray-weak);
}
.menu-h {
  font-size: 11px;
  font-weight: 700;
  color: var(--text-3);
  text-transform: uppercase;
  padding: 4px 10px;
}
.menu .opt {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  font-size: 12.5px;
  cursor: pointer;
}
.actbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 18px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
}
.pageinfo {
  font-size: 12.5px;
  color: var(--text-2);
  font-weight: 600;
}
.pager {
  display: inline-flex;
  align-items: center;
  gap: 2px;
}
.pager a {
  min-width: 26px;
  height: 26px;
  padding: 0 7px;
  display: inline-grid;
  place-items: center;
  font-size: 12.5px;
  color: var(--text-2);
  border-radius: 6px;
  cursor: pointer;
  font-weight: 550;
}
.pager a:hover {
  background: var(--gray-weak);
  color: var(--text);
}
.pager a.on {
  background: var(--brand);
  color: #fff;
  font-weight: 700;
}
.srclbl {
  font-size: 12px;
  color: var(--text-3);
}
.srclbl b {
  color: var(--text-2);
}
.tablewrap {
  flex: 1;
  overflow: auto;
}
table.issues {
  border-collapse: collapse;
  width: 100%;
  min-width: 1180px;
  font-size: 12.5px;
}
table.issues thead th {
  position: sticky;
  top: 0;
  z-index: 2;
  background: var(--surface-2);
  color: var(--text-3);
  text-transform: uppercase;
  letter-spacing: 0.4px;
  font-size: 10.5px;
  font-weight: 700;
  text-align: left;
  padding: 10px 12px;
  border-bottom: 1px solid var(--border-strong);
  white-space: nowrap;
}
table.issues tbody td {
  padding: 11px 12px;
  border-bottom: 1px solid var(--border);
  white-space: nowrap;
  vertical-align: middle;
}
table.issues tbody tr {
  cursor: pointer;
}
table.issues tbody tr:hover {
  background: var(--surface-2);
}
.c-check {
  width: 34px;
  text-align: center;
}
/* Cột Tiêu đề: ghi đè `white-space:nowrap` của `td` (specificity cao hơn) để
   text dài XUỐNG DÒNG trong bề rộng giới hạn, không tràn đè cột khác. */
table.issues thead th.c-subj,
table.issues tbody td.c-subj {
  white-space: normal;
}
.c-subj {
  min-width: 280px;
  max-width: 420px;
}
.subj-txt {
  font-weight: 550;
  color: var(--text);
  /* Clamp 2 dòng + ellipsis; bẻ được cả chuỗi CJK/nối bằng "/" (JP + dịch). */
  display: -webkit-box;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  overflow-wrap: anywhere;
  word-break: break-word;
}
.kid {
  font-family: var(--mono);
  font-size: 11.5px;
  color: var(--brand);
  font-weight: 600;
}
.sq {
  width: 16px;
  height: 16px;
  font-size: 9px;
  vertical-align: -3px;
  margin-right: 5px;
}
.itype {
  font-size: 10.5px;
  font-weight: 700;
  padding: 2px 9px;
  border-radius: 5px;
  display: inline-block;
  color: #fff;
}
.itype.bug { background: #e0563f; }
.itype.task { background: #3aa76d; }
.itype.feat { background: #c9a227; }
.itype.other { background: #7d8794; }
.itype.parent { background: #5b6bd6; }
.who {
  display: inline-flex;
  align-items: center;
  gap: 7px;
}
.av {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  color: #fff;
  display: grid;
  place-items: center;
  font-size: 9.5px;
  font-weight: 700;
}
.who .nm {
  color: var(--text-2);
}
.unassigned {
  color: var(--text-3);
  font-style: italic;
}
.st {
  font-size: 11px;
  font-weight: 600;
  padding: 3px 10px;
  border-radius: 20px;
  display: inline-block;
}
.st.open { background: var(--gray-weak); color: var(--text-2); }
.st.prog { background: var(--brand-weak); color: var(--brand); }
.st.review { background: var(--amber-weak); color: var(--amber); }
.st.testing { background: var(--red-weak); color: var(--red); }
.st.reopen { background: var(--purple-weak); color: var(--purple); }
.st.done { background: var(--green-weak); color: var(--green); }
.prio {
  font-weight: 800;
  font-size: 14px;
}
.prio.high { color: var(--red); }
.prio.mid { color: var(--text-3); }
.prio.low { color: var(--brand); }
.dt { color: var(--text-2); }
.dt.mut { color: var(--text-3); }
.num {
  font-variant-numeric: tabular-nums;
  color: var(--text-2);
}
.attach { color: var(--text-3); }
.empty {
  text-align: center;
  padding: 40px 20px;
  color: var(--text-3);
}

/* ---- Batch translate: confirm dialog + toast ---- */
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(16, 24, 40, 0.55);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}
.confirm {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  padding: 18px;
  max-width: 380px;
}
.confirm-msg {
  margin: 0 0 16px;
  font-size: 13.5px;
  color: var(--text);
}
.confirm-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
.toast {
  position: fixed;
  bottom: 20px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--text);
  color: var(--surface);
  padding: 10px 18px;
  border-radius: 10px;
  font-size: 13px;
  font-weight: 550;
  box-shadow: var(--shadow-lg);
  z-index: 110;
}
.toast-enter-active,
.toast-leave-active { transition: opacity 180ms ease, transform 180ms ease; }
.toast-enter-from,
.toast-leave-to { opacity: 0; transform: translate(-50%, 10px); }
</style>
