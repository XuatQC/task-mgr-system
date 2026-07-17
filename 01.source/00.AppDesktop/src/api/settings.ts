import { invoke } from '@tauri-apps/api/core'
import type { AppSettings, DbInfo, SettingKey } from '../types'

export const getSettings = () => invoke<AppSettings>('get_settings_cmd')

export const setSetting = (key: SettingKey, value: string) =>
  invoke<void>('set_setting_cmd', { key, value })

export const openDataFolder = () => invoke<void>('open_data_folder_cmd')

export const dbInfo = () => invoke<DbInfo>('db_info_cmd')

export const backupDb = (destPath: string) =>
  invoke<void>('backup_db_cmd', { destPath })

export const clearCache = (days: number) =>
  invoke<number>('clear_cache_cmd', { days })
