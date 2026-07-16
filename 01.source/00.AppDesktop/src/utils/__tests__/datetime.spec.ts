import { describe, it, expect, beforeEach } from 'vitest'
import { formatDateTime, setDefaultTimezone } from '../datetime'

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
})
