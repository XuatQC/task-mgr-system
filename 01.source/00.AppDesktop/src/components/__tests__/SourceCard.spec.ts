import { mount } from '@vue/test-utils'
import { describe, it, expect } from 'vitest'
import SourceCard from '../SourceCard.vue'
import { i18n } from '../../test/i18n'

describe('SourceCard (backlog)', () => {
  it('render field spaceUrl + apiKey', () => {
    const w = mount(SourceCard, {
      props: { source: 'backlog' },
      global: { plugins: [i18n] },
    })
    expect(w.find('[data-test=field-space_url]').exists()).toBe(true)
    expect(w.find('[data-test=field-api_key]').exists()).toBe(true)
  })

  it('emit save với payload đúng khi bấm Lưu', async () => {
    const w = mount(SourceCard, {
      props: { source: 'backlog', enabled: true },
      global: { plugins: [i18n] },
    })
    await w.find('[data-test=field-space_url]').setValue('x.backlog.com')
    await w.find('[data-test=field-api_key]').setValue('secret-key')
    await w.find('[data-test=save]').trigger('click')
    const payload = w.emitted('save')![0][0] as any
    expect(payload.source).toBe('backlog')
    expect(payload.enabled).toBe(true)
    expect(payload.secret).toBe('secret-key')
    expect(JSON.parse(payload.config_json).space_url).toBe('x.backlog.com')
  })

  it('emit test khi các trường bắt buộc đã điền', async () => {
    const w = mount(SourceCard, {
      props: { source: 'backlog' },
      global: { plugins: [i18n] },
    })
    await w.find('[data-test=field-space_url]').setValue('x.backlog.com')
    await w.find('[data-test=field-api_key]').setValue('secret-key')
    await w.find('[data-test=test]').trigger('click')
    expect(w.emitted('test')).toBeTruthy()
    expect(w.find('[data-test=validation-error]').exists()).toBe(false)
  })

  it('hiện lỗi và không emit test khi thiếu trường bắt buộc', async () => {
    const w = mount(SourceCard, {
      props: { source: 'backlog' },
      global: { plugins: [i18n] },
    })
    await w.find('[data-test=test]').trigger('click')
    expect(w.emitted('test')).toBeFalsy()
    expect(w.find('[data-test=validation-error]').text()).toContain('URL không gian')
  })

  it('báo secret đã lưu bằng placeholder khi hasSecret=true', () => {
    const w = mount(SourceCard, {
      props: { source: 'backlog', hasSecret: true, config: { space_url: 'x.backlog.com' } },
      global: { plugins: [i18n] },
    })
    const input = w.find('[data-test=field-api_key]')
    expect(input.attributes('placeholder')).toBeTruthy()
  })

  it('không bắt nhập lại api_key khi đã lưu (hasSecret=true)', async () => {
    const w = mount(SourceCard, {
      props: { source: 'backlog', hasSecret: true, config: { space_url: 'x.backlog.com' } },
      global: { plugins: [i18n] },
    })
    // ô api_key để trống nhưng key đã lưu → vẫn cho test
    await w.find('[data-test=test]').trigger('click')
    expect(w.emitted('test')).toBeTruthy()
    expect(w.find('[data-test=validation-error]').exists()).toBe(false)
  })

  it('lưu với ô secret trống thì gửi secret=null (giữ nguyên key đã lưu)', async () => {
    const w = mount(SourceCard, {
      props: { source: 'backlog', hasSecret: true, config: { space_url: 'x.backlog.com' } },
      global: { plugins: [i18n] },
    })
    await w.find('[data-test=save]').trigger('click')
    const payload = w.emitted('save')![0][0] as any
    expect(payload.secret).toBeNull()
    expect(JSON.parse(payload.config_json).space_url).toBe('x.backlog.com')
  })
})
