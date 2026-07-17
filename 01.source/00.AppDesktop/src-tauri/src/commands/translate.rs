use crate::ai::claude_cli::{claude_available, ClaudeCliTranslator};
use crate::ai::{TranslateItem, TranslatedItem, Translator};
use crate::error::AppResult;
use sqlx::SqlitePool;
use tauri::State;

/// True if a Claude CLI binary is available on this machine.
#[tauri::command]
pub async fn check_claude_cli_cmd() -> AppResult<bool> {
    Ok(claude_available().await)
}

/// Translate a batch of texts via the local Claude CLI. No secret/unlock needed.
/// Direction is auto-detected per item (Japanese⇄Vietnamese): Japanese text is
/// translated into Vietnamese, anything else into Japanese.
#[tauri::command]
pub async fn translate_texts_cmd(
    items: Vec<TranslateItem>,
    pool: State<'_, SqlitePool>,
) -> AppResult<Vec<TranslatedItem>> {
    // Default to Haiku when no model is chosen: it's the fastest/cheapest for
    // translation. An explicit empty pick still lands here and gets Haiku too.
    let model = match crate::repository::settings::get_meta(&pool, "ai_model").await? {
        Some(m) if !m.is_empty() => m,
        _ => "claude-haiku-4-5-20251001".into(),
    };
    let translator = ClaudeCliTranslator::new(model);
    translator.translate(&items).await
}
