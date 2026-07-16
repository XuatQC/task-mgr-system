import { defineStore } from 'pinia'
import {
  getSettings, setSetting, openDataFolder, dbInfo, backupDb, clearCache,
} from '../api/settings'
import type { AppSettings, DbInfo } from '../types'
import i18n from '../i18n'
import { setDefaultTimezone } from '../utils/datetime'

const DEFAULTS: AppSettings = {
  theme: 'system', timezone: 'Asia/Tokyo', language: 'ja', poll_minutes: 15, tray_enabled: true,
}

function applyTheme(theme: AppSettings['theme']) {
  const el = document.documentElement
  if (theme === 'system') el.removeAttribute('data-theme')
  else el.setAttribute('data-theme', theme)
}
function applyLanguage(lang: AppSettings['language']) {
  // @ts-expect-error vue-i18n global locale ref
  i18n.global.locale.value = lang
  try { localStorage.setItem('locale', lang) } catch { /* ignore */ }
}

export const useSettingsStore = defineStore('settings', {
  state: () => ({ settings: { ...DEFAULTS } as AppSettings, dbPath: '', dbSize: 0 }),
  actions: {
    applyAll() {
      applyTheme(this.settings.theme)
      applyLanguage(this.settings.language)
      setDefaultTimezone(this.settings.timezone)
    },
    async load() {
      try { this.settings = await getSettings() } catch { this.settings = { ...DEFAULTS } }
      this.applyAll()
    },
    async setTheme(theme: AppSettings['theme']) {
      this.settings.theme = theme
      applyTheme(theme)
      await setSetting('theme', theme)
    },
    async setLanguage(language: AppSettings['language']) {
      this.settings.language = language
      applyLanguage(language)
      await setSetting('language', language)
    },
    async setTimezone(tz: string) {
      this.settings.timezone = tz
      setDefaultTimezone(tz)
      await setSetting('timezone', tz)
    },
    async setPollMinutes(n: number) {
      this.settings.poll_minutes = n
      await setSetting('poll_minutes', String(n))
    },
    async setTrayEnabled(on: boolean) {
      this.settings.tray_enabled = on
      await setSetting('tray_enabled', String(on))
    },
    async loadDbInfo() {
      const info: DbInfo = await dbInfo()
      this.dbPath = info.path
      this.dbSize = info.size_bytes
    },
    async openFolder() { await openDataFolder() },
    async backup(destPath: string) { await backupDb(destPath) },
    async runClearCache(days: number) { return await clearCache(days) },
  },
})
