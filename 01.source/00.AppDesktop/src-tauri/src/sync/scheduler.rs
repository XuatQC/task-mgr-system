use crate::Vault;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Controller granularity: wake once a minute and sync any source whose own
/// polling interval has elapsed. 1-minute resolution matches the minute-based
/// per-source `poll_minutes`.
const TICK_SECS: u64 = 60;

/// Per-source polling loop. Every minute, for each ENABLED source, sync it if its
/// own `poll_minutes` (from `config_json`) has elapsed since its last run this
/// session. Sources without a configured `poll_minutes` fall back to
/// `default_minutes` (the global `app_meta.poll_minutes`, default 15). The enabled
/// set + intervals are re-read every tick, so enabling/disabling a source or
/// changing its interval takes effect on the next tick — no restart. Requires the
/// vault unlocked (sync needs decrypted secrets); while locked it simply waits.
pub fn spawn(app: AppHandle, pool: SqlitePool, default_minutes: u64) {
    let default_minutes = if default_minutes == 0 { 15 } else { default_minutes };
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(TICK_SECS));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // Session-scoped: cleared on restart, so every source syncs once on first launch.
        let mut last_run: HashMap<String, Instant> = HashMap::new();
        loop {
            ticker.tick().await;
            // Snapshot the derived key without holding the lock across awaits.
            let store_opt = {
                let vault = app.state::<Vault>();
                let guard = vault.0.lock().unwrap();
                guard.as_ref().cloned()
            };
            let Some(store) = store_opt else { continue };

            // Fresh each tick → picks up enable/disable + interval changes live.
            let enabled = match crate::repository::source_configs::list_enabled(&pool).await {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("scheduler: list_enabled error: {e}");
                    continue;
                }
            };
            let now = Instant::now();
            let due = select_due(&enabled, &last_run, now, default_minutes);
            let mut synced_any = false;
            for source in due {
                crate::sync::sync_source_by_id(&pool, source, &store).await;
                last_run.insert(source.to_string(), now); // tick baseline, not post-sync
                synced_any = true;
            }
            // Drop bookkeeping for sources no longer enabled.
            last_run.retain(|s, _| enabled.iter().any(|(e, _)| e == s));
            if synced_any {
                let _ = app.emit("tasks-updated", ());
            }
        }
    });
}

/// Read a source's polling interval (minutes) from its `config_json`, clamped to
/// at least 1; falls back to `default` when absent/unparseable.
fn poll_minutes_from_cfg(cfg: &str, default: u64) -> u64 {
    let v: serde_json::Value = serde_json::from_str(cfg).unwrap_or_default();
    let m = v
        .get("poll_minutes")
        .and_then(|x| {
            x.as_u64()
                .or_else(|| x.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
        })
        .unwrap_or(default);
    m.max(1)
}

/// Whether a source is due to sync. `elapsed_secs` = None means it hasn't run yet
/// this session (→ due immediately).
fn is_due(elapsed_secs: Option<u64>, minutes: u64) -> bool {
    match elapsed_secs {
        None => true,
        Some(e) => e >= minutes * 60,
    }
}

/// Pure due-selection: from the enabled (source, config_json) list, the
/// per-source last-run instants, the current tick instant, and the fallback
/// default, return the sources due to sync this tick.
fn select_due<'a>(
    enabled: &'a [(String, String)],
    last_run: &HashMap<String, Instant>,
    now: Instant,
    default_minutes: u64,
) -> Vec<&'a str> {
    enabled
        .iter()
        .filter(|(source, cfg)| {
            let minutes = poll_minutes_from_cfg(cfg, default_minutes);
            let elapsed = last_run.get(source).map(|t| now.duration_since(*t).as_secs());
            is_due(elapsed, minutes)
        })
        .map(|(s, _)| s.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_minutes_doc_so() {
        assert_eq!(poll_minutes_from_cfg(r#"{"poll_minutes":30}"#, 15), 30);
    }
    #[test]
    fn poll_minutes_doc_chuoi_so() {
        assert_eq!(poll_minutes_from_cfg(r#"{"poll_minutes":"45"}"#, 15), 45);
    }
    #[test]
    fn poll_minutes_thieu_thi_dung_default() {
        assert_eq!(poll_minutes_from_cfg(r#"{"space_url":"x"}"#, 15), 15);
    }
    #[test]
    fn poll_minutes_json_hong_dung_default() {
        assert_eq!(poll_minutes_from_cfg("not json", 20), 20);
    }
    #[test]
    fn poll_minutes_zero_bi_clamp_ve_1() {
        assert_eq!(poll_minutes_from_cfg(r#"{"poll_minutes":0}"#, 15), 1);
    }
    #[test]
    fn is_due_chua_chay_thi_den_han() {
        assert!(is_due(None, 15));
    }
    #[test]
    fn is_due_ton_trong_interval() {
        assert!(!is_due(Some(60), 15)); // 1 phút trôi, cần 15
        assert!(is_due(Some(15 * 60), 15)); // đúng hạn
        assert!(is_due(Some(20 * 60), 15)); // quá hạn
    }

    #[test]
    fn select_due_ton_trong_interval_va_never_run() {
        let base = Instant::now();
        let enabled = vec![
            ("a".to_string(), r#"{"poll_minutes":15}"#.to_string()),
            ("b".to_string(), "{}".to_string()), // never run → due
        ];
        let mut lr = HashMap::new();
        lr.insert("a".to_string(), base);
        // 20 phút sau: a (15') tới hạn, b chưa chạy → cả hai due
        let due = select_due(&enabled, &lr, base + Duration::from_secs(20 * 60), 15);
        assert_eq!(due, vec!["a", "b"]);
        // 5 phút sau: a chưa tới hạn; b vẫn due (never run)
        let due2 = select_due(&enabled, &lr, base + Duration::from_secs(5 * 60), 15);
        assert_eq!(due2, vec!["b"]);
    }
}
