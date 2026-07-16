export interface Project { id: number; source: string; external_key: string; name: string; color: string | null }
export interface Task {
  id: number; source: string; external_id: string | null; project_id: number | null;
  title: string; description: string | null; url: string | null;
  status: 'open' | 'done' | 'archived';
  relation: 'assigned' | 'watching' | 'manual';
  priority: 'high' | 'normal' | 'low' | null;
  due_date: string | null; completed_at: string | null; source_updated: string | null;
  created_at: string; updated_at: string;
}
export interface NewTodo { title: string; description?: string; project_id?: number; priority?: string; due_date?: string }
export interface TaskFilter { project_id?: number; source?: string; status?: string; relation?: string; search?: string }
export interface AppSettings {
  theme: 'system' | 'light' | 'dark'
  timezone: string
  language: 'ja' | 'vi'
  poll_minutes: number
  tray_enabled: boolean
}
export interface DbInfo { path: string; size_bytes: number }
export type SettingKey = 'theme' | 'timezone' | 'language' | 'poll_minutes' | 'tray_enabled'
