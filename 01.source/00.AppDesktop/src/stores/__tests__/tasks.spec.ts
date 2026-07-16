import { describe, it, expect, vi, beforeEach } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'

const setStatus = vi.fn()
const listTasks = vi.fn().mockResolvedValue([])
vi.mock('../../api/tasks', () => ({
  listTasks: (...args: unknown[]) => listTasks(...args),
  listProjects: vi.fn().mockResolvedValue([]),
  createTodo: vi.fn().mockResolvedValue(1),
  setStatus: (...args: unknown[]) => setStatus(...args),
  deleteTodo: vi.fn().mockResolvedValue(undefined),
}))

import { useTasksStore } from '../tasks'

describe('tasks store toggleDone', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    setStatus.mockReset()
    setStatus.mockResolvedValue(undefined)
    listTasks.mockClear()
    listTasks.mockResolvedValue([])
  })

  it('open -> done', async () => {
    const store = useTasksStore()
    await store.toggleDone(1, 'open')
    expect(setStatus).toHaveBeenCalledWith(1, 'done')
  })

  it('done -> open', async () => {
    const store = useTasksStore()
    await store.toggleDone(2, 'done')
    expect(setStatus).toHaveBeenCalledWith(2, 'open')
  })
})

describe('tasks store tab -> filter', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    listTasks.mockClear()
    listTasks.mockResolvedValue([])
  })

  it('setTab watching gửi filter relation=watching, status=open', async () => {
    const store = useTasksStore()
    await store.setTab('watching')
    const sent = listTasks.mock.calls.at(-1)![0]
    expect(sent.relation).toBe('watching')
    expect(sent.status).toBe('open')
  })

  it('setTab closed gửi status=archived', async () => {
    const store = useTasksStore()
    await store.setTab('closed')
    const sent = listTasks.mock.calls.at(-1)![0]
    expect(sent.status).toBe('archived')
  })
})
