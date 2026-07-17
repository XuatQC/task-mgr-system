import type { Task } from '../types'

export type StatusGroup =
  | 'all' | 'open' | 'in_progress' | 'review' | 'testing'
  | 'resolved' | 'reopen' | 'closed' | 'not_closed'
export type SubtaskMode = 'all' | 'parent-only' | 'hide-subtask'
export type ColumnId =
  | 'check' | 'type' | 'key' | 'subject' | 'assignee' | 'status' | 'category'
  | 'priority' | 'version' | 'milestone' | 'createdAt' | 'start' | 'due'
  | 'est' | 'actual' | 'updated' | 'creator' | 'attach' | 'bugClass' | 'bugCause'

/** Substring phân loại status_native gốc → nhóm mock. GIỮ ĐỒNG BỘ với
 *  `status_group_natives()` trong src-tauri/src/repository/tasks.rs. */
export const STATUS_GROUP_NATIVES: Record<
  Exclude<StatusGroup, 'all' | 'not_closed'>,
  string[]
> = {
  open: ['open', '未対応', 'new', 'todo', 'to do', 'backlog'],
  in_progress: ['in progress', '処理中', 'doing', 'wip'],
  review: ['review', 'レビュー'],
  testing: ['testing', 'test', 'qa', 'テスト'],
  resolved: ['resolved', 'resolve', '処理済', 'fixed'],
  reopen: ['re-open', 'reopen', '再オープン'],
  closed: ['closed', 'close', '完了', 'クローズ', 'done'],
}

function nativeMatches(native: string | null, subs: string[]): boolean {
  if (!native) return false
  const low = native.toLowerCase()
  return subs.some((s) => low.includes(s.toLowerCase()))
}

export function matchStatusGroup(task: Task, group: StatusGroup): boolean {
  if (group === 'all') return true
  if (group === 'not_closed') {
    const closed = nativeMatches(task.status_native, STATUS_GROUP_NATIVES.closed) || task.status === 'archived'
    return !closed
  }
  const subs = STATUS_GROUP_NATIVES[group]
  if (task.status_native) return nativeMatches(task.status_native, subs)
  // Nguồn không có tên trạng thái gốc → fallback theo status nội bộ.
  if (group === 'open') return task.status === 'open'
  if (group === 'closed') return task.status === 'archived' || task.status === 'done'
  return false
}

export function parentIdSet(tasks: Task[]): Set<string> {
  const s = new Set<string>()
  for (const t of tasks) if (t.parent_external_id) s.add(t.parent_external_id)
  return s
}
export function isParent(task: Task, parents: Set<string>): boolean {
  return task.is_parent || (task.external_id != null && parents.has(task.external_id))
}

export interface ListFilter {
  statusGroup: StatusGroup
  subtaskMode: SubtaskMode
  type: string | null
  category: string | null
  milestone: string | null
  assignee: string | null
  keyword: string
}

function splitCategory(category: string | null): string[] {
  return (category ?? '').split(',').map((s) => s.trim()).filter(Boolean)
}

export function filterTasks(tasks: Task[], f: ListFilter): Task[] {
  const parents = parentIdSet(tasks)
  const kw = f.keyword.trim().toLowerCase()
  return tasks.filter((t) => {
    if (!matchStatusGroup(t, f.statusGroup)) return false
    if (f.subtaskMode === 'parent-only' && !isParent(t, parents)) return false
    if (f.subtaskMode === 'hide-subtask' && t.parent_external_id) return false
    if (f.type && t.issue_type !== f.type) return false
    if (f.category && !splitCategory(t.category).includes(f.category)) return false
    if (f.milestone && t.milestone !== f.milestone) return false
    if (f.assignee && t.assignee_id !== f.assignee) return false
    if (kw) {
      const hay = `${t.title} ${t.external_id ?? ''} ${t.description ?? ''}`.toLowerCase()
      if (!hay.includes(kw)) return false
    }
    return true
  })
}

export function deriveOptions(tasks: Task[]): {
  types: string[]
  categories: string[]
  milestones: string[]
  assignees: { id: string; name: string }[]
} {
  const types = new Set<string>()
  const categories = new Set<string>()
  const milestones = new Set<string>()
  const assignees = new Map<string, string>()
  for (const t of tasks) {
    if (t.issue_type) types.add(t.issue_type)
    for (const c of splitCategory(t.category)) categories.add(c)
    if (t.milestone) milestones.add(t.milestone)
    if (t.assignee_id) assignees.set(t.assignee_id, t.assignee_name ?? t.assignee_id)
  }
  return {
    types: [...types].sort(),
    categories: [...categories].sort(),
    milestones: [...milestones].sort(),
    assignees: [...assignees.entries()]
      .map(([id, name]) => ({ id, name }))
      .sort((a, b) => a.name.localeCompare(b.name)),
  }
}

export interface TaskExtra {
  resolution?: string
  creator?: string
  created?: string
  customFields: { name: string; value: unknown }[]
}
export function parseExtra(task: Task): TaskExtra {
  if (!task.extra_json) return { customFields: [] }
  try {
    const o = JSON.parse(task.extra_json) as Record<string, unknown>
    return {
      resolution: typeof o.resolution === 'string' ? o.resolution : undefined,
      creator: typeof o.creator === 'string' ? o.creator : undefined,
      created: typeof o.created === 'string' ? o.created : undefined,
      customFields: Array.isArray(o.custom_fields)
        ? (o.custom_fields as { name: string; value: unknown }[])
        : [],
    }
  } catch {
    return { customFields: [] }
  }
}

// "Phân loại lỗi" / "Nguyên nhân lỗi" là custom field Backlog → đọc từ
// extra_json.custom_fields, khớp theo TÊN chứa từ khoá (JP/EN/VI).
const BUG_CLASS_KEYS = ['分類', 'classification', 'phân loại']
const BUG_CAUSE_KEYS = ['原因', 'cause', 'nguyên nhân']
function pickCustom(cf: { name: string; value: unknown }[], keys: string[]): string {
  const hit = cf.find((f) => keys.some((k) => (f.name ?? '').toLowerCase().includes(k.toLowerCase())))
  if (!hit || hit.value == null) return ''
  const v = hit.value
  if (typeof v === 'object') {
    const nm = (v as { name?: unknown }).name
    return typeof nm === 'string' ? nm : JSON.stringify(v)
  }
  return String(v)
}
export function bugClass(task: Task): string {
  return pickCustom(parseExtra(task).customFields, BUG_CLASS_KEYS)
}
export function bugCause(task: Task): string {
  return pickCustom(parseExtra(task).customFields, BUG_CAUSE_KEYS)
}

/** Class pill trạng thái (khớp `.st.<cls>` trong theme/mock). */
export function statusPillClass(task: Task): string {
  const order: [Exclude<StatusGroup, 'all' | 'not_closed'>, string][] = [
    ['in_progress', 'prog'], ['review', 'review'], ['testing', 'testing'],
    ['reopen', 'reopen'], ['resolved', 'done'], ['closed', 'done'], ['open', 'open'],
  ]
  if (task.status_native) {
    for (const [g, cls] of order) {
      if (nativeMatches(task.status_native, STATUS_GROUP_NATIVES[g])) return cls
    }
    return 'open'
  }
  if (task.status === 'done') return 'done'
  if (task.status === 'archived') return 'done'
  return 'open'
}

/** Class badge loại issue (khớp `.itype.<cls>` trong mock). */
export function issueTypeClass(issueType: string | null): string {
  const s = (issueType ?? '').toLowerCase()
  if (s.includes('bug')) return 'bug'
  if (s.includes('feat')) return 'feat'
  if (s.includes('task')) return 'task'
  return 'other'
}

// ---- Cột: khả dụng theo nguồn + cột tuỳ chọn ----
export const OPTIONAL_COLUMNS: ColumnId[] = [
  'version', 'milestone', 'createdAt', 'start', 'est', 'actual', 'attach', 'bugClass', 'bugCause',
]
const ALL_COLUMNS: ColumnId[] = [
  'check', 'type', 'key', 'subject', 'assignee', 'status', 'category', 'priority',
  'version', 'milestone', 'createdAt', 'start', 'due', 'est', 'actual', 'updated',
  'creator', 'attach', 'bugClass', 'bugCause',
]
export const SOURCE_COLS: Record<string, Set<ColumnId>> = {
  backlog: new Set(ALL_COLUMNS),
  github: new Set<ColumnId>([
    'check', 'key', 'subject', 'assignee', 'status', 'milestone', 'createdAt', 'updated', 'creator',
  ]),
  google: new Set<ColumnId>([
    'check', 'key', 'subject', 'status', 'assignee', 'due', 'updated', 'attach',
  ]),
}

export function columnVisible(
  col: ColumnId,
  source: string,
  prefs: Record<string, boolean>,
): boolean {
  const allowed = SOURCE_COLS[source] ?? SOURCE_COLS.backlog
  if (!allowed.has(col)) return false
  if (OPTIONAL_COLUMNS.includes(col)) return !!prefs[col]
  return true
}

export function optionalColumnsForSource(source: string): ColumnId[] {
  const allowed = SOURCE_COLS[source] ?? SOURCE_COLS.backlog
  return OPTIONAL_COLUMNS.filter((c) => allowed.has(c))
}

// ---- Helper hiển thị dùng CHUNG với màn chi tiết (Plan 3 import lại từ đây) ----
/** Viết tắt nguồn theo bảng chuẩn (1 giá trị duy nhất cho cả list + detail). */
export const SOURCE_ABBR: Record<string, string> = {
  github: 'GH',
  backlog: 'BL',
  google: 'GG',
}
export function srcAbbr(source: string): string {
  return SOURCE_ABBR[source] ?? source.slice(0, 2).toUpperCase()
}

/** Initials cho avatar: 2 chữ đầu 2 từ, hoặc 2 ký tự đầu; '?' nếu rỗng. */
export function initials(name: string | null | undefined): string {
  const n = (name || '').trim()
  if (!n) return '?'
  const parts = n.split(/\s+/).filter(Boolean)
  if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase()
  return n.slice(0, 2).toUpperCase()
}

/** Nhãn i18n cho status nội bộ (open/done/archived). Truyền hàm `t` của vue-i18n. */
export function statusLabel(status: string, t: (key: string) => string): string {
  if (status === 'done') return t('project.doneStatus')
  if (status === 'archived') return t('project.statusClosed')
  return t('project.open')
}
