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
  ai_model: string
  translate_target_lang: 'vi' | 'ja'
}
export interface DbInfo { path: string; size_bytes: number }
export type SettingKey = 'theme' | 'timezone' | 'language' | 'poll_minutes' | 'tray_enabled' | 'ai_model' | 'translate_target_lang'

export interface BacklogUser { id: number; name: string }
export interface BacklogComment { id: number; author: string | null; created: string | null; content: string | null }
export interface BacklogIssueDetail {
  issue_key: string; summary: string; description: string | null; status: string;
  project_id: number; assignee_id: number | null; assignee_name: string | null; url: string
}
export interface BacklogIssuePayload { detail: BacklogIssueDetail; comments: BacklogComment[] }
export interface TranslateItem { id: string; text: string }
export interface TranslatedItem { id: string; translated: string }
export interface SubmitTranslationPayload {
  task_id: number; new_title: string | null; comments: string[];
  assignee_id: number | null; notified_user_ids: number[]
}
