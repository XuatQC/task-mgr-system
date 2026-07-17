import { describe, it, expect } from 'vitest'
import {
  matchStatusGroup, filterTasks, deriveOptions, parseExtra, bugClass, bugCause,
  statusPillClass, issueTypeClass, columnVisible, optionalColumnsForSource,
  srcAbbr, initials, statusLabel,
  type ListFilter,
} from '../taskTable'
import type { Task } from '../../types'

function task(over: Partial<Task>): Task {
  return {
    id: 1, source: 'backlog', external_id: 'PROJ-1', project_id: 1,
    title: 'title', description: null, url: null, status: 'open', relation: 'assigned',
    priority: null, due_date: null, completed_at: null, source_updated: null,
    issue_type: null, category: null, milestone: null, version: null,
    assignee_id: null, assignee_name: null, status_native: null, start_date: null,
    estimated_hours: null, actual_hours: null, parent_external_id: null,
    is_parent: false, has_attachments: false, extra_json: null,
    created_at: '', updated_at: '', ...over,
  }
}
const baseFilter: ListFilter = {
  statusGroup: 'all', subtaskMode: 'all', type: null, category: null,
  milestone: null, assignee: null, keyword: '',
}

describe('matchStatusGroup', () => {
  it('khớp nhóm theo status_native', () => {
    expect(matchStatusGroup(task({ status_native: '処理中' }), 'in_progress')).toBe(true)
    expect(matchStatusGroup(task({ status_native: 'Review' }), 'review')).toBe(true)
    expect(matchStatusGroup(task({ status_native: '完了' }), 'closed')).toBe(true)
  })
  it('not_closed loại nhóm closed', () => {
    expect(matchStatusGroup(task({ status_native: '完了' }), 'not_closed')).toBe(false)
    expect(matchStatusGroup(task({ status_native: '処理中' }), 'not_closed')).toBe(true)
    expect(matchStatusGroup(task({ status: 'archived', status_native: null }), 'not_closed')).toBe(false)
  })
  it('fallback theo internal status khi native null', () => {
    expect(matchStatusGroup(task({ status: 'open', status_native: null }), 'open')).toBe(true)
    expect(matchStatusGroup(task({ status: 'archived', status_native: null }), 'closed')).toBe(true)
  })
})

describe('filterTasks', () => {
  const tasks = [
    task({ id: 1, external_id: 'A-1', issue_type: 'Bug', status_native: '処理中', category: 'Auth, Login' }),
    task({ id: 2, external_id: 'A-2', issue_type: 'Task', status_native: '完了', parent_external_id: 'A-1' }),
    task({ id: 3, external_id: 'A-3', issue_type: 'Task', status_native: 'Review', assignee_id: '7' }),
  ]
  it('lọc theo status group', () => {
    expect(filterTasks(tasks, { ...baseFilter, statusGroup: 'in_progress' }).map((t) => t.id)).toEqual([1])
  })
  it('hide-subtask loại task có parent', () => {
    expect(filterTasks(tasks, { ...baseFilter, subtaskMode: 'hide-subtask' }).map((t) => t.id)).toEqual([1, 3])
  })
  it('parent-only chỉ giữ task được tham chiếu làm cha', () => {
    expect(filterTasks(tasks, { ...baseFilter, subtaskMode: 'parent-only' }).map((t) => t.id)).toEqual([1])
  })
  it('lọc theo type / category / assignee / keyword', () => {
    expect(filterTasks(tasks, { ...baseFilter, type: 'Bug' }).map((t) => t.id)).toEqual([1])
    expect(filterTasks(tasks, { ...baseFilter, category: 'Login' }).map((t) => t.id)).toEqual([1])
    expect(filterTasks(tasks, { ...baseFilter, assignee: '7' }).map((t) => t.id)).toEqual([3])
    expect(filterTasks(tasks, { ...baseFilter, keyword: 'a-2' }).map((t) => t.id)).toEqual([2])
  })
})

describe('deriveOptions', () => {
  it('gộp option từ dữ liệu thực', () => {
    const o = deriveOptions([
      task({ issue_type: 'Bug', category: 'Auth, Login', milestone: 'Sprint 12', assignee_id: '7', assignee_name: '田中' }),
      task({ issue_type: 'Task', category: 'Auth', milestone: 'Sprint 12', assignee_id: '8', assignee_name: 'Le C' }),
    ])
    expect(o.types).toEqual(['Bug', 'Task'])
    expect(o.categories).toEqual(['Auth', 'Login'])
    expect(o.milestones).toEqual(['Sprint 12'])
    expect(o.assignees).toEqual([{ id: '8', name: 'Le C' }, { id: '7', name: '田中' }])
  })
})

describe('extra_json + custom fields', () => {
  const t = task({
    extra_json: JSON.stringify({
      resolution: '対応済み', creator: '佐藤',
      custom_fields: [{ name: '不具合分類', value: 'Thiếu kỹ thuật' }, { name: '不具合原因', value: 'edge-case' }],
    }),
  })
  it('parseExtra đọc resolution/creator', () => {
    expect(parseExtra(t).resolution).toBe('対応済み')
    expect(parseExtra(t).creator).toBe('佐藤')
  })
  it('bugClass/bugCause khớp custom field theo tên', () => {
    expect(bugClass(t)).toBe('Thiếu kỹ thuật')
    expect(bugCause(t)).toBe('edge-case')
  })
  it('extra_json null → rỗng, không ném lỗi', () => {
    expect(parseExtra(task({})).customFields).toEqual([])
    expect(bugClass(task({}))).toBe('')
  })
})

describe('css helpers', () => {
  it('statusPillClass theo native/internal', () => {
    expect(statusPillClass(task({ status_native: '処理中' }))).toBe('prog')
    expect(statusPillClass(task({ status_native: null, status: 'done' }))).toBe('done')
  })
  it('issueTypeClass', () => {
    expect(issueTypeClass('Bug')).toBe('bug')
    expect(issueTypeClass('Feature')).toBe('feat')
    expect(issueTypeClass('Task')).toBe('task')
    expect(issueTypeClass('Chore')).toBe('other')
  })
})

describe('helper chia sẻ (Plan 3 import lại)', () => {
  it('srcAbbr theo bảng chuẩn', () => {
    expect(srcAbbr('github')).toBe('GH')
    expect(srcAbbr('backlog')).toBe('BL')
    expect(srcAbbr('google')).toBe('GG')
    expect(srcAbbr('jira')).toBe('JI')
  })
  it('initials xử lý đa từ & rỗng', () => {
    expect(initials('Nguyen V. A')).toBe('NV')
    expect(initials('田中')).toBe('田中')
    expect(initials(null)).toBe('?')
  })
  it('statusLabel dùng i18n key qua hàm t', () => {
    const t = (k: string) => k
    expect(statusLabel('done', t)).toBe('project.doneStatus')
    expect(statusLabel('archived', t)).toBe('project.statusClosed')
    expect(statusLabel('open', t)).toBe('project.open')
  })
})

describe('columnVisible / optionalColumnsForSource', () => {
  it('ẩn cột không áp dụng cho nguồn', () => {
    expect(columnVisible('priority', 'github', {})).toBe(false)
    expect(columnVisible('subject', 'github', {})).toBe(true)
    expect(columnVisible('category', 'google', {})).toBe(false)
  })
  it('cột tuỳ chọn phụ thuộc View Options', () => {
    expect(columnVisible('version', 'backlog', { version: false })).toBe(false)
    expect(columnVisible('version', 'backlog', { version: true })).toBe(true)
    expect(columnVisible('milestone', 'github', { milestone: true })).toBe(true)
  })
  it('optionalColumnsForSource lọc theo nguồn', () => {
    expect(optionalColumnsForSource('backlog')).toContain('bugClass')
    expect(optionalColumnsForSource('google')).not.toContain('bugClass')
  })
})
