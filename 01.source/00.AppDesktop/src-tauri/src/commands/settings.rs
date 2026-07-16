use crate::error::{AppError, AppResult};
use crate::Vault;
use sqlx::SqlitePool;
use tauri::Manager;
use tauri::State;

/// Snapshot the derived key from the vault, or fail with `Locked`.
fn require_store(vault: &Vault) -> AppResult<crate::crypto::CredentialStore> {
    vault
        .0
        .lock()
        .unwrap()
        .as_ref()
        .cloned()
        .ok_or(AppError::Locked)
}

/// Save (or update) a source's config + optional secret.
#[tauri::command]
pub async fn save_source_config_cmd(
    source: String,
    enabled: bool,
    config_json: String,
    secret: Option<String>,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    let store = require_store(&vault)?;
    crate::repository::source_configs::save_config(
        &pool,
        &source,
        enabled,
        &config_json,
        secret.as_deref().map(|s| s.as_bytes()),
        &store,
    )
    .await
}

/// Build the connector for a source from its saved config/secret and run its
/// `validate()` — surfaces credential/connectivity errors to the UI.
#[tauri::command]
pub async fn test_connection_cmd(
    source: String,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    let store = require_store(&vault)?;
    let (cfg, secret) = crate::repository::source_configs::read_config(&pool, &source, &store)
        .await?
        .ok_or(AppError::NotFound)?;
    let secret = secret.ok_or_else(|| AppError::Invalid("no secret".into()))?;
    let conn = crate::connectors::build_connector(&source, &cfg, &secret)?;
    conn.validate().await
}

/// Non-secret view of a source's saved config. `has_secret` tells the UI a
/// credential is already stored (so it can show "saved" instead of a blank box)
/// without ever exposing the secret itself.
#[derive(serde::Serialize)]
pub struct SourceConfigView {
    pub config_json: String,
    pub has_secret: bool,
}

/// Return the non-secret `config_json` for a source plus whether a secret is
/// stored (never the secret itself).
#[tauri::command]
pub async fn get_source_config_cmd(
    source: String,
    pool: State<'_, SqlitePool>,
) -> AppResult<Option<SourceConfigView>> {
    match crate::repository::source_configs::get_config_json(&pool, &source).await? {
        None => Ok(None),
        Some(config_json) => {
            let has_secret =
                crate::repository::source_configs::secret_exists(&pool, &source).await?;
            Ok(Some(SourceConfigView {
                config_json,
                has_secret,
            }))
        }
    }
}

/// Typed settings snapshot for the frontend (theme/timezone/language/poll/tray).
#[tauri::command]
pub async fn get_settings_cmd(
    pool: State<'_, SqlitePool>,
) -> AppResult<crate::repository::settings::AppSettings> {
    crate::repository::settings::get_settings(&pool).await
}

/// Upsert a single settings key into app_meta. Whitelisted keys only.
#[tauri::command]
pub async fn set_setting_cmd(
    key: String,
    value: String,
    pool: State<'_, SqlitePool>,
) -> AppResult<()> {
    const ALLOWED: &[&str] = &[
        "theme", "timezone", "language", "poll_minutes", "tray_enabled",
        "ai_model", "translate_target_lang",
    ];
    if !ALLOWED.contains(&key.as_str()) {
        return Err(AppError::Invalid(format!("unknown setting key: {key}")));
    }
    crate::repository::settings::set_setting(&pool, &key, &value).await
}

/// Reveal the app data directory in the OS file manager.
#[tauri::command]
pub async fn open_data_folder_cmd(app: tauri::AppHandle) -> AppResult<()> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Invalid(e.to_string()))?;
    tauri_plugin_opener::open_path(dir.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| AppError::Invalid(e.to_string()))
}

/// Real DB path + size for the UI.
#[tauri::command]
pub async fn db_info_cmd(
    app: tauri::AppHandle,
    pool: State<'_, SqlitePool>,
) -> AppResult<crate::repository::settings::DbInfo> {
    let db_path = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Invalid(e.to_string()))?
        .join("tasks.db");
    crate::repository::settings::db_info(&pool, &db_path).await
}

/// Copy tasks.db to a caller-provided destination path (from the UI save dialog).
#[tauri::command]
pub async fn backup_db_cmd(dest_path: String, app: tauri::AppHandle) -> AppResult<()> {
    let src = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Invalid(e.to_string()))?
        .join("tasks.db");
    crate::repository::settings::backup_file(&src, std::path::Path::new(&dest_path)).await
}

/// Delete stale archived synced tasks older than `days`. Returns count deleted.
#[tauri::command]
pub async fn clear_cache_cmd(days: i64, pool: State<'_, SqlitePool>) -> AppResult<u64> {
    crate::repository::settings::clear_cache(&pool, days).await
}
