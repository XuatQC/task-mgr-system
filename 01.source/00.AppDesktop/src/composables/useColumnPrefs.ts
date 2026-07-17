import { reactive, watch } from 'vue'
import { OPTIONAL_COLUMNS } from '../utils/taskTable'

const STORAGE_KEY = 'taskTable.columns'

/** Bật/tắt các cột tuỳ chọn của TaskTable, lưu bền vào localStorage. */
export function useColumnPrefs(): { prefs: Record<string, boolean>; toggle: (col: string) => void } {
  const prefs = reactive<Record<string, boolean>>({})
  for (const c of OPTIONAL_COLUMNS) prefs[c] = false
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw) {
      const saved = JSON.parse(raw) as Record<string, boolean>
      for (const c of OPTIONAL_COLUMNS) if (typeof saved[c] === 'boolean') prefs[c] = saved[c]
    }
  } catch {
    // localStorage không khả dụng — bỏ qua.
  }
  watch(
    prefs,
    (v) => {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(v))
      } catch {
        // bỏ qua
      }
    },
    { deep: true },
  )
  function toggle(col: string): void {
    prefs[col] = !prefs[col]
  }
  return { prefs, toggle }
}
