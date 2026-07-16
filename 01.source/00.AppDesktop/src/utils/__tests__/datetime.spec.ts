import { describe, it, expect, beforeEach } from 'vitest'
import { formatDate, formatDateTime, setDefaultTimezone } from '../datetime'

describe('datetime timezone', () => {
  beforeEach(() => setDefaultTimezone('Asia/Tokyo'))

  it('render theo Asia/Tokyo (UTC+9)', () => {
    // 2026-01-01T00:00:00Z -> 09:00 JST
    expect(formatDateTime('2026-01-01T00:00:00Z')).toBe('2026-01-01 09:00:00')
  })

  it('đổi tz sang UTC ảnh hưởng format', () => {
    setDefaultTimezone('UTC')
    expect(formatDateTime('2026-01-01T00:00:00Z')).toBe('2026-01-01 00:00:00')
  })

  it('giá trị null trả fallback', () => {
    expect(formatDateTime(null)).toBe('—')
  })

  it('tz không hợp lệ trả fallback thay vì throw', () => {
    setDefaultTimezone('Not/AZone')
    expect(formatDateTime('2026-01-01T00:00:00Z')).toBe('—')
  })

  it('formatDate áp dụng tz (boundary sang ngày hôm sau)', () => {
    // 2026-01-01T23:00:00Z + 9h -> 2026-01-02 08:00 JST
    expect(formatDate('2026-01-01T23:00:00Z')).toBe('2026-01-02')
  })
})
