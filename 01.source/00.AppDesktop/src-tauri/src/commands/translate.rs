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
/// `target_lang` falls back to the `translate_target_lang` setting (then "vi").
#[tauri::command]
pub async fn translate_texts_cmd(
    items: Vec<TranslateItem>,
    target_lang: Option<String>,
    pool: State<'_, SqlitePool>,
) -> AppResult<Vec<TranslatedItem>> {
    let lang = match target_lang {
        Some(l) if !l.is_empty() => l,
        _ => crate::repository::settings::get_meta(&pool, "translate_target_lang")
            .await?
            .unwrap_or_else(|| "vi".into()),
    };
    let model = crate::repository::settings::get_meta(&pool, "ai_model")
        .await?
        .unwrap_or_default();
    let translator = ClaudeCliTranslator::new(model);
    translator.translate(&items, &lang).await
}
