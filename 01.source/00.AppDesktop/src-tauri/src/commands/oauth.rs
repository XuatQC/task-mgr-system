use crate::connectors::google_oauth::{run_loopback_flow, GoogleOAuth, DEFAULT_SCOPES};
use crate::error::{AppError, AppResult};
use crate::Vault;
use sqlx::SqlitePool;
use tauri::State;

/// Interactive Google OAuth: open the consent URL in the browser, capture the
/// loopback redirect code, exchange it for tokens, and persist the encrypted
/// secret (`{access_token, refresh_token, client_secret}`) + config.
///
/// Reuses the Phase 2 loopback helper (`run_loopback_flow`), which is blocking,
/// so it runs on the blocking pool to avoid stalling the async runtime.
#[tauri::command]
pub async fn connect_google_cmd(
    client_id: String,
    client_secret: String,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    let store = vault
        .0
        .lock()
        .unwrap()
        .as_ref()
        .cloned()
        .ok_or(AppError::Locked)?;

    // Open the browser + wait for the loopback redirect (blocking, bounded).
    let cid = client_id.clone();
    let (code, port) = tauri::async_runtime::spawn_blocking(move || {
        run_loopback_flow(&cid, DEFAULT_SCOPES)
    })
    .await
    .map_err(|e| AppError::Network(format!("oauth task join failed: {e}")))??;

    let redirect = format!("http://127.0.0.1:{}", port);
    let oauth = GoogleOAuth::new(client_id.clone(), client_secret.clone());
    let tok = oauth.exchange_code(&code, &redirect).await?;
    let refresh = tok
        .refresh_token
        .ok_or_else(|| AppError::Invalid("Google không trả refresh_token".into()))?;

    // Preserve any existing user config (lookahead / poll_minutes); only ensure
    // client_id and sensible defaults are present.
    let mut cfg: serde_json::Value =
        crate::repository::source_configs::get_config_json(&pool, "google")
            .await?
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({}));
    cfg["client_id"] = serde_json::json!(client_id);
    if cfg.get("calendar_lookahead_days").is_none() {
        cfg["calendar_lookahead_days"] = serde_json::json!(14);
    }
    if cfg.get("poll_minutes").is_none() {
        cfg["poll_minutes"] = serde_json::json!(15);
    }

    let secret = serde_json::json!({
        "access_token": tok.access_token,
        "refresh_token": refresh,
        "client_secret": client_secret,
    });
    crate::repository::source_configs::save_config(
        &pool,
        "google",
        true,
        &cfg.to_string(),
        Some(serde_json::to_vec(&secret).unwrap().as_slice()),
        &store,
    )
    .await
}
