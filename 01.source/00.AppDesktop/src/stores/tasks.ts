import { defineStore } from 'pinia'
import type { Task, Project, NewTodo, TaskFilter, TranslateItem } from '../types'
import {
  listTasks,
  listProjects,
  createTodo,
  setStatus,
  deleteTodo,
} from '../api/tasks'
import { getBacklogIssue, translateTexts, submitBacklogTranslation } from '../api/backlog'
import { assembleTitle, descriptionSource } from '../utils/translation'
import {
  filterTasks,
  deriveOptions,
  type StatusGroup,
  type SubtaskMode,
  type ListFilter,
} from '../utils/taskTable'

export type Tab = 'mine' | 'watching' | 'closed'

interface TasksState {
  tasks: Task[]
  projects: Project[]
  filter: TaskFilter
  activeTab: Tab
  hideDone: boolean
  // ---- State màn danh sách (TaskTable) ----
  statusGroup: StatusGroup
  subtaskMode: SubtaskMode
  typeFilter: string | null
  categoryFilter: string | null
  milestoneFilter: string | null
  assigneeFilter: string | null
  keyword: string
  page: number
  pageSize: number
  selectedIds: number[]
  unlisten: (() => void) | null
}

/** Map a tab to the backend TaskFilter fields it implies. */
function tabToFilter(tab: Tab): Partial<TaskFilter> {
  switch (tab) {
    case 'watching':
      return { relation: 'watching', status: 'open' }
    case 'closed':
      return { relation: undefined, status: 'archived' }
    case 'mine':
    default:
      return { relation: undefined, status: 'open' }
  }
}

export const useTasksStore = defineStore('tasks', {
  state: (): TasksState => ({
    tasks: [],
    projects: [],
    filter: { status: 'open' },
    activeTab: 'mine',
    hideDone: false,
    statusGroup: 'not_closed',
    subtaskMode: 'all',
    typeFilter: null,
    categoryFilter: null,
    milestoneFilter: null,
    assigneeFilter: null,
    keyword: '',
    page: 1,
    pageSize: 20,
    selectedIds: [],
    unlisten: null,
  }),
  getters: {
    /** Open-task count per project id, computed from the loaded list. */
    counts(state): Record<number, number> {
      const c: Record<number, number> = {}
      for (const t of state.tasks) {
        if (t.status === 'open' && t.project_id != null) {
          c[t.project_id] = (c[t.project_id] || 0) + 1
        }
      }
      return c
    },
    /** Tasks after applying the client-side hideDone toggle. */
    visibleTasks(state): Task[] {
      let list = state.tasks
      if (state.activeTab === 'mine') {
        // "Của tôi" excludes watching (assigned + manual only).
        list = list.filter((t) => t.relation !== 'watching')
      }
      if (state.hideDone) {
        list = list.filter((t) => t.status !== 'done')
      }
      return list
    },
    projectName(state): (id: number | null) => string | undefined {
      const byId = new Map(state.projects.map((p) => [p.id, p.name]))
      return (id: number | null) => (id == null ? undefined : byId.get(id))
    },
    listFilter(state): ListFilter {
      return {
        statusGroup: state.statusGroup,
        subtaskMode: state.subtaskMode,
        type: state.typeFilter,
        category: state.categoryFilter,
        milestone: state.milestoneFilter,
        assignee: state.assigneeFilter,
        keyword: state.keyword,
      }
    },
    listOptions(state) {
      return deriveOptions(state.tasks)
    },
    listFiltered(): Task[] {
      return filterTasks(this.tasks, this.listFilter)
    },
    listTotalPages(): number {
      return Math.max(1, Math.ceil(this.listFiltered.length / this.pageSize))
    },
    listPaged(): Task[] {
      const start = (this.page - 1) * this.pageSize
      return this.listFiltered.slice(start, start + this.pageSize)
    },
    listSelected(state): Task[] {
      const set = new Set(state.selectedIds)
      return state.tasks.filter((t) => set.has(t.id))
    },
    canBatchTranslate(): boolean {
      const sel = this.listSelected
      return sel.length > 0 && sel.every((t) => t.source === 'backlog')
    },
  },
  actions: {
    async load() {
      const [tasks, projects] = await Promise.all([
        listTasks(this.filter),
        listProjects(),
      ])
      this.tasks = tasks
      this.projects = projects
    },
    async refresh() {
      await this.load()
    },
    async setTab(tab: Tab) {
      this.activeTab = tab
      this.filter = { ...this.filter, ...tabToFilter(tab) }
      await this.load()
    },
    setHideDone(value: boolean) {
      this.hideDone = value
    },
    async create(todo: NewTodo) {
      await createTodo(todo)
      await this.load()
    },
    async toggleDone(id: number, currentStatus: string) {
      const next = currentStatus === 'open' ? 'done' : 'open'
      await setStatus(id, next)
      await this.load()
    },
    async remove(id: number) {
      await deleteTodo(id)
      await this.load()
    },
    async setFilter(patch: Partial<TaskFilter>) {
      this.filter = { ...this.filter, ...patch }
      await this.load()
    },
    /** Tải TẤT CẢ task của 1 project (mọi trạng thái) cho màn danh sách. */
    async loadProjectTasks(projectId: number) {
      this.filter = { project_id: projectId }
      const [tasks, projects] = await Promise.all([listTasks(this.filter), listProjects()])
      this.tasks = tasks
      this.projects = projects
      this.page = 1
      this.selectedIds = []
    },
    setStatusGroup(g: StatusGroup) {
      this.statusGroup = g
      this.page = 1
    },
    setSubtaskMode(m: SubtaskMode) {
      this.subtaskMode = m
      this.page = 1
    },
    setTypeFilter(v: string | null) {
      this.typeFilter = v
      this.page = 1
    },
    setCategoryFilter(v: string | null) {
      this.categoryFilter = v
      this.page = 1
    },
    setMilestoneFilter(v: string | null) {
      this.milestoneFilter = v
      this.page = 1
    },
    setAssigneeFilter(v: string | null) {
      this.assigneeFilter = v
      this.page = 1
    },
    setKeyword(v: string) {
      this.keyword = v
      this.page = 1
    },
    setPage(p: number) {
      this.page = Math.min(Math.max(1, p), this.listTotalPages)
    },
    toggleSelect(id: number) {
      const i = this.selectedIds.indexOf(id)
      if (i >= 0) this.selectedIds.splice(i, 1)
      else this.selectedIds.push(id)
    },
    setSelectAll(ids: number[], checked: boolean) {
      this.selectedIds = checked ? [...ids] : []
    },
    clearSelection() {
      this.selectedIds = []
    },
    /** Batch Update: đổi trạng thái hàng loạt (lặp set_task_status_cmd) rồi reload. */
    async batchSetStatus(status: string) {
      for (const id of this.selectedIds) {
        await setStatus(id, status)
      }
      this.selectedIds = []
      const pid = this.filter.project_id
      if (pid != null) await this.loadProjectTasks(pid)
    },
    /**
     * Batch translate: với TỪNG issue Backlog đã chọn → lấy nội dung
     * (`get_backlog_issue_cmd`), dịch title + description (`translate_texts_cmd`),
     * rồi ghi lên Backlog (`submit_backlog_translation_cmd`: title→new_title,
     * description dịch đi vào `comments`). Per-item isolation: 1 issue lỗi chỉ
     * tăng `failed`, không chặn issue khác. Nếu gặp `Locked` (app đang khoá) thì
     * DỪNG ngay và trả `locked=true` để UI điều hướng `/unlock`. Chỉ xử lý task
     * nguồn Backlog (bỏ qua nguồn khác cho an toàn — nút đã gate qua canBatchTranslate).
     */
    async batchTranslate(): Promise<{ ok: number; failed: number; locked: boolean }> {
      const targets = this.listSelected.filter((t) => t.source === 'backlog')
      let ok = 0
      let failed = 0
      for (const task of targets) {
        try {
          const { detail } = await getBacklogIssue(task.id)
          const src = descriptionSource(detail.description ?? '')
          const items: TranslateItem[] = [{ id: 'title', text: detail.summary }]
          if (src) items.push({ id: 'desc', text: src })
          const results = await translateTexts(items)
          const map = new Map(results.map((r) => [r.id, r.translated]))
          const trTitle = map.get('title')
          const assembled = trTitle ? assembleTitle(detail.summary, trTitle) : null
          const newTitle = assembled && assembled !== detail.summary ? assembled : null
          const trDesc = map.get('desc')
          await submitBacklogTranslation({
            task_id: task.id,
            new_title: newTitle,
            comments: trDesc && trDesc.trim() ? [trDesc.trim()] : [],
            assignee_id: null,
            notified_user_ids: [],
          })
          ok++
        } catch (e) {
          if (String(e).toLowerCase().includes('locked')) {
            return { ok, failed, locked: true }
          }
          failed++
        }
      }
      this.clearSelection()
      const pid = this.filter.project_id
      if (pid != null) await this.loadProjectTasks(pid)
      return { ok, failed, locked: false }
    },
    /** Listen for backend `tasks-updated` events (scheduler / manual sync) and reload. */
    async subscribeUpdates() {
      if (this.unlisten) return
      const { listen } = await import('@tauri-apps/api/event')
      this.unlisten = await listen('tasks-updated', () => {
        this.load()
      })
    },
    unsubscribeUpdates() {
      if (this.unlisten) {
        this.unlisten()
        this.unlisten = null
      }
    },
  },
})
