/**
 * Fixed 8-color chip palette. Kept as an explicit list (not derived from
 * theme.css tokens) so `chipColor()` is deterministic and unit-testable.
 */
export const CHIP_COLORS = [
  '#4caf50',
  '#2196f3',
  '#ff9800',
  '#9c27b0',
  '#e91e63',
  '#00bcd4',
  '#795548',
  '#607d8b',
] as const

/** Deterministically map any key (e.g. project_id) to a chip color. */
export function chipColor(key: string | number): string {
  const s = String(key)
  let h = 0
  for (let i = 0; i < s.length; i++) {
    h = (h * 31 + s.charCodeAt(i)) >>> 0
  }
  return CHIP_COLORS[h % CHIP_COLORS.length]
}
