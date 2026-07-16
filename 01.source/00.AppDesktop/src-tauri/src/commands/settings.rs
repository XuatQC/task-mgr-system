use crate::error::{AppError, AppResult};
use crate::Vault;
use sqlx::SqlitePool;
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
