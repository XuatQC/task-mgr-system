pub mod claude_cli;

use crate::error::AppResult;
use async_trait::async_trait;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TranslateItem {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct TranslatedItem {
    pub id: String,
    pub translated: String,
}

#[async_trait]
pub trait Translator: Send + Sync {
    /// Translate each item. Direction is auto-detected per item (Japanese⇄
    /// Vietnamese); there is no caller-chosen target language.
    async fn translate(&self, items: &[TranslateItem]) -> AppResult<Vec<TranslatedItem>>;
}
