use crate::connectors::backlog::{self, BacklogComment, BacklogIssueDetail, BacklogUser};
use crate::error::{AppError, AppResult};
use crate::Vault;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tauri::State;

fn require_store(vault: &Vault) -> AppResult<crate::crypto::CredentialStore> {
    vault.0.lock().unwrap().as_ref().cloned().ok_or(AppError::Locked)
}

/// Resolve a local task id to (issueKey, BacklogConnector).
async fn backlog_for_task(
    task_id: i64,
    pool: &SqlitePool,
    store: &crate::crypto::CredentialStore,
) -> AppResult<(String, backlog::BacklogConnector)> {
    let task = crate::repository::tasks::get_task(pool, task_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if task.source != "backlog" {
        return Err(AppError::Invalid("not a backlog task".into()));
    }
    let key = task
        .external_id
        .ok_or_else(|| AppError::Invalid("task has no external_id".into()))?;
    let (cfg, secret) = crate::repository::source_configs::read_config(pool, "backlog", store)
        .await?
        .ok_or(AppError::NotFound)?;
    let secret = secret.ok_or_else(|| AppError::Invalid("no backlog secret".into()))?;
    let conn = backlog::build(&cfg, &secret)?;
    Ok((key, conn))
}

/// Decide where the single notification is carried, to avoid duplicate pings:
/// - if the issue itself changes (title/assignee) -> notify on the PATCH;
/// - else if there are new comments -> notify on the FIRST comment;
/// - else -> nowhere (no-op).
///
/// Returns (notify_on_patch, index_of_comment_to_notify_or_None).
pub(crate) fn notify_plan(has_meta: bool, comment_count: usize) -> (bool, Option<usize>) {
    if has_meta {
        (true, None)
    } else if comment_count > 0 {
        (false, Some(0))
    } else {
        (false, None)
    }
}

#[derive(Serialize)]
pub struct BacklogIssuePayload {
    pub detail: BacklogIssueDetail,
    pub comments: Vec<BacklogComment>,
}

#[tauri::command]
pub async fn get_backlog_issue_cmd(
    task_id: i64,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<BacklogIssuePayload> {
    let store = require_store(&vault)?;
    let (key, conn) = backlog_for_task(task_id, &pool, &store).await?;
    let detail = conn.get_issue(&key).await?;
    let comments = conn.get_comments(&key).await?;
    Ok(BacklogIssuePayload { detail, comments })
}

#[tauri::command]
pub async fn get_backlog_project_users_cmd(
    task_id: i64,
    project_id: i64,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<Vec<BacklogUser>> {
    let store = require_store(&vault)?;
    let (_key, conn) = backlog_for_task(task_id, &pool, &store).await?;
    conn.get_project_users(project_id).await
}

#[derive(Deserialize)]
pub struct SubmitTranslationPayload {
    pub task_id: i64,
    pub new_title: Option<String>,
    pub comments: Vec<String>,
    pub assignee_id: Option<i64>,
    pub notified_user_ids: Vec<i64>,
}

#[tauri::command]
pub async fn submit_backlog_translation_cmd(
    payload: SubmitTranslationPayload,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    let store = require_store(&vault)?;
    let (key, conn) = backlog_for_task(payload.task_id, &pool, &store).await?;

    let has_meta = payload.new_title.is_some() || payload.assignee_id.is_some();
    let (notify_patch, notify_comment_idx) = notify_plan(has_meta, payload.comments.len());

    if has_meta {
        let notified: &[i64] = if notify_patch { &payload.notified_user_ids } else { &[] };
        conn.update_issue(
            &key,
            payload.new_title.as_deref(),
            payload.assignee_id,
            notified,
            None,
        )
        .await?;
    }
    for (i, content) in payload.comments.iter().enumerate() {
        let notified: &[i64] = if notify_comment_idx == Some(i) {
            &payload.notified_user_ids
        } else {
            &[]
        };
        conn.add_comment(&key, content, notified).await?;
    }
    if let Some(t) = &payload.new_title {
        crate::repository::tasks::set_title(&pool, payload.task_id, t).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::notify_plan;

    #[test]
    fn notify_goes_to_patch_when_meta_changes() {
        assert_eq!(notify_plan(true, 3), (true, None));
    }
    #[test]
    fn notify_goes_to_first_comment_when_only_comments() {
        assert_eq!(notify_plan(false, 2), (false, Some(0)));
    }
    #[test]
    fn notify_noop_when_nothing() {
        assert_eq!(notify_plan(false, 0), (false, None));
    }
}
