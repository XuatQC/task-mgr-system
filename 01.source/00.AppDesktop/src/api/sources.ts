import { invoke } from '@tauri-apps/api/core'

export interface SaveSourcePayload {
  source: string
  enabled: boolean
  config_json: string
  secret?: string | null
}

export const saveSourceConfig = (p: SaveSourcePayload) =>
  invoke<void>('save_source_config_cmd', {
    source: p.source,
    enabled: p.enabled,
    configJson: p.config_json,
    secret: p.secret ?? null,
  })

export interface SourceConfigView {
  config_json: string
  has_secret: boolean
}

export const getSourceConfig = (source: string) =>
  invoke<SourceConfigView | null>('get_source_config_cmd', { source })

export const testConnection = (source: string) =>
  invoke<void>('test_connection_cmd', { source })

export const connectGoogle = (clientId: string, clientSecret: string) =>
  invoke<void>('connect_google_cmd', { clientId, clientSecret })

export const changeMasterPassword = (current: string, newPassword: string) =>
  invoke<void>('change_master_password_cmd', { current, newPassword })
