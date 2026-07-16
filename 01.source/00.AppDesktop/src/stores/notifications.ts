import { defineStore } from 'pinia'

/**
 * In-app notification feed (Task mới / Assign / Comment / Status change /
 * Sync error) — distinct from Reminders.
 *
 * TODO(backend): There is no notifications table or Tauri command yet. The
 * items below are placeholder data ported from the mock so the UI + top-bar
 * badge render faithfully. To make this real, add a `notifications` table +
 * `list_notifications_cmd` / `mark_all_read_cmd` and emit rows from the sync
 * engine (see sync/mod.rs upsert path) and DLQ. Then replace `items` with a
 * `load()` action that invokes the command.
 */
export type NotificationKind = 'task' | 'assign' | 'comment' | 'status' | 'err'

export interface AppNotification {
  id: number
  kind: NotificationKind
  icon: string
  title: string
  meta: string
  source: 'backlog' | 'github' | 'google'
  when: string
  read: boolean
  /** in-app route to open when clicked */
  to: string
}

interface NotificationsState {
  items: AppNotification[]
}

const PLACEHOLDER: AppNotification[] = [
  {
    id: 1,
    kind: 'status',
    icon: '🔄',
    title: '#318 · Open → In Progress',
    meta: 'Core Platform · Nguyen V. A',
    source: 'github',
    when: '2m',
    read: false,
    to: '/task/318',
  },
  {
    id: 2,
    kind: 'err',
    icon: '⚠',
    title: 'Sync error — GitHub issue #291 → DLQ (RateLimit)',
    meta: 'Core Platform · retry 60s',
    source: 'github',
    when: '10m',
    read: false,
    to: '/connectors',
  },
  {
    id: 3,
    kind: 'comment',
    icon: '💬',
    title: 'Comment #301 · Tran T. B',
    meta: 'Core Platform · "Đã push fix, nhờ review"',
    source: 'github',
    when: '1h',
    read: false,
    to: '/task/301',
  },
  {
    id: 4,
    kind: 'task',
    icon: '📥',
    title: '#324 Add rate-limit backoff for GitHub connector',
    meta: 'Core Platform · initial import',
    source: 'github',
    when: '08:50',
    read: true,
    to: '/task/324',
  },
  {
    id: 5,
    kind: 'assign',
    icon: '👤',
    title: 'MOB-42 → Tran T. B',
    meta: 'Mobile App · Le C',
    source: 'backlog',
    when: 'yst 18:03',
    read: true,
    to: '/task/42',
  },
  {
    id: 6,
    kind: 'status',
    icon: '🔄',
    title: 'MOB-30 → Review',
    meta: 'Mobile App · Tran T. B',
    source: 'backlog',
    when: 'yst 09:20',
    read: true,
    to: '/task/30',
  },
  {
    id: 7,
    kind: 'task',
    icon: '📥',
    title: 'MOB-51 Thêm loading skeleton',
    meta: 'Mobile App',
    source: 'backlog',
    when: 'yst 14:02',
    read: true,
    to: '/task/51',
  },
]

export const useNotificationsStore = defineStore('notifications', {
  state: (): NotificationsState => ({
    items: PLACEHOLDER.map((n) => ({ ...n })),
  }),
  getters: {
    unreadCount(state): number {
      return state.items.filter((n) => !n.read).length
    },
    unread(state): AppNotification[] {
      return state.items.filter((n) => !n.read)
    },
    earlier(state): AppNotification[] {
      return state.items.filter((n) => n.read)
    },
  },
  actions: {
    markAllRead() {
      // TODO(backend): persist via mark_all_read_cmd.
      this.items = this.items.map((n) => ({ ...n, read: true }))
    },
  },
})
