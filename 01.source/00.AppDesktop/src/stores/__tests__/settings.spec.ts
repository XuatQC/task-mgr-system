import { describe, it, expect, vi, beforeEach } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'

const getSettings = vi.fn()
const setSetting = vi.fn().mockResolvedValue(undefined)
const clearCache = vi.fn().mockResolvedValue(3)
vi.mock('../../api/settings', () => ({
  getSettings: (...a: unknown[]) => getSettings(...a),
  setSetting: (...a: unknown[]) => setSetting(...a),
  clearCache: (...a: unknown[]) => clearCache(...a),
  openDataFolder: vi.fn().mockResolvedValue(undefined),
  dbInfo: vi.fn().mockResolvedValue({ path: '/x/tasks.db', size_bytes: 4096 }),
  backupDb: vi.fn().mockResolvedValue(undefined),
}))

import { useSettingsStore } from '../settings'

beforeEach(() => {
  setActivePinia(createPinia())
  getSettings.mockReset().mockResolvedValue({
    theme: 'dark', timezone: 'Asia/Tokyo', language: 'vi', poll_minutes: 30, tray_enabled: true,
  })
  setSetting.mockClear()
  document.documentElement.removeAttribute('data-theme')
})

describe('settings store', () => {
  it('load() lấy settings và áp data-theme lên <html>', async () => {
    const s = useSettingsStore()
    await s.load()
    expect(s.settings.theme).toBe('dark')
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark')
  })

  it('theme=system xoá attribute (để media query quyết định)', async () => {
    const s = useSettingsStore()
    await s.load()
    await s.setTheme('system')
    expect(document.documentElement.hasAttribute('data-theme')).toBe(false)
    expect(setSetting).toHaveBeenCalledWith('theme', 'system')
  })

  it('setPollMinutes persist dạng chuỗi', async () => {
    const s = useSettingsStore()
    await s.load()
    await s.setPollMinutes(45)
    expect(setSetting).toHaveBeenCalledWith('poll_minutes', '45')
    expect(s.settings.poll_minutes).toBe(45)
  })

  it('runClearCache trả về số task đã xoá', async () => {
    const s = useSettingsStore()
    await s.load()
    const n = await s.runClearCache(90)
    expect(n).toBe(3)
    expect(clearCache).toHaveBeenCalledWith(90)
  })
})
