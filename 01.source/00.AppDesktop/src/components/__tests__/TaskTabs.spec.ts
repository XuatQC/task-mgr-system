import { mount } from '@vue/test-utils'
import { describe, it, expect } from 'vitest'
import TaskTabs from '../TaskTabs.vue'
import { i18n } from '../../test/i18n'

describe('TaskTabs', () => {
  it('emit change khi click tab', async () => {
    const w = mount(TaskTabs, {
      props: { modelValue: 'mine' },
      global: { plugins: [i18n] },
    })
    await w.findAll('[data-test=tab]')[1].trigger('click')
    expect(w.emitted('change')![0]).toEqual(['watching'])
  })
})
