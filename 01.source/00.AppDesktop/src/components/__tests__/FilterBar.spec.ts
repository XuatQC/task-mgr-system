import { mount } from '@vue/test-utils'
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import FilterBar from '../FilterBar.vue'
import { i18n } from '../../test/i18n'

describe('FilterBar', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  it('emit search sau debounce', async () => {
    const w = mount(FilterBar, { global: { plugins: [i18n] } })
    await w.find('input[type=search]').setValue('hello')
    expect(w.emitted('search')).toBeFalsy()
    vi.advanceTimersByTime(300)
    expect(w.emitted('search')![0]).toEqual(['hello'])
  })

  it('emit hideDone khi bật toggle', async () => {
    const w = mount(FilterBar, { global: { plugins: [i18n] } })
    await w.find('input[type=checkbox]').setValue(true)
    expect(w.emitted('hideDone')![0]).toEqual([true])
  })

  it('emit source khi chọn dropdown', async () => {
    const w = mount(FilterBar, { global: { plugins: [i18n] } })
    await w.find('select').setValue('github')
    expect(w.emitted('source')![0]).toEqual(['github'])
  })
})
