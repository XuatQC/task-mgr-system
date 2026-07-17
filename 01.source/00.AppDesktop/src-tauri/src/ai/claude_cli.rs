use crate::ai::{TranslateItem, TranslatedItem};
use crate::error::{AppError, AppResult};

/// Build the one-shot prompt: a JSON array of {id,text} + instruction to return
/// ONLY a JSON array of {id,translated} in the same order.
///
/// Direction is auto-detected per item (this is a Japanese⇄Vietnamese tool): a
/// Japanese `text` is translated into Vietnamese, and anything else (Vietnamese
/// or otherwise) is translated into Japanese. So a Vietnamese comment the user
/// wrote gets turned back into Japanese for posting to Backlog.
pub(crate) fn build_prompt(items: &[TranslateItem]) -> String {
    let payload: Vec<serde_json::Value> = items
        .iter()
        .map(|i| serde_json::json!({ "id": i.id, "text": i.text }))
        .collect();
    let json = serde_json::to_string(&payload).unwrap_or_else(|_| "[]".into());
    format!(
        "You are a translation engine. For EACH item, auto-detect the source \
         language of its `text`: if it is Japanese, translate it into Vietnamese; \
         otherwise translate it into Japanese. Preserve meaning, tone, and any \
         markup. Return ONLY a JSON array of objects with keys `id` and \
         `translated`, in the same order and with the same ids as the input. Output \
         EXACTLY one object per input item — never split one item into several \
         objects or merge items, even if the text is long. Do not add commentary, \
         code fences, or extra keys.\n\nINPUT:\n{json}"
    )
}

/// Return the content of the first ```/```json fenced block, if any.
fn fenced_block(t: &str) -> Option<&str> {
    let start = t.find("```")?;
    let after = &t[start + 3..];
    let after = after
        .strip_prefix("json")
        .or_else(|| after.strip_prefix("JSON"))
        .unwrap_or(after);
    let end = after.find("```")?;
    Some(&after[..end])
}

/// Pull a JSON array of translation objects out of arbitrary model text. Small
/// models (e.g. Haiku) sometimes wrap the array in prose ("I'll translate…") or
/// code fences, so we try, in order: the whole string, a fenced block, then the
/// span from the first `[` to the last `]`.
fn extract_translation_array(inner: &str) -> Option<Vec<serde_json::Value>> {
    let t = inner.trim();
    if let Ok(v) = serde_json::from_str::<Vec<serde_json::Value>>(t) {
        return Some(v);
    }
    if let Some(block) = fenced_block(t) {
        if let Ok(v) = serde_json::from_str::<Vec<serde_json::Value>>(block.trim()) {
            return Some(v);
        }
    }
    let (i, j) = (t.find('[')?, t.rfind(']')?);
    if j > i {
        if let Ok(v) = serde_json::from_str::<Vec<serde_json::Value>>(&t[i..=j]) {
            return Some(v);
        }
    }
    None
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
    let values = extract_translation_array(inner)
        .ok_or_else(|| AppError::Invalid("claude result not translation JSON".into()))?;
    // Keep only well-formed {id, translated} entries; a genuinely missing
    // translation is surfaced later by `ensure_all_ids_present`.
    let items = values
        .into_iter()
        .filter_map(|v| {
            Some(TranslatedItem {
                id: v.get("id")?.as_str()?.to_string(),
                translated: v.get("translated")?.as_str()?.to_string(),
            })
        })
        .collect();
    Ok(items)
}

/// If the model renamed or split a *single* requested item into differently-id'd
/// pieces (Haiku sometimes does this on long text — "let me split this…"), stitch
/// the pieces back together under the requested id, in order. No-op for multi-item
/// batches or when the requested id is already present.
pub(crate) fn reconcile_single(
    items: &[TranslateItem],
    result: Vec<TranslatedItem>,
) -> Vec<TranslatedItem> {
    if items.len() != 1 {
        return result;
    }
    let want = &items[0].id;
    if result.is_empty() || result.iter().any(|r| &r.id == want) {
        return result;
    }
    let joined: String = result.iter().map(|r| r.translated.as_str()).collect();
    vec![TranslatedItem { id: want.clone(), translated: joined }]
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

/// System prompt that forces the model into "translation API" mode. Without a
/// stripped-down settings context (`--setting-sources ""`), small models like
/// Haiku otherwise treat `-p` conversationally and reply with prose or no JSON.
const SYSTEM_PROMPT: &str = "You are a machine translation API, not a chat \
    assistant. Output ONLY a raw JSON array of objects with keys `id` and \
    `translated`. Never write explanations, greetings, preamble, or code fences.";

/// How many times to (re)run the CLI when a call produces unparseable output or
/// a missing translation. Model format slips are rare but real; a couple of
/// retries makes a hard failure vanishingly unlikely.
const MAX_ATTEMPTS: usize = 3;

impl ClaudeCliTranslator {
    pub fn new(model: String) -> Self {
        Self { model }
    }

    /// One CLI invocation: spawn, run, parse, reconcile, validate.
    async fn attempt(
        &self,
        bin: &str,
        prompt: &str,
        items: &[TranslateItem],
    ) -> AppResult<Vec<TranslatedItem>> {
        let mut cmd = Command::new(bin);
        cmd.arg("-p").arg(prompt).arg("--output-format").arg("json");
        // Translation needs no MCP servers; skipping them avoids loading ~20k
        // tokens of server/tool definitions per call (the dominant latency).
        cmd.arg("--strict-mcp-config");
        // Load NO settings sources (user/project/local). Otherwise the spawned
        // CLI ingests the user's whole global ~/.claude (skills, hooks, CLAUDE.md)
        // on every call — ~13k tokens of context we never use. Empty = load none.
        cmd.arg("--setting-sources").arg("");
        // Force strict JSON-only behavior (see SYSTEM_PROMPT).
        cmd.arg("--append-system-prompt").arg(SYSTEM_PROMPT);
        // Disable extended thinking. A translation needs no reasoning, but the
        // model otherwise burns thousands of thinking tokens per call (~4x the
        // wall-clock). This is the single biggest latency win.
        cmd.env("MAX_THINKING_TOKENS", "0");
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
        let result = reconcile_single(items, result);
        ensure_all_ids_present(items, &result)?;
        Ok(result)
    }
}

#[async_trait]
impl Translator for ClaudeCliTranslator {
    async fn translate(&self, items: &[TranslateItem]) -> AppResult<Vec<TranslatedItem>> {
        if items.is_empty() {
            return Ok(vec![]);
        }
        let bin = tokio::task::spawn_blocking(resolve_claude_bin)
            .await
            .map_err(|e| AppError::Tool(format!("failed to locate claude: {e}")))?
            .ok_or_else(|| {
                AppError::Tool("Claude CLI not found. Install Claude Code and log in.".into())
            })?;
        let prompt = build_prompt(items);
        let mut last = Err(AppError::Tool("translation produced no result".into()));
        for _ in 0..MAX_ATTEMPTS {
            last = self.attempt(&bin, &prompt, items).await;
            if last.is_ok() {
                break;
            }
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_prompt_includes_items_and_bidirectional_rule() {
        let items = vec![
            TranslateItem { id: "title".into(), text: "ログイン".into() },
            TranslateItem { id: "c:1".into(), text: "詳細".into() },
        ];
        let p = build_prompt(&items);
        // Both directions of the JP⇄VI rule are stated in the prompt.
        assert!(p.contains("Japanese, translate it into Vietnamese"));
        assert!(p.contains("otherwise translate it into Japanese"));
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
    fn parse_response_tolerates_prose_around_array() {
        // Haiku often prepends "I'll translate…" and appends a summary.
        let stdout = "{\"result\":\"I'll translate this:\\n\\n```json\\n[{\\\"id\\\":\\\"desc\\\",\\\"translated\\\":\\\"xin chào\\\"}]\\n```\\n\\nThe translation preserves markup.\"}";
        let out = parse_response(stdout).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].id, "desc");
        assert_eq!(out[0].translated, "xin chào");
    }

    #[test]
    fn parse_response_tolerates_prose_without_fences() {
        let stdout = "{\"result\":\"Here you go: [{\\\"id\\\":\\\"a\\\",\\\"translated\\\":\\\"b\\\"}] done\"}";
        let out = parse_response(stdout).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].translated, "b");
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
    fn reconcile_single_stitches_split_pieces() {
        let items = vec![TranslateItem { id: "desc".into(), text: "long".into() }];
        // Model split the one item into two differently-id'd pieces.
        let split = vec![
            TranslatedItem { id: "desc_1".into(), translated: "Xin ".into() },
            TranslatedItem { id: "desc_2".into(), translated: "chào".into() },
        ];
        let out = reconcile_single(&items, split);
        assert_eq!(out, vec![TranslatedItem { id: "desc".into(), translated: "Xin chào".into() }]);
    }

    #[test]
    fn reconcile_single_noop_when_id_matches_or_multi() {
        let one = vec![TranslateItem { id: "desc".into(), text: "x".into() }];
        let good = vec![TranslatedItem { id: "desc".into(), translated: "ok".into() }];
        assert_eq!(reconcile_single(&one, good.clone()), good);

        let many = vec![
            TranslateItem { id: "title".into(), text: "a".into() },
            TranslateItem { id: "desc".into(), text: "b".into() },
        ];
        let renamed = vec![TranslatedItem { id: "x".into(), translated: "y".into() }];
        // Multi-item batches are left untouched (ensure_all_ids_present will flag).
        assert_eq!(reconcile_single(&many, renamed.clone()), renamed);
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
