use crate::Vault;
use sqlx::SqlitePool;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Spawn the background polling loop. Every `default_minutes`, if the vault is
/// unlocked, run `sync_all` and emit `tasks-updated` so the frontend refreshes.
///
/// **Chu kỳ polling (MVP):** một timer toàn cục `default_minutes` cho MỌI nguồn —
/// chưa tôn trọng `poll_minutes` riêng từng nguồn trong `config_json`. Đây là chủ
/// ý MVP (spec mục 7 cho phép per-source nhưng đơn giản hóa ở bản đầu); giai đoạn
/// sau nâng cấp thành per-source timer.
pub fn spawn(app: AppHandle, pool: SqlitePool, default_minutes: u64) {
    // A zero interval would panic; fall back to the default cadence.
    let minutes = if default_minutes == 0 { 15 } else { default_minutes };
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(minutes * 60));
        loop {
            ticker.tick().await;
            // Snapshot the derived key (if unlocked) without holding the lock
            // across the await point below.
            let store_opt = {
                let vault = app.state::<Vault>();
                let guard = vault.0.lock().unwrap();
                guard.as_ref().cloned()
            };
            if let Some(store) = store_opt {
                if let Err(e) = crate::sync::sync_all(&pool, &store).await {
                    eprintln!("sync loop error: {e}");
                }
                let _ = app.emit("tasks-updated", ());
            }
        }
    });
}
