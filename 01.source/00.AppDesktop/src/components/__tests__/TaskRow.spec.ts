import { mount } from '@vue/test-utils'
import { describe, it, expect } from 'vitest'
import TaskRow from '../TaskRow.vue'
const task = { id:1, source:'manual', external_id:null, project_id:null, title:'Gọi khách',
  description:null, url:null, status:'open', relation:'manual', priority:'high',
  due_date:null, completed_at:null, source_updated:null, created_at:'', updated_at:'' }
describe('TaskRow', () => {
  it('hiển thị title và phát sự kiện toggle khi bấm checkbox', async () => {
    const w = mount(TaskRow, { props: { task } })
    expect(w.text()).toContain('Gọi khách')
    await w.get('input[type=checkbox]').setValue(true)
    expect(w.emitted('toggle')).toBeTruthy()
    expect(w.emitted('toggle')![0]).toEqual([1, 'open'])
  })

  it('hiển thị chip dự án và badge nguồn', () => {
    const w = mount(TaskRow, {
      props: { task: { ...task, source: 'github', project_id: 5 }, projectName: 'owner/repo' },
    })
    expect(w.text()).toContain('owner/repo')
    expect(w.find('[data-test=source-badge]').text().toLowerCase()).toContain('github')
  })

  it('gạch ngang khi done', () => {
    const w = mount(TaskRow, { props: { task: { ...task, status: 'done' } } })
    expect(w.find('[data-test=title]').classes()).toContain('done')
  })
})
