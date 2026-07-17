import { mount, flushPromises } from '@vue/test-utils'
import { describe, it, expect, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

vi.mock('../../api/auth', () => ({
  isInitialized: vi.fn().mockResolvedValue(false),
  isUnlocked: vi.fn().mockResolvedValue(false),
  setupPassword: vi.fn().mockResolvedValue(undefined),
  unlock: vi.fn().mockResolvedValue(undefined),
}))

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: vi.fn() }),
}))

import UnlockView from '../UnlockView.vue'
import { i18n } from '../../test/i18n'

describe('UnlockView (chưa khởi tạo)', () => {
  it('hiển thị form tạo mật khẩu với 2 ô password + nút create', async () => {
    setActivePinia(createPinia())
    const w = mount(UnlockView, { global: { plugins: [i18n] } })
    await flushPromises()
    expect(w.findAll('input[type=password]')).toHaveLength(2)
    expect(w.find('button[type=submit]').text()).toBe(i18n.global.t('unlock.create'))
  })
})
