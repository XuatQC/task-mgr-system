import { describe, it, expect, vi, beforeEach } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'
import type { Task } from '../../types'

const setStatus = vi.fn().mockResolvedValue(undefined)
const listTasks = vi.fn()
vi.mock('../../api/tasks', () => ({
  listTasks: (...a: unknown[]) => listTasks(...a),
  listProjects: vi.fn().mockResolvedValue([]),
  createTodo: vi.fn().mockResolvedValue(1),
  setStatus: (...a: unknown[]) => setStatus(...a),
  deleteTodo: vi.fn().mockResolvedValue(undefined),
}))

const getBacklogIssue = vi.fn()
const translateTexts = vi.fn()
const submitBacklogTranslation = vi.fn()
vi.mock('../../api/backlog', () => ({
  getBacklogIssue: (...a: unknown[]) => getBacklogIssue(...a),
  translateTexts: (...a: unknown[]) => translateTexts(...a),
  submitBacklogTranslation: (...a: unknown[]) => submitBacklogTranslation(...a),
}))

import { useTasksStore } from '../tasks'

function issuePayload(summary: string) {
  return {
    detail: {
      issue_key: 'A', summary, description: 'Desc', status: '',
      project_id: 1, assignee_id: null, assignee_name: null, url: '',
    },
    comments: [],
  }
}

function task(over: Partial<Task>): Task {
  return {
    id: 1, source: 'backlog', external_id: 'A-1', project_id: 1, title: 'title',
    description: null, url: null, status: 'open', relation: 'assigned', priority: null,
    due_date: null, completed_at: null, source_updated: null,
    issue_type: null, category: null, milestone: null, version: null,
    assignee_id: null, assignee_name: null, status_native: null, start_date: null,
    estimated_hours: null, actual_hours: null, parent_external_id: null,
    is_parent: false, has_attachments: false, extra_json: null,
    created_at: '', updated_at: '', ...over,
  }
}

describe('tasks store — màn danh sách', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    listTasks.mockReset()
    setStatus.mockClear()
    getBacklogIssue.mockReset()
    translateTexts.mockReset()
    submitBacklogTranslation.mockReset()
  })

  it('loadProjectTasks tải theo project_id, reset page & selection', async () => {
    listTasks.mockResolvedValue([task({ id: 1 }), task({ id: 2, external_id: 'A-2' })])
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    expect(listTasks.mock.calls.at(-1)![0]).toEqual({ project_id: 1 })
    expect(s.tasks.length).toBe(2)
    expect(s.page).toBe(1)
    expect(s.selectedIds).toEqual([])
  })

  it('listOptions suy ra từ tasks đã tải', async () => {
    listTasks.mockResolvedValue([
      task({ id: 1, issue_type: 'Bug', milestone: 'S12' }),
      task({ id: 2, issue_type: 'Task', milestone: 'S12' }),
    ])
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    expect(s.listOptions.types).toEqual(['Bug', 'Task'])
    expect(s.listOptions.milestones).toEqual(['S12'])
  })

  it('setStatusGroup lọc + reset page=1', async () => {
    listTasks.mockResolvedValue([
      task({ id: 1, status_native: '処理中' }),
      task({ id: 2, external_id: 'A-2', status_native: '完了' }),
    ])
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    s.setPage(1)
    s.setStatusGroup('in_progress')
    expect(s.page).toBe(1)
    expect(s.listFiltered.map((t) => t.id)).toEqual([1])
  })

  it('phân trang 20/trang', async () => {
    listTasks.mockResolvedValue(Array.from({ length: 25 }, (_, i) => task({ id: i + 1, external_id: `A-${i + 1}` })))
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    expect(s.listTotalPages).toBe(2)
    expect(s.listPaged.length).toBe(20)
    s.setPage(2)
    expect(s.listPaged.length).toBe(5)
  })

  it('selection + canBatchTranslate (chỉ Backlog)', async () => {
    listTasks.mockResolvedValue([
      task({ id: 1, source: 'backlog' }),
      task({ id: 2, external_id: 'A-2', source: 'github' }),
    ])
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    s.toggleSelect(1)
    expect(s.canBatchTranslate).toBe(true)
    s.toggleSelect(2)
    expect(s.canBatchTranslate).toBe(false)
    s.clearSelection()
    expect(s.selectedIds).toEqual([])
  })

  it('batchSetStatus lặp setStatus rồi reload', async () => {
    listTasks.mockResolvedValue([task({ id: 1 }), task({ id: 2, external_id: 'A-2' })])
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    s.setSelectAll([1, 2], true)
    await s.batchSetStatus('done')
    expect(setStatus).toHaveBeenCalledTimes(2)
    expect(setStatus).toHaveBeenCalledWith(1, 'done')
    expect(setStatus).toHaveBeenCalledWith(2, 'done')
    expect(s.selectedIds).toEqual([])
  })

  it('batchTranslate: dịch title+description rồi submit từng issue Backlog đã chọn', async () => {
    listTasks.mockResolvedValue([task({ id: 1 }), task({ id: 2, external_id: 'A-2' })])
    getBacklogIssue.mockImplementation((id: number) => Promise.resolve(issuePayload('Title ' + id)))
    translateTexts.mockResolvedValue([
      { id: 'title', translated: 'Tiêu đề' },
      { id: 'desc', translated: 'Mô tả' },
    ])
    submitBacklogTranslation.mockResolvedValue(undefined)
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    s.setSelectAll([1, 2], true)
    const res = await s.batchTranslate()
    expect(res).toEqual({ ok: 2, failed: 0, locked: false })
    expect(getBacklogIssue).toHaveBeenCalledTimes(2)
    expect(submitBacklogTranslation).toHaveBeenCalledTimes(2)
    // new_title assembled từ title gốc + bản dịch; description đi vào comments.
    const p0 = submitBacklogTranslation.mock.calls[0][0]
    expect(p0.task_id).toBe(1)
    expect(p0.new_title).toBe('Title 1 / Tiêu đề')
    expect(p0.comments).toEqual(['Mô tả'])
    expect(p0.assignee_id).toBeNull()
    expect(p0.notified_user_ids).toEqual([])
    expect(s.selectedIds).toEqual([])
  })

  it('batchTranslate: per-item isolation — 1 issue lỗi không chặn issue khác', async () => {
    listTasks.mockResolvedValue([task({ id: 1 }), task({ id: 2, external_id: 'A-2' })])
    getBacklogIssue.mockImplementation((id: number) =>
      id === 1 ? Promise.reject(new Error('boom')) : Promise.resolve(issuePayload('T2')))
    translateTexts.mockResolvedValue([{ id: 'title', translated: 'X' }])
    submitBacklogTranslation.mockResolvedValue(undefined)
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    s.setSelectAll([1, 2], true)
    const res = await s.batchTranslate()
    expect(res.ok).toBe(1)
    expect(res.failed).toBe(1)
    expect(res.locked).toBe(false)
    expect(submitBacklogTranslation).toHaveBeenCalledTimes(1)
  })

  it('batchTranslate: gặp Locked → dừng, không submit, báo locked=true', async () => {
    listTasks.mockResolvedValue([task({ id: 1 }), task({ id: 2, external_id: 'A-2' })])
    getBacklogIssue.mockRejectedValue(new Error('Locked'))
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    s.setSelectAll([1, 2], true)
    const res = await s.batchTranslate()
    expect(res.locked).toBe(true)
    expect(submitBacklogTranslation).not.toHaveBeenCalled()
  })

  it('batchTranslate: chỉ xử lý task Backlog (bỏ qua nguồn khác)', async () => {
    listTasks.mockResolvedValue([
      task({ id: 1, source: 'backlog' }),
      task({ id: 2, external_id: 'A-2', source: 'github' }),
    ])
    getBacklogIssue.mockResolvedValue(issuePayload('T'))
    translateTexts.mockResolvedValue([{ id: 'title', translated: 'X' }])
    submitBacklogTranslation.mockResolvedValue(undefined)
    const s = useTasksStore()
    await s.loadProjectTasks(1)
    s.setSelectAll([1, 2], true)
    const res = await s.batchTranslate()
    expect(res.ok).toBe(1)
    expect(getBacklogIssue).toHaveBeenCalledTimes(1)
    expect(getBacklogIssue).toHaveBeenCalledWith(1)
  })
})
