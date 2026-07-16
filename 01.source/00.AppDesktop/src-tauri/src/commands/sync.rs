use crate::error::{AppError, AppResult};
use crate::Vault;
use sqlx::SqlitePool;
use tauri::{AppHandle, Emitter, State};

#[derive(serde::Serialize)]
pub struct SyncStatus {
    pub source: String,
    pub enabled: bool,
    pub last_synced_at: Option<String>,
    pub last_error: Option<String>,
}

/// Manual refresh: sync every enabled source now, then notify the frontend.
#[tauri::command]
pub async fn sync_now_cmd(
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    let store = { vault.0.lock().unwrap().as_ref().cloned() }.ok_or(AppError::Locked)?;
    crate::sync::sync_all(&pool, &store).await?;
    let _ = app.emit("tasks-updated", ());
    Ok(())
}

#[tauri::command]
pub async fn get_sync_status_cmd(pool: State<'_, SqlitePool>) -> AppResult<Vec<SyncStatus>> {
    let rows: Vec<(String, i64, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT source, enabled, last_synced_at, last_error FROM source_configs ORDER BY source",
    )
    .fetch_all(&*pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(s, e, ls, le)| SyncStatus {
            source: s,
            enabled: e != 0,
            last_synced_at: ls,
            last_error: le,
        })
        .collect())
}
