import dayjs from 'dayjs'

/**
 * Shared date/time formatting. Everything is rendered in the machine's LOCAL
 * timezone (dayjs uses the runtime's local zone by default).
 */

const DATETIME_FMT = 'YYYY-MM-DD HH:mm:ss'
const DATE_FMT = 'YYYY-MM-DD'

/** Full local timestamp `YYYY-MM-DD HH:mm:ss`. Returns `fallback` when the
 *  value is null/empty/unparseable. */
export function formatDateTime(value: string | number | Date | null | undefined, fallback = '—'): string {
  if (value == null || value === '') return fallback
  const d = dayjs(value)
  return d.isValid() ? d.format(DATETIME_FMT) : fallback
}

/** Local date only `YYYY-MM-DD`. */
export function formatDate(value: string | number | Date | null | undefined, fallback = '—'): string {
  if (value == null || value === '') return fallback
  const d = dayjs(value)
  return d.isValid() ? d.format(DATE_FMT) : fallback
}
