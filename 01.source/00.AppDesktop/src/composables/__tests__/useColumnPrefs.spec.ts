import { describe, it, expect, beforeEach } from 'vitest'
import { nextTick } from 'vue'
import { useColumnPrefs } from '../useColumnPrefs'

describe('useColumnPrefs', () => {
  beforeEach(() => localStorage.clear())

  it('mặc định mọi cột tuỳ chọn tắt', () => {
    const { prefs } = useColumnPrefs()
    expect(prefs.version).toBe(false)
    expect(prefs.bugClass).toBe(false)
  })

  it('đọc lại giá trị đã lưu từ localStorage', () => {
    localStorage.setItem('taskTable.columns', JSON.stringify({ version: true }))
    const { prefs } = useColumnPrefs()
    expect(prefs.version).toBe(true)
  })

  it('toggle bật cột và ghi localStorage', async () => {
    const { prefs, toggle } = useColumnPrefs()
    toggle('milestone')
    expect(prefs.milestone).toBe(true)
    await nextTick()
    const saved = JSON.parse(localStorage.getItem('taskTable.columns')!)
    expect(saved.milestone).toBe(true)
  })
})
