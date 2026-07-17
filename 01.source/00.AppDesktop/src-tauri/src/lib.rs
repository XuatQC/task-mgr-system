mod ai;
mod commands;
mod connectors;
mod crypto;
mod db;
mod error;
mod models;
mod repository;
mod sync;

use std::sync::Mutex;

/// In-memory vault holding the derived AES key after unlock. `None` while locked.
pub struct Vault(pub Mutex<Option<crate::crypto::CredentialStore>>);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::TrayIconBuilder;
    use tauri::Manager;
    use tauri_plugin_autostart::MacosLauncher;

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None, // no extra launch args
        ))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let db_path = app.path().app_data_dir()?.join("tasks.db");
            let pool = tauri::async_runtime::block_on(db::init_pool(db_path))?;
            // Read the global poll cadence from app_meta (minutes); default 15.
            let default_minutes = tauri::async_runtime::block_on(async {
                let row: Option<(String,)> =
                    sqlx::query_as("SELECT value FROM app_meta WHERE key = 'poll_minutes'")
                        .fetch_optional(&pool)
                        .await
                        .ok()
                        .flatten();
                row.and_then(|r| r.0.parse::<u64>().ok()).unwrap_or(15)
            });
            app.manage(pool.clone());
            app.manage(Vault(Mutex::new(None)));
            // Tray gate is read once at startup; toggling the setting takes
            // effect on the next launch (same as poll cadence).
            let tray_enabled = tauri::async_runtime::block_on(
                repository::settings::get_meta(&pool, "tray_enabled"),
            )
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);
            if tray_enabled {
                let show = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
                let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&show, &quit])?;
                TrayIconBuilder::new()
                    .icon(app.default_window_icon().unwrap().clone())
                    .menu(&menu)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show" => {
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    })
                    .build(app)?;
            }
            sync::scheduler::spawn(app.handle().clone(), pool, default_minutes);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth::is_initialized,
            commands::auth::setup_master_password,
            commands::auth::unlock,
            commands::auth::is_unlocked,
            commands::auth::change_master_password_cmd,
            commands::tasks::list_tasks_cmd,
            commands::tasks::create_todo_cmd,
            commands::tasks::set_task_status_cmd,
            commands::tasks::delete_todo_cmd,
            commands::tasks::list_projects_cmd,
            commands::sync::sync_now_cmd,
            commands::sync::get_sync_status_cmd,
            commands::settings::save_source_config_cmd,
            commands::settings::test_connection_cmd,
            commands::settings::get_source_config_cmd,
            commands::settings::get_settings_cmd,
            commands::settings::set_setting_cmd,
            commands::settings::open_data_folder_cmd,
            commands::settings::db_info_cmd,
            commands::settings::backup_db_cmd,
            commands::settings::clear_cache_cmd,
            commands::oauth::connect_google_cmd,
            commands::translate::translate_texts_cmd,
            commands::translate::check_claude_cli_cmd,
            commands::backlog::get_backlog_issue_cmd,
            commands::backlog::get_backlog_project_users_cmd,
            commands::backlog::submit_backlog_translation_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
