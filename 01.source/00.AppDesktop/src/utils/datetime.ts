import dayjs from 'dayjs'
import utc from 'dayjs/plugin/utc'
import timezone from 'dayjs/plugin/timezone'

dayjs.extend(utc)
dayjs.extend(timezone)

const DATETIME_FMT = 'YYYY-MM-DD HH:mm:ss'
const DATE_FMT = 'YYYY-MM-DD'
let defaultTz = 'Asia/Tokyo'

/** Set the app-wide default timezone (called by the settings store on boot/change). */
export function setDefaultTimezone(tz: string): void {
  defaultTz = tz
}

export function formatDateTime(value: string | number | Date | null | undefined, fallback = '—'): string {
  if (value == null || value === '') return fallback
  const d = dayjs(value)
  if (!d.isValid()) return fallback
  try {
    return d.tz(defaultTz).format(DATETIME_FMT)
  } catch {
    return fallback
  }
}

export function formatDate(value: string | number | Date | null | undefined, fallback = '—'): string {
  if (value == null || value === '') return fallback
  const d = dayjs(value)
  if (!d.isValid()) return fallback
  try {
    return d.tz(defaultTz).format(DATE_FMT)
  } catch {
    return fallback
  }
}
