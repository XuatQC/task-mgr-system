import { mount, flushPromises } from '@vue/test-utils'
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { i18n } from '../../test/i18n'
import type { Task } from '../../types'

const listTasks = vi.fn()
const push = vi.fn()
vi.mock('../../api/tasks', () => ({
  listTasks: (...a: unknown[]) => listTasks(...a),
  listProjects: vi.fn().mockResolvedValue([]),
  createTodo: vi.fn().mockResolvedValue(1),
  setStatus: vi.fn().mockResolvedValue(undefined),
  deleteTodo: vi.fn().mockResolvedValue(undefined),
}))
vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))

import TaskTable from '../TaskTable.vue'
import { useTasksStore } from '../../stores/tasks'

function task(over: Partial<Task>): Task {
  return {
    id: 1, source: 'backlog', external_id: 'A-1', project_id: 1, title: 'title',
    description: null, url: null, status: 'open', relation: 'assigned', priority: null,
    due_date: null, completed_at: null, source_updated: null,
    issue_type: 'Task', category: null, milestone: null, version: null,
    assignee_id: null, assignee_name: null, status_native: 'Open', start_date: null,
    estimated_hours: null, actual_hours: null, parent_external_id: null,
    is_parent: false, has_attachments: false, extra_json: null,
    created_at: '', updated_at: '', ...over,
  }
}
function mountWith(project: { id: number; source: string; external_key: string; name: string; color: null }) {
  return mount(TaskTable, {
    props: { project: { ...project } },
    global: { plugins: [i18n] },
  })
}

describe('TaskTable', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    listTasks.mockReset()
    push.mockReset()
    localStorage.clear()
  })

  it('render phân trang 20/trang + pageinfo', async () => {
    listTasks.mockResolvedValue(Array.from({ length: 25 }, (_, i) => task({ id: i + 1, external_id: `A-${i + 1}` })))
    const w = mountWith({ id: 1, source: 'backlog', external_key: 'PROJ', name: 'P', color: null })
    await flushPromises()
    expect(w.findAll('tbody tr').length).toBe(20)
    expect(w.text()).toContain('1–20 / 25')
  })

  it('lọc theo nhóm trạng thái khi bấm chip', async () => {
    listTasks.mockResolvedValue([
      task({ id: 1, status_native: '処理中' }),
      task({ id: 2, external_id: 'A-2', status_native: '完了' }),
    ])
    const w = mountWith({ id: 1, source: 'backlog', external_key: 'PROJ', name: 'P', color: null })
    await flushPromises()
    const chip = w.findAll('.statusbar .sfilter').find((c) => c.text() === 'In Progress')!
    await chip.trigger('click')
    expect(w.findAll('tbody tr').length).toBe(1)
  })

  it('check-all chọn hết dòng trang hiện tại', async () => {
    listTasks.mockResolvedValue([task({ id: 1 }), task({ id: 2, external_id: 'A-2' })])
    const w = mountWith({ id: 1, source: 'backlog', external_key: 'PROJ', name: 'P', color: null })
    await flushPromises()
    await w.get('thead input[type=checkbox]').setValue(true)
    expect(w.findAll('tbody .c-check input:checked').length).toBe(2)
  })

  it('View Options bật cột Version', async () => {
    listTasks.mockResolvedValue([task({ id: 1, version: 'Ver2' })])
    const w = mountWith({ id: 1, source: 'backlog', external_key: 'PROJ', name: 'P', color: null })
    await flushPromises()
    expect(w.find('[data-col="version"]').exists()).toBe(false)
    await w.get('[data-test="view-options"]').trigger('click')
    await w.get('[data-test="opt-version"]').setValue(true)
    expect(w.find('[data-col="version"]').exists()).toBe(true)
  })

  it('ẩn cột theo nguồn (GitHub không có cột Ưu tiên)', async () => {
    listTasks.mockResolvedValue([task({ id: 1, source: 'github' })])
    const w = mountWith({ id: 1, source: 'github', external_key: 'owner/repo', name: 'P', color: null })
    await flushPromises()
    expect(w.find('[data-col="priority"]').exists()).toBe(false)
  })

  it('click dòng điều hướng /task/:id', async () => {
    listTasks.mockResolvedValue([task({ id: 9 })])
    const w = mountWith({ id: 1, source: 'backlog', external_key: 'PROJ', name: 'P', color: null })
    await flushPromises()
    await w.get('tbody tr').trigger('click')
    expect(push).toHaveBeenCalledWith('/task/9')
  })

  it('Batch translate: disabled khi selection có nguồn ngoài Backlog', async () => {
    listTasks.mockResolvedValue([
      task({ id: 1, source: 'backlog' }),
      task({ id: 2, external_id: 'A-2', source: 'github' }),
    ])
    const w = mountWith({ id: 1, source: 'backlog', external_key: 'PROJ', name: 'P', color: null })
    await flushPromises()
    const store = useTasksStore()
    store.setSelectAll([1, 2], true)
    await flushPromises()
    expect(w.get('[data-test="batch-translate"]').attributes('disabled')).toBeDefined()
  })

  it('Batch translate: xác nhận → gọi store.batchTranslate', async () => {
    listTasks.mockResolvedValue([task({ id: 1, source: 'backlog' })])
    const w = mountWith({ id: 1, source: 'backlog', external_key: 'PROJ', name: 'P', color: null })
    await flushPromises()
    const store = useTasksStore()
    const spy = vi.spyOn(store, 'batchTranslate').mockResolvedValue({ ok: 1, failed: 0, locked: false })
    store.setSelectAll([1], true)
    await flushPromises()
    await w.get('[data-test="batch-translate"]').trigger('click')
    await w.get('[data-test="batch-confirm-ok"]').trigger('click')
    await flushPromises()
    expect(spy).toHaveBeenCalledTimes(1)
  })
})
