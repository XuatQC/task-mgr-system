import { invoke } from '@tauri-apps/api/core'
import type {
  BacklogIssuePayload, BacklogUser, TranslateItem, TranslatedItem, SubmitTranslationPayload,
} from '../types'

// Top-level command args are camelCase (Tauri maps to snake_case Rust params).
export const getBacklogIssue = (taskId: number) =>
  invoke<BacklogIssuePayload>('get_backlog_issue_cmd', { taskId })

export const getBacklogProjectUsers = (taskId: number, projectId: number) =>
  invoke<BacklogUser[]>('get_backlog_project_users_cmd', { taskId, projectId })

export const checkClaudeCli = () => invoke<boolean>('check_claude_cli_cmd')

// Direction is auto-detected per item in the Rust core (Japanese⇄Vietnamese).
export const translateTexts = (items: TranslateItem[]) =>
  invoke<TranslatedItem[]>('translate_texts_cmd', { items })

// `payload` is a nested object -> its fields keep serde snake_case.
export const submitBacklogTranslation = (payload: SubmitTranslationPayload) =>
  invoke<void>('submit_backlog_translation_cmd', { payload })
