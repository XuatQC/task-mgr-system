import { mount } from '@vue/test-utils'
import { describe, it, expect } from 'vitest'
import ProjectSidebar from '../ProjectSidebar.vue'
import { i18n } from '../../test/i18n'

describe('ProjectSidebar', () => {
  it('render "Tất cả" + danh sách project, emit select khi click', async () => {
    const projects = [
      { id: 1, source: 'backlog', external_key: 'PROJ', name: 'Project A', color: null },
    ]
    const counts = { 1: 3 }
    const w = mount(ProjectSidebar, {
      props: { projects, counts, selected: null },
      global: { plugins: [i18n] },
    })
    expect(w.text()).toContain('Project A')
    expect(w.text()).toContain('3')
    await w.findAll('[data-test=project-item]')[0].trigger('click')
    expect(w.emitted('select')![0]).toEqual([1])
  })
})
