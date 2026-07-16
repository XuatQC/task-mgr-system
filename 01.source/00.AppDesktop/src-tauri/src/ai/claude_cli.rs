use crate::ai::{TranslateItem, TranslatedItem};
use crate::error::{AppError, AppResult};

/// Build the one-shot prompt: a JSON array of {id,text} + instruction to return
/// ONLY a JSON array of {id,translated} in the same order.
pub(crate) fn build_prompt(items: &[TranslateItem], target_lang: &str) -> String {
    let payload: Vec<serde_json::Value> = items
        .iter()
        .map(|i| serde_json::json!({ "id": i.id, "text": i.text }))
        .collect();
    let json = serde_json::to_string(&payload).unwrap_or_else(|_| "[]".into());
    format!(
        "You are a translation engine. Auto-detect the source language of each \
         item's `text` and translate it into the target language `{target_lang}`. \
         Preserve meaning, tone, and any markup. Return ONLY a JSON array of objects \
         with keys `id` and `translated`, in the same order and with the same ids as \
         the input. Do not add commentary, code fences, or extra keys.\n\nINPUT:\n{json}"
    )
}

/// Strip optional ```json fences the model may wrap output in.
fn strip_fences(s: &str) -> &str {
    let t = s.trim();
    let t = t.strip_prefix("```json").or_else(|| t.strip_prefix("```")).unwrap_or(t);
    t.trim().strip_suffix("```").unwrap_or(t).trim()
}

/// Parse the `claude --output-format json` envelope, then the inner JSON array.
/// The envelope is an object with a string `result` field holding the model's text.
pub(crate) fn parse_response(stdout: &str) -> AppResult<Vec<TranslatedItem>> {
    let envelope: serde_json::Value = serde_json::from_str(stdout.trim())
        .map_err(|e| AppError::Invalid(format!("claude json envelope: {e}")))?;
    if envelope["is_error"].as_bool() == Some(true) {
        return Err(AppError::Tool(format!(
            "claude reported an error: {}",
            envelope["result"].as_str().unwrap_or("unknown error")
        )));
    }
    let inner = envelope["result"]
        .as_str()
        .ok_or_else(|| AppError::Invalid("claude envelope missing `result`".into()))?;
    let items: Vec<TranslatedItem> = serde_json::from_str(strip_fences(inner))
        .map_err(|e| AppError::Invalid(format!("claude result not translation JSON: {e}")))?;
    Ok(items)
}

/// Ensure Claude returned a translation for every requested id (spec §7).
pub(crate) fn ensure_all_ids_present(
    items: &[TranslateItem],
    result: &[TranslatedItem],
) -> AppResult<()> {
    for item in items {
        if !result.iter().any(|r| r.id == item.id) {
            return Err(AppError::Invalid(format!(
                "claude omitted translation for id `{}`",
                item.id
            )));
        }
    }
    Ok(())
}

use crate::ai::Translator;
use async_trait::async_trait;
use tokio::process::Command;

/// Common install locations to probe in addition to `PATH`.
pub(crate) fn probe_dirs() -> Vec<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    vec![
        "/usr/local/bin".to_string(),
        "/opt/homebrew/bin".to_string(),
        format!("{home}/.claude/local"),
        format!("{home}/.local/bin"),
    ]
}

/// Resolve a runnable `claude` path: first bare `claude` (relies on PATH), then
/// an existing `claude` file in a probe dir. Returns the command to spawn.
pub(crate) fn resolve_claude_bin() -> Option<String> {
    // 1. bare command via PATH
    if std::process::Command::new("claude")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Some("claude".to_string());
    }
    // 2. probe explicit dirs
    for dir in probe_dirs() {
        let candidate = std::path::Path::new(&dir).join("claude");
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    None
}

/// True if a `claude` binary can be located (used for the UI warning/disable).
pub async fn claude_available() -> bool {
    tokio::task::spawn_blocking(resolve_claude_bin)
        .await
        .ok()
        .flatten()
        .is_some()
}

pub struct ClaudeCliTranslator {
    /// Empty string = don't pass `--model` (use Claude Code's default).
    model: String,
}

impl ClaudeCliTranslator {
    pub fn new(model: String) -> Self {
        Self { model }
    }
}

#[async_trait]
impl Translator for ClaudeCliTranslator {
    async fn translate(
        &self,
        items: &[TranslateItem],
        target_lang: &str,
    ) -> AppResult<Vec<TranslatedItem>> {
        if items.is_empty() {
            return Ok(vec![]);
        }
        let bin = tokio::task::spawn_blocking(resolve_claude_bin)
            .await
            .map_err(|e| AppError::Tool(format!("failed to locate claude: {e}")))?
            .ok_or_else(|| {
                AppError::Tool("Claude CLI not found. Install Claude Code and log in.".into())
            })?;
        let prompt = build_prompt(items, target_lang);
        let mut cmd = Command::new(bin);
        cmd.arg("-p").arg(&prompt).arg("--output-format").arg("json");
        if !self.model.is_empty() {
            cmd.arg("--model").arg(&self.model);
        }
        let out = cmd
            .output()
            .await
            .map_err(|e| AppError::Tool(format!("failed to run claude: {e}")))?;
        if !out.status.success() {
            let err: String = String::from_utf8_lossy(&out.stderr).chars().take(300).collect();
            return Err(AppError::Tool(format!("claude exited with error: {err}")));
        }
        let result = parse_response(&String::from_utf8_lossy(&out.stdout))?;
        ensure_all_ids_present(items, &result)?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_prompt_includes_items_and_target() {
        let items = vec![
            TranslateItem { id: "title".into(), text: "ログイン".into() },
            TranslateItem { id: "c:1".into(), text: "詳細".into() },
        ];
        let p = build_prompt(&items, "vi");
        assert!(p.contains("`vi`"));
        assert!(p.contains("ログイン"));
        assert!(p.contains("\"id\":\"c:1\""));
    }

    #[test]
    fn parse_response_reads_envelope_result_array() {
        let stdout = r#"{"type":"result","result":"[{\"id\":\"title\",\"translated\":\"Đăng nhập\"}]"}"#;
        let out = parse_response(stdout).unwrap();
        assert_eq!(out, vec![TranslatedItem { id: "title".into(), translated: "Đăng nhập".into() }]);
    }

    #[test]
    fn parse_response_tolerates_code_fences() {
        let stdout = "{\"result\":\"```json\\n[{\\\"id\\\":\\\"a\\\",\\\"translated\\\":\\\"x\\\"}]\\n```\"}";
        let out = parse_response(stdout).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].translated, "x");
    }

    #[test]
    fn parse_response_errors_on_bad_envelope() {
        assert!(parse_response("not json").is_err());
        assert!(parse_response(r#"{"no_result":1}"#).is_err());
    }

    #[test]
    fn ensure_all_ids_present_errors_on_missing() {
        let items = vec![
            TranslateItem { id: "title".into(), text: "a".into() },
            TranslateItem { id: "desc".into(), text: "b".into() },
        ];
        let full = vec![
            TranslatedItem { id: "title".into(), translated: "x".into() },
            TranslatedItem { id: "desc".into(), translated: "y".into() },
        ];
        assert!(ensure_all_ids_present(&items, &full).is_ok());
        let missing = vec![TranslatedItem { id: "title".into(), translated: "x".into() }];
        assert!(ensure_all_ids_present(&items, &missing).is_err());
    }

    #[test]
    fn parse_response_surfaces_is_error() {
        let stdout = r#"{"is_error":true,"result":"rate limited"}"#;
        let e = parse_response(stdout).unwrap_err();
        assert!(format!("{e}").contains("rate limited"));
    }

    #[test]
    fn probe_dirs_includes_common_locations() {
        let dirs = probe_dirs();
        assert!(dirs.iter().any(|d| d.contains("/opt/homebrew/bin")));
        assert!(dirs.iter().any(|d| d.contains(".claude/local")));
    }
}
