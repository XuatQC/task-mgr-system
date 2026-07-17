import { invoke } from '@tauri-apps/api/core'

export interface SyncStatus {
  source: string
  enabled: boolean
  last_synced_at: string | null
  last_error: string | null
}

export const syncNow = () => invoke<void>('sync_now_cmd')
export const getSyncStatus = () => invoke<SyncStatus[]>('get_sync_status_cmd')
