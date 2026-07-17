import { invoke } from '@tauri-apps/api/core'

export const isInitialized = () => invoke<boolean>('is_initialized')
export const isUnlocked = () => invoke<boolean>('is_unlocked')
export const setupPassword = (password: string) => invoke<void>('setup_master_password', { password })
export const unlock = (password: string) => invoke<void>('unlock', { password })
