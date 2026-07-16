import { defineStore } from 'pinia'
import type { Task, Project, NewTodo, TaskFilter } from '../types'
import {
  listTasks,
  listProjects,
  createTodo,
  setStatus,
  deleteTodo,
} from '../api/tasks'

export type Tab = 'mine' | 'watching' | 'closed'

interface TasksState {
  tasks: Task[]
  projects: Project[]
  filter: TaskFilter
  activeTab: Tab
  hideDone: boolean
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
