export interface Project { id: number; source: string; external_key: string; name: string; color: string | null }
export interface Task {
  id: number; source: string; external_id: string | null; project_id: number | null;
  title: string; description: string | null; url: string | null;
  status: 'open' | 'done' | 'archived';
  relation: 'assigned' | 'watching' | 'manual';
  priority: 'high' | 'normal' | 'low' | null;
  due_date: string | null; completed_at: string | null; source_updated: string | null;
  // ---- Trường "giàu" (Plan 1) ----
  issue_type: string | null; category: string | null; milestone: string | null; version: string | null;
  assignee_id: string | null; assignee_name: string | null; status_native: string | null; start_date: string | null;
  estimated_hours: number | null; actual_hours: number | null;
  parent_external_id: string | null; is_parent: boolean; has_attachments: boolean; extra_json: string | null;
  created_at: string; updated_at: string;
}
export interface NewTodo { title: string; description?: string; project_id?: number; priority?: string; due_date?: string }
export interface TaskFilter {
  project_id?: number; source?: string; status?: string; relation?: string; search?: string;
  // ---- Bộ lọc màn danh sách (Plan 2) ----
  issue_type?: string; category?: string; milestone?: string; assignee_id?: string;
  status_group?: string; subtask_mode?: string; keyword?: string;
}
export interface AppSettings {
  theme: 'system' | 'light' | 'dark'
  timezone: string
  language: 'ja' | 'vi'
  poll_minutes: number
  tray_enabled: boolean
  ai_model: string
}
export interface DbInfo { path: string; size_bytes: number }
export type SettingKey = 'theme' | 'timezone' | 'language' | 'poll_minutes' | 'tray_enabled' | 'ai_model'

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
