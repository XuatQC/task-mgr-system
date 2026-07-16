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
    let inner = envelope["result"]
        .as_str()
        .ok_or_else(|| AppError::Invalid("claude envelope missing `result`".into()))?;
    let items: Vec<TranslatedItem> = serde_json::from_str(strip_fences(inner))
        .map_err(|e| AppError::Invalid(format!("claude result not translation JSON: {e}")))?;
    Ok(items)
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
}
