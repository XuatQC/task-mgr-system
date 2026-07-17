# Backlog Task Detail + Claude Translation + Sync-back — Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the placeholder Translation tab with an inline flow that shows a Backlog issue's real content + comments, translates them with the user's local Claude Code CLI, and pushes the reviewed result back to Backlog (title `original / translated`, translations as new comments, optional notify + assignee change).

**Architecture:** Vue frontend calls Tauri commands only. New Rust command modules (`commands/backlog.rs`, `commands/translate.rs`) delegate to (a) new read/write methods on `BacklogConnector`, (b) a new `ai::claude_cli` translator that shells out to `claude -p … --output-format json`, and (c) `repository` helpers. Two `app_meta` settings (`ai_model`, `translate_target_lang`) drive the translator. No new DB tables; the `SourceConnector` trait is unchanged.

**Tech Stack:** Tauri 2, Rust (sqlx, reqwest, tokio, async-trait, serde_json), Vue 3 `<script setup>` + Pinia + Vue Router + vue-i18n, Vitest + @vue/test-utils, `cargo test` with `wiremock`.

**Spec:** `docs/superpowers/specs/2026-07-16-backlog-task-translation-sync-design.md`

**Conventions to follow:**
- All commands run from `01.source/00.AppDesktop/`.
- Rust: `AppResult<T>`/`AppError`; raw SQL only in `repository/`; connectors self-cap; `net_err()` strips URLs (never leak `?apiKey=`). Comments/tests often in Vietnamese — match the file you edit.
- Tauri arg mapping: **top-level command args are camelCase in JS** (`{ taskId }` ↔ Rust `task_id`), but **nested object fields keep serde snake_case** (see `NewTodo` in `src/types.ts`).
- Frontend: every new UI string goes into **both** `src/i18n/ja.ts` and `src/i18n/vi.ts` (parity test enforces equal key sets).
- Gates before finishing: `cargo test`, `cargo clippy`, `npx vitest run`, `npm run build`.

---

## File Structure

**Rust (`src-tauri/src/`)**
- `error.rs` — MODIFY: add `AppError::Tool(String)`.
- `connectors/backlog.rs` — MODIFY: add structs + read/write methods + `pub fn build(...)`.
- `ai/mod.rs` — CREATE: module decl + shared translator types/trait.
- `ai/claude_cli.rs` — CREATE: `ClaudeCliTranslator`, prompt build, response parse, binary discovery.
- `repository/tasks.rs` — MODIFY: `get_task(id)` + `set_title(id, title)`.
- `repository/settings.rs` — MODIFY: add `ai_model` + `translate_target_lang` to `AppSettings`.
- `commands/settings.rs` — MODIFY: extend `ALLOWED` keys.
- `commands/backlog.rs` — CREATE: `get_backlog_issue_cmd`, `get_backlog_project_users_cmd`, `submit_backlog_translation_cmd`.
- `commands/translate.rs` — CREATE: `translate_texts_cmd`, `check_claude_cli_cmd`.
- `commands/mod.rs` — MODIFY: `pub mod backlog; pub mod translate;`.
- `lib.rs` — MODIFY: `mod ai;` + register new commands.

**Frontend (`src/`)**
- `types.ts` — MODIFY: settings fields + Backlog/translate interfaces.
- `api/settings.ts` — MODIFY: `SettingKey` union already re-uses `types.ts`.
- `api/backlog.ts` — CREATE: wrappers.
- `stores/settings.ts` — MODIFY: defaults + setters.
- `views/SettingsView.vue` — MODIFY: real AI panel.
- `views/TaskDetailView.vue` — REWRITE: Backlog branch + locked/CLI handling.
- `components/ReviewTranslationModal.vue` — CREATE.
- `router.ts`, `components/GlobalTopBar.vue`, `components/ProjectChrome.vue`, `views/ProjectHomeView.vue` — MODIFY: remove Translation route/nav/tab/pane.
- `views/TranslationView.vue` — DELETE.
- `i18n/ja.ts`, `i18n/vi.ts` — MODIFY: remove `translation.*` + `nav.translation` + `project.translation`; add new keys.
- Tests under `src/**/__tests__/` and `src/utils/` for pure helpers.

---

## Chunk 1: Remove the Translation tab (frontend only)

Pure deletion/cleanup. After this chunk the app builds and runs with no Translation UI.

### Task 1.1: Remove route, view file, and nav/tab/pane references

**Files:**
- Delete: `src/views/TranslationView.vue`
- Modify: `src/router.ts` (remove import + `/translation` route)
- Modify: `src/components/GlobalTopBar.vue` (remove Translation nav entry)
- Modify: `src/components/ProjectChrome.vue` (remove Translation tab entry)
- Modify: `src/views/ProjectHomeView.vue` (remove `pane === 'translation'` section + switcher option)

- [ ] **Step 1: Delete the view and route**

Delete `src/views/TranslationView.vue`. In `src/router.ts` remove the line
`import TranslationView from './views/TranslationView.vue'` and the route object
`{ path: '/translation', name: 'translation', component: TranslationView },`.

- [ ] **Step 2: Remove nav + tab + pane references**

- In `src/components/GlobalTopBar.vue`: remove the nav item that links to `/translation` / uses `t('nav.translation')`.
- In `src/components/ProjectChrome.vue`: remove the tab entry using `t('project.translation')`.
- In `src/views/ProjectHomeView.vue`: remove the entire `<section v-show="pane === 'translation'">…</section>` block (≈ lines 64–70, includes `<RouterLink to="/translation">` and `t('translation.*')`), and remove `'translation'` from the pane list/switcher so it can never be selected.

- [ ] **Step 3: Grep to confirm no live references remain**

Run: `grep -rn "translation\|/translation\|TranslationView" src/ | grep -v "translateY" | grep -vi "reviewTranslation"`
Expected: only i18n key definitions in `src/i18n/ja.ts` / `src/i18n/vi.ts` remain (removed next task). No `.vue`/`.ts` component references, no `RouterLink to="/translation"`.

### Task 1.2: Remove orphaned i18n keys (keep parity)

**Files:**
- Modify: `src/i18n/ja.ts`
- Modify: `src/i18n/vi.ts`
- Test: `src/i18n/__tests__/parity.spec.ts` (existing — must pass)

- [ ] **Step 1: Remove keys from BOTH locales**

In each of `src/i18n/ja.ts` and `src/i18n/vi.ts` remove:
- the entire `translation: { … }` block,
- the `nav.translation` key,
- the `project.translation` key.

- [ ] **Step 2: Run the parity test**

Run: `npx vitest run src/i18n/__tests__/parity.spec.ts`
Expected: PASS (both locales still have identical key sets).

- [ ] **Step 3: Typecheck/build**

Run: `npm run build`
Expected: succeeds (no dangling import). Note: dangling `t()` keys are NOT type-checked, which is why Step 3 of Task 1.1's grep is the real guard.

- [ ] **Step 4: Commit** (stage only touched files — never `git add -A`; `docs/` holds the untracked spec/plan)

```bash
git add src/router.ts src/components/GlobalTopBar.vue src/components/ProjectChrome.vue \
        src/views/ProjectHomeView.vue src/i18n/ja.ts src/i18n/vi.ts
git rm src/views/TranslationView.vue
git commit -m "feat(translation): remove placeholder Translation tab and its i18n keys"
```

---

## Chunk 2: Rust core — error variant + Backlog read/write

### Task 2.1: Add `AppError::Tool` variant

**Files:**
- Modify: `src-tauri/src/error.rs`

- [ ] **Step 1: Add the variant**

In `src-tauri/src/error.rs`, add to the `AppError` enum (after `Network`):

```rust
    #[error("tool error: {0}")]
    Tool(String),
```

The existing `Serialize` impl serializes via `Display`, so no other change is needed.

- [ ] **Step 2: Build**

Run: `cd src-tauri && cargo build`
Expected: compiles.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/error.rs
git commit -m "feat(error): add AppError::Tool for external CLI failures"
```

### Task 2.2: Backlog connector — data structs + `build()` + form helpers

**Files:**
- Modify: `src-tauri/src/connectors/backlog.rs`

- [ ] **Step 1: Add serializable structs**

At the top of `src-tauri/src/connectors/backlog.rs` (after imports), add:

```rust
#[derive(Debug, Clone, serde::Serialize)]
pub struct BacklogIssueDetail {
    pub issue_key: String,
    pub summary: String,
    pub description: Option<String>,
    pub status: String,
    pub project_id: i64,
    pub assignee_id: Option<i64>,
    pub assignee_name: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct BacklogComment {
    pub id: i64,
    pub author: Option<String>,
    pub created: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct BacklogUser {
    pub id: i64,
    pub name: String,
}
```

- [ ] **Step 2: Add a `build()` constructor from config+secret**

Still in `backlog.rs`, add (used by commands so they get the concrete type, not a `dyn` trait object):

```rust
/// Build a `BacklogConnector` from a decrypted config triple (same shape as
/// `connectors::build_connector`, but returns the concrete type so callers can
/// use the read/write methods below).
pub fn build(config_json: &str, secret: &[u8]) -> AppResult<BacklogConnector> {
    let cfg: serde_json::Value = serde_json::from_str(config_json)
        .map_err(|e| AppError::Invalid(format!("config_json: {e}")))?;
    let space = cfg["space_url"]
        .as_str()
        .ok_or_else(|| AppError::Invalid("config missing space_url".into()))?;
    Ok(BacklogConnector::new(
        format!("https://{}", space),
        String::from_utf8_lossy(secret).to_string(),
    ))
}
```

- [ ] **Step 3: Add form (POST/PATCH) helpers**

Inside `impl BacklogConnector`, add helpers next to `get_json`. reqwest's `.form()` needs no extra Cargo feature; repeated keys (`notifiedUserId[]`) serialize correctly from a `&[(&str, String)]`:

```rust
    async fn send_form(
        &self,
        method: reqwest::Method,
        path: &str,
        form: &[(&str, String)],
    ) -> AppResult<serde_json::Value> {
        let resp = self
            .client
            .request(method, self.url(path))
            .query(&[("apiKey", &self.api_key)])
            .form(form)
            .send()
            .await
            .map_err(crate::connectors::net_err)?;
        if !resp.status().is_success() {
            return Err(AppError::Network(format!(
                "backlog {} on {}",
                resp.status(),
                path
            )));
        }
        resp.json().await.map_err(crate::connectors::net_err)
    }
```

- [ ] **Step 4: Build**

Run: `cd src-tauri && cargo build`
Expected: compiles (unused-method warnings are fine until wired up).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/connectors/backlog.rs
git commit -m "feat(backlog): add issue/comment/user structs, build(), form helper"
```

### Task 2.3: Backlog `get_issue` + `get_comments` (TDD)

**Files:**
- Modify: `src-tauri/src/connectors/backlog.rs` (impl + `#[cfg(test)]`)

- [ ] **Step 1: Write failing tests**

Add to the existing `mod tests` in `backlog.rs`:

```rust
    #[tokio::test]
    async fn get_issue_maps_detail() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues/PROJ-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "issueKey":"PROJ-1","summary":"ログイン","description":"詳細",
                "projectId":5,"status":{"name":"Open"},
                "assignee":{"id":7,"name":"田中"}
            })))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let d = c.get_issue("PROJ-1").await.unwrap();
        assert_eq!(d.issue_key, "PROJ-1");
        assert_eq!(d.summary, "ログイン");
        assert_eq!(d.description.as_deref(), Some("詳細"));
        assert_eq!(d.project_id, 5);
        assert_eq!(d.assignee_id, Some(7));
        assert_eq!(d.assignee_name.as_deref(), Some("田中"));
        assert!(d.url.ends_with("/view/PROJ-1"));
    }

    #[tokio::test]
    async fn get_comments_maps_and_orders() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues/PROJ-1/comments"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"id":11,"content":"最初","created":"2026-07-10T00:00:00Z","createdUser":{"name":"A"}},
                {"id":12,"content":"次","created":"2026-07-11T00:00:00Z","createdUser":{"name":"B"}}
            ])))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let cs = c.get_comments("PROJ-1").await.unwrap();
        assert_eq!(cs.len(), 2);
        assert_eq!(cs[0].id, 11);
        assert_eq!(cs[0].content.as_deref(), Some("最初"));
        assert_eq!(cs[0].author.as_deref(), Some("A"));
    }
```

- [ ] **Step 2: Run — expect FAIL**

Run: `cd src-tauri && cargo test connectors::backlog::tests::get_issue_maps_detail connectors::backlog::tests::get_comments_maps_and_orders`
Expected: FAIL (methods don't exist / won't compile).

- [ ] **Step 3: Implement the methods**

Inside `impl BacklogConnector`:

```rust
    pub async fn get_issue(&self, issue_key: &str) -> AppResult<BacklogIssueDetail> {
        let v = self
            .get_json(&format!("/api/v2/issues/{}", issue_key), &[])
            .await?;
        Ok(BacklogIssueDetail {
            issue_key: v["issueKey"].as_str().unwrap_or(issue_key).to_string(),
            summary: v["summary"].as_str().unwrap_or("").to_string(),
            description: v["description"].as_str().map(|s| s.to_string()),
            status: v["status"]["name"].as_str().unwrap_or("").to_string(),
            project_id: v["projectId"].as_i64().unwrap_or(0),
            assignee_id: v["assignee"]["id"].as_i64(),
            assignee_name: v["assignee"]["name"].as_str().map(|s| s.to_string()),
            url: format!("{}/view/{}", self.base, issue_key),
        })
    }

    /// Fetch up to 100 comments, oldest first.
    pub async fn get_comments(&self, issue_key: &str) -> AppResult<Vec<BacklogComment>> {
        let v = self
            .get_json(
                &format!("/api/v2/issues/{}/comments", issue_key),
                &[("count", "100"), ("order", "asc")],
            )
            .await?;
        let arr = v.as_array().ok_or_else(|| {
            AppError::Network("backlog: expected JSON array for comments".into())
        })?;
        Ok(arr
            .iter()
            .map(|c| BacklogComment {
                id: c["id"].as_i64().unwrap_or(0),
                author: c["createdUser"]["name"].as_str().map(|s| s.to_string()),
                created: c["created"].as_str().map(|s| s.to_string()),
                content: c["content"].as_str().map(|s| s.to_string()),
            })
            .collect())
    }
```

- [ ] **Step 4: Run — expect PASS**

Run: `cd src-tauri && cargo test connectors::backlog::tests::get_issue_maps_detail connectors::backlog::tests::get_comments_maps_and_orders`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/connectors/backlog.rs
git commit -m "feat(backlog): fetch issue detail and comments"
```

### Task 2.4: Backlog `get_project_users`, `update_issue`, `add_comment` (TDD)

**Files:**
- Modify: `src-tauri/src/connectors/backlog.rs` (impl + tests)

- [ ] **Step 1: Write failing tests**

Add to `mod tests` (uses `wiremock::matchers::body_string_contains` — add it to the `use` line):

```rust
    #[tokio::test]
    async fn get_project_users_maps() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/projects/5/users"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"id":7,"name":"田中"},{"id":8,"name":"佐藤"}
            ])))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let us = c.get_project_users(5).await.unwrap();
        assert_eq!(us.len(), 2);
        assert_eq!(us[0].id, 7);
        assert_eq!(us[1].name, "佐藤");
    }

    #[tokio::test]
    async fn update_issue_sends_summary_assignee_notify() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/api/v2/issues/PROJ-1"))
            .and(body_string_contains("summary=New"))
            .and(body_string_contains("assigneeId=8"))
            .and(body_string_contains("notifiedUserId"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":1})))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        c.update_issue("PROJ-1", Some("New"), Some(8), &[7, 8], None)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn add_comment_sends_content_and_notify() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v2/issues/PROJ-1/comments"))
            .and(body_string_contains("content="))
            .and(body_string_contains("notifiedUserId"))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id":99,"content":"dịch","created":"2026-07-12T00:00:00Z","createdUser":{"name":"me"}
            })))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let out = c.add_comment("PROJ-1", "dịch", &[7]).await.unwrap();
        assert_eq!(out.id, 99);
    }
```

- [ ] **Step 2: Run — expect FAIL**

Run: `cd src-tauri && cargo test connectors::backlog::tests::get_project_users_maps connectors::backlog::tests::update_issue_sends_summary_assignee_notify connectors::backlog::tests::add_comment_sends_content_and_notify`
Expected: FAIL.

- [ ] **Step 3: Implement**

Inside `impl BacklogConnector`:

```rust
    pub async fn get_project_users(&self, project_id: i64) -> AppResult<Vec<BacklogUser>> {
        let v = self
            .get_json(&format!("/api/v2/projects/{}/users", project_id), &[])
            .await?;
        let arr = v.as_array().ok_or_else(|| {
            AppError::Network("backlog: expected JSON array for project users".into())
        })?;
        Ok(arr
            .iter()
            .filter_map(|u| {
                Some(BacklogUser {
                    id: u["id"].as_i64()?,
                    name: u["name"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect())
    }

    /// PATCH an issue. Any of summary/assignee/comment may be set; `notified` adds
    /// `notifiedUserId[]` so Backlog notifies those users of this update.
    pub async fn update_issue(
        &self,
        issue_key: &str,
        summary: Option<&str>,
        assignee_id: Option<i64>,
        notified: &[i64],
        comment: Option<&str>,
    ) -> AppResult<()> {
        let mut form: Vec<(&str, String)> = Vec::new();
        if let Some(s) = summary {
            form.push(("summary", s.to_string()));
        }
        if let Some(a) = assignee_id {
            form.push(("assigneeId", a.to_string()));
        }
        if let Some(c) = comment {
            form.push(("comment", c.to_string()));
        }
        for id in notified {
            form.push(("notifiedUserId[]", id.to_string()));
        }
        self.send_form(
            reqwest::Method::PATCH,
            &format!("/api/v2/issues/{}", issue_key),
            &form,
        )
        .await
        .map(|_| ())
    }

    pub async fn add_comment(
        &self,
        issue_key: &str,
        content: &str,
        notified: &[i64],
    ) -> AppResult<BacklogComment> {
        let mut form: Vec<(&str, String)> = vec![("content", content.to_string())];
        for id in notified {
            form.push(("notifiedUserId[]", id.to_string()));
        }
        let v = self
            .send_form(
                reqwest::Method::POST,
                &format!("/api/v2/issues/{}/comments", issue_key),
                &form,
            )
            .await?;
        Ok(BacklogComment {
            id: v["id"].as_i64().unwrap_or(0),
            author: v["createdUser"]["name"].as_str().map(|s| s.to_string()),
            created: v["created"].as_str().map(|s| s.to_string()),
            content: v["content"].as_str().map(|s| s.to_string()),
        })
    }
```

Also update the test `use` line to:
`use wiremock::matchers::{body_string_contains, method, path, query_param};`

- [ ] **Step 4: Run — expect PASS + full suite**

Run: `cd src-tauri && cargo test connectors::backlog`
Expected: PASS (all backlog tests, incl. existing ones).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/connectors/backlog.rs
git commit -m "feat(backlog): project users, update issue, add comment"
```

---

## Chunk 3: Rust core — Claude CLI translator

### Task 3.1: Translator types, prompt build, response parse (TDD, pure)

**Files:**
- Create: `src-tauri/src/ai/mod.rs`
- Create: `src-tauri/src/ai/claude_cli.rs`
- Modify: `src-tauri/src/lib.rs` (add `mod ai;`)

- [ ] **Step 1: Create module skeleton + declare it**

Create `src-tauri/src/ai/mod.rs`:

```rust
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
    async fn translate(
        &self,
        items: &[TranslateItem],
        target_lang: &str,
    ) -> AppResult<Vec<TranslatedItem>>;
}
```

In `src-tauri/src/lib.rs`, add `mod ai;` next to the other `mod` lines (after `mod connectors;`).

Create `src-tauri/src/ai/claude_cli.rs` with the pure helpers only (impl comes in 3.2):

```rust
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
```

- [ ] **Step 2: Write failing tests**

Append to `src-tauri/src/ai/claude_cli.rs`:

```rust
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
```

- [ ] **Step 3: Run — expect PASS** (helpers already written)

Run: `cd src-tauri && cargo test ai::claude_cli::tests`
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/ai/mod.rs src-tauri/src/ai/claude_cli.rs src-tauri/src/lib.rs
git commit -m "feat(ai): translator trait + Claude CLI prompt/response helpers"
```

### Task 3.2: Binary discovery + `ClaudeCliTranslator` + availability (TDD where pure)

**Files:**
- Modify: `src-tauri/src/ai/claude_cli.rs`

- [ ] **Step 1: Write failing test for probe dirs**

Add to the `tests` module:

```rust
    #[test]
    fn probe_dirs_includes_common_locations() {
        let dirs = probe_dirs();
        assert!(dirs.iter().any(|d| d.contains("/opt/homebrew/bin")));
        assert!(dirs.iter().any(|d| d.contains(".claude/local")));
    }
```

- [ ] **Step 2: Run — expect FAIL**

Run: `cd src-tauri && cargo test ai::claude_cli::tests::probe_dirs_includes_common_locations`
Expected: FAIL (`probe_dirs` not defined).

- [ ] **Step 3: Implement discovery + translator**

Add to `claude_cli.rs` (top-level, above tests). GUI apps on macOS inherit a minimal `PATH`, so probing explicit dirs is required, not optional:

```rust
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
        let bin = resolve_claude_bin().ok_or_else(|| {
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
        parse_response(&String::from_utf8_lossy(&out.stdout))
    }
}
```

- [ ] **Step 4: Run — expect PASS + clippy**

Run: `cd src-tauri && cargo test ai::claude_cli && cargo clippy`
Expected: PASS; clippy clean.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/ai/claude_cli.rs
git commit -m "feat(ai): Claude CLI binary discovery + ClaudeCliTranslator"
```

---

## Chunk 4: Rust core — repository + settings plumbing

### Task 4.1: `repository/tasks.rs` — `get_task` + `set_title` (TDD)

**Files:**
- Modify: `src-tauri/src/repository/tasks.rs`

- [ ] **Step 1: Write failing test**

Add to `mod tests` in `tasks.rs`:

```rust
    #[tokio::test]
    async fn get_task_and_set_title() {
        let p = pool("get_set_title").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        upsert_from_source(
            &p,
            &SourceTaskInput {
                source: "backlog".into(),
                external_id: "PROJ-1".into(),
                project_id: pid,
                title: "orig".into(),
                description: None,
                url: None,
                priority: None,
                due_date: None,
                relation: "assigned".into(),
                source_status_closed: false,
                source_updated: None,
            },
        )
        .await
        .unwrap();
        let all = list_tasks(&p, TaskFilter { source: Some("backlog".into()), ..Default::default() })
            .await
            .unwrap();
        let id = all[0].id;
        let got = get_task(&p, id).await.unwrap().unwrap();
        assert_eq!(got.external_id.as_deref(), Some("PROJ-1"));
        set_title(&p, id, "orig / dịch").await.unwrap();
        assert_eq!(get_task(&p, id).await.unwrap().unwrap().title, "orig / dịch");
        assert!(get_task(&p, 999_999).await.unwrap().is_none());
    }
```

- [ ] **Step 2: Run — expect FAIL**

Run: `cd src-tauri && cargo test repository::tasks::tests::get_task_and_set_title`
Expected: FAIL.

- [ ] **Step 3: Implement**

Add to `tasks.rs` (near `set_status`):

```rust
/// Fetch a single task by id (used to resolve issueKey/source for Backlog commands).
pub async fn get_task(pool: &SqlitePool, id: i64) -> AppResult<Option<Task>> {
    Ok(sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id=?")
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

/// Update just the cached title (after pushing a translated title to the source).
pub async fn set_title(pool: &SqlitePool, id: i64, title: &str) -> AppResult<()> {
    sqlx::query("UPDATE tasks SET title=?, updated_at=? WHERE id=?")
        .bind(title)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
```

Add `use crate::models::Task;` if not already imported (it imports `Task` already via line 2).

- [ ] **Step 4: Run — expect PASS**

Run: `cd src-tauri && cargo test repository::tasks::tests::get_task_and_set_title`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/repository/tasks.rs
git commit -m "feat(repo): get_task by id + set_title"
```

### Task 4.2: Settings — expose `ai_model` + `translate_target_lang` (TDD)

**Files:**
- Modify: `src-tauri/src/repository/settings.rs`
- Modify: `src-tauri/src/commands/settings.rs`

- [ ] **Step 1: Update the defaults test + write a stored-value assertion**

In `settings.rs` tests, update `get_settings_tra_ve_mac_dinh_khi_trong` to include the new fields, and extend `get_settings_doc_gia_tri_da_luu`:

```rust
        // in defaults test — add to the AppSettings literal:
        ai_model: "".into(),
        translate_target_lang: "vi".into(),
```
```rust
        // add to get_settings_doc_gia_tri_da_luu:
        set_setting(&pool, "ai_model", "claude-opus-4-8").await.unwrap();
        set_setting(&pool, "translate_target_lang", "ja").await.unwrap();
        // ...after get_settings:
        assert_eq!(s.ai_model, "claude-opus-4-8");
        assert_eq!(s.translate_target_lang, "ja");
```

- [ ] **Step 2: Run — expect FAIL**

Run: `cd src-tauri && cargo test repository::settings`
Expected: FAIL (fields don't exist).

- [ ] **Step 3: Implement**

In `settings.rs`, add two fields to `AppSettings`:

```rust
    pub ai_model: String,
    pub translate_target_lang: String,
```

And in `get_settings(...)`, before the `Ok(AppSettings { … })`:

```rust
    let ai_model = get_meta(pool, "ai_model").await?.unwrap_or_default();
    let translate_target_lang = get_meta(pool, "translate_target_lang")
        .await?
        .unwrap_or_else(|| "vi".into());
```

and add `ai_model, translate_target_lang` to the struct literal.

In `commands/settings.rs`, extend the `ALLOWED` array:

```rust
    const ALLOWED: &[&str] = &[
        "theme", "timezone", "language", "poll_minutes", "tray_enabled",
        "ai_model", "translate_target_lang",
    ];
```

- [ ] **Step 4: Run — expect PASS**

Run: `cd src-tauri && cargo test repository::settings`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/repository/settings.rs src-tauri/src/commands/settings.rs
git commit -m "feat(settings): persist ai_model + translate_target_lang"
```

---

## Chunk 5: Rust core — commands + registration

### Task 5.1: `commands/translate.rs` (translate + CLI check)

**Files:**
- Create: `src-tauri/src/commands/translate.rs`
- Modify: `src-tauri/src/commands/mod.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Create the command module**

Create `src-tauri/src/commands/translate.rs`:

```rust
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
```

- [ ] **Step 2: Register**

In `src-tauri/src/commands/mod.rs` add `pub mod translate;`.
In `src-tauri/src/lib.rs` `generate_handler!` add:
```rust
            commands::translate::translate_texts_cmd,
            commands::translate::check_claude_cli_cmd,
```

- [ ] **Step 3: Build + clippy**

Run: `cd src-tauri && cargo build && cargo clippy`
Expected: compiles, clippy clean.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/commands/translate.rs src-tauri/src/commands/mod.rs src-tauri/src/lib.rs
git commit -m "feat(commands): translate_texts_cmd + check_claude_cli_cmd"
```

### Task 5.2: `commands/backlog.rs` (issue, users, submit) + submit logic test

**Files:**
- Create: `src-tauri/src/commands/backlog.rs`
- Modify: `src-tauri/src/commands/mod.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Write a failing unit test for the notify-target decision**

The notify routing is the one bit of pure logic worth isolating. Create `src-tauri/src/commands/backlog.rs` with the helper + test first:

```rust
/// Decide where the single notification is carried, to avoid duplicate pings:
/// - if the issue itself changes (title/assignee) → notify on the PATCH;
/// - else if there are new comments → notify on the FIRST comment;
/// - else → nowhere (no-op).
/// Returns (notify_on_patch, index_of_comment_to_notify_or_None).
pub(crate) fn notify_plan(
    has_meta: bool,
    comment_count: usize,
) -> (bool, Option<usize>) {
    if has_meta {
        (true, None)
    } else if comment_count > 0 {
        (false, Some(0))
    } else {
        (false, None)
    }
}

#[cfg(test)]
mod tests {
    use super::notify_plan;

    #[test]
    fn notify_goes_to_patch_when_meta_changes() {
        assert_eq!(notify_plan(true, 3), (true, None));
    }
    #[test]
    fn notify_goes_to_first_comment_when_only_comments() {
        assert_eq!(notify_plan(false, 2), (false, Some(0)));
    }
    #[test]
    fn notify_noop_when_nothing() {
        assert_eq!(notify_plan(false, 0), (false, None));
    }
}
```

- [ ] **Step 2: Declare the module and run the tests — expect PASS**

Add `pub mod backlog;` to `src-tauri/src/commands/mod.rs`, then:
Run: `cd src-tauri && cargo test commands::backlog::tests`
Expected: PASS for these three (they only exercise the pure `notify_plan` helper, which ships in Step 1 — this task is not strict red-green TDD because the helper has no dependencies). If it fails to compile, fix the module declaration first.

- [ ] **Step 3: Implement the commands**

Prepend to `src-tauri/src/commands/backlog.rs` (above `notify_plan`):

```rust
use crate::connectors::backlog::{self, BacklogComment, BacklogIssueDetail, BacklogUser};
use crate::error::{AppError, AppResult};
use crate::Vault;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tauri::State;

fn require_store(vault: &Vault) -> AppResult<crate::crypto::CredentialStore> {
    vault.0.lock().unwrap().as_ref().cloned().ok_or(AppError::Locked)
}

/// Resolve a local task id to (issueKey, BacklogConnector). Errors: NotFound,
/// Invalid (not a backlog task / no external_id / no secret), Locked.
async fn backlog_for_task(
    task_id: i64,
    pool: &SqlitePool,
    store: &crate::crypto::CredentialStore,
) -> AppResult<(String, backlog::BacklogConnector)> {
    let task = crate::repository::tasks::get_task(pool, task_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if task.source != "backlog" {
        return Err(AppError::Invalid("not a backlog task".into()));
    }
    let key = task
        .external_id
        .ok_or_else(|| AppError::Invalid("task has no external_id".into()))?;
    let (cfg, secret) = crate::repository::source_configs::read_config(pool, "backlog", store)
        .await?
        .ok_or(AppError::NotFound)?;
    let secret = secret.ok_or_else(|| AppError::Invalid("no backlog secret".into()))?;
    let conn = backlog::build(&cfg, &secret)?;
    Ok((key, conn))
}

#[derive(Serialize)]
pub struct BacklogIssuePayload {
    pub detail: BacklogIssueDetail,
    pub comments: Vec<BacklogComment>,
}

#[tauri::command]
pub async fn get_backlog_issue_cmd(
    task_id: i64,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<BacklogIssuePayload> {
    let store = require_store(&vault)?;
    let (key, conn) = backlog_for_task(task_id, &pool, &store).await?;
    let detail = conn.get_issue(&key).await?;
    let comments = conn.get_comments(&key).await?;
    Ok(BacklogIssuePayload { detail, comments })
}

#[tauri::command]
pub async fn get_backlog_project_users_cmd(
    task_id: i64,
    project_id: i64,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<Vec<BacklogUser>> {
    let store = require_store(&vault)?;
    let (_key, conn) = backlog_for_task(task_id, &pool, &store).await?;
    conn.get_project_users(project_id).await
}

#[derive(Deserialize)]
pub struct SubmitTranslationPayload {
    pub task_id: i64,
    pub new_title: Option<String>,
    pub comments: Vec<String>,
    pub assignee_id: Option<i64>,
    pub notified_user_ids: Vec<i64>,
}

#[tauri::command]
pub async fn submit_backlog_translation_cmd(
    payload: SubmitTranslationPayload,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    let store = require_store(&vault)?;
    let (key, conn) = backlog_for_task(payload.task_id, &pool, &store).await?;

    let has_meta = payload.new_title.is_some() || payload.assignee_id.is_some();
    let (notify_patch, notify_comment_idx) = notify_plan(has_meta, payload.comments.len());

    if has_meta {
        let notified: &[i64] = if notify_patch { &payload.notified_user_ids } else { &[] };
        conn.update_issue(
            &key,
            payload.new_title.as_deref(),
            payload.assignee_id,
            notified,
            None,
        )
        .await?;
    }
    for (i, content) in payload.comments.iter().enumerate() {
        let notified: &[i64] = if notify_comment_idx == Some(i) {
            &payload.notified_user_ids
        } else {
            &[]
        };
        conn.add_comment(&key, content, notified).await?;
    }
    if let Some(t) = &payload.new_title {
        crate::repository::tasks::set_title(&pool, payload.task_id, t).await?;
    }
    Ok(())
}
```

Note: this requires `BacklogConnector` to be nameable — it already is `pub struct BacklogConnector`. Confirm `read_config` exists in `repository/source_configs.rs` with signature `read_config(pool, source, store) -> AppResult<Option<(String, Option<Vec<u8>>)>>`; if the tuple shape differs, adapt the destructuring (it's the same call `test_connection_cmd` uses).

- [ ] **Step 4: Register the commands**

In `src-tauri/src/lib.rs` `generate_handler!` add:
```rust
            commands::backlog::get_backlog_issue_cmd,
            commands::backlog::get_backlog_project_users_cmd,
            commands::backlog::submit_backlog_translation_cmd,
```

- [ ] **Step 5: Build, test, clippy**

Run: `cd src-tauri && cargo build && cargo test && cargo clippy`
Expected: all PASS; clippy clean.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/commands/backlog.rs src-tauri/src/commands/mod.rs src-tauri/src/lib.rs
git commit -m "feat(commands): backlog issue/users fetch + translation submit"
```

---

## Chunk 6: Frontend — types, API, settings

### Task 6.1: Types + API wrappers

**Files:**
- Modify: `src/types.ts`
- Create: `src/api/backlog.ts`

- [ ] **Step 1: Extend `types.ts`**

In `src/types.ts`:
- Add to `AppSettings`:
  ```ts
    ai_model: string
    translate_target_lang: 'vi' | 'ja'
  ```
- Change `SettingKey` to:
  ```ts
  export type SettingKey = 'theme' | 'timezone' | 'language' | 'poll_minutes' | 'tray_enabled' | 'ai_model' | 'translate_target_lang'
  ```
- Append new interfaces:
  ```ts
  export interface BacklogUser { id: number; name: string }
  export interface BacklogComment { id: number; author: string | null; created: string | null; content: string | null }
  export interface BacklogIssueDetail {
    issue_key: string; summary: string; description: string | null; status: string;
    project_id: number; assignee_id: number | null; assignee_name: string | null; url: string
  }
  export interface BacklogIssuePayload { detail: BacklogIssueDetail; comments: BacklogComment[] }
  export interface TranslateItem { id: string; text: string }
  export interface TranslatedItem { id: string; translated: string }
  export interface SubmitTranslationPayload {
    task_id: number; new_title: string | null; comments: string[];
    assignee_id: number | null; notified_user_ids: number[]
  }
  ```

- [ ] **Step 2: Create `src/api/backlog.ts`**

```ts
import { invoke } from '@tauri-apps/api/core'
import type {
  BacklogIssuePayload, BacklogUser, TranslateItem, TranslatedItem, SubmitTranslationPayload,
} from '../types'

// Top-level command args are camelCase (Tauri maps to snake_case Rust params).
export const getBacklogIssue = (taskId: number) =>
  invoke<BacklogIssuePayload>('get_backlog_issue_cmd', { taskId })

export const getBacklogProjectUsers = (taskId: number, projectId: number) =>
  invoke<BacklogUser[]>('get_backlog_project_users_cmd', { taskId, projectId })

export const checkClaudeCli = () => invoke<boolean>('check_claude_cli_cmd')

export const translateTexts = (items: TranslateItem[], targetLang?: string) =>
  invoke<TranslatedItem[]>('translate_texts_cmd', { items, targetLang })

// `payload` is a nested object → its fields keep serde snake_case.
export const submitBacklogTranslation = (payload: SubmitTranslationPayload) =>
  invoke<void>('submit_backlog_translation_cmd', { payload })
```

- [ ] **Step 3: Typecheck**

Run: `npm run build`
Expected: succeeds (the settings store still supplies defaults for the new fields — done in 6.2; if build runs before 6.2 it still passes because `AppSettings` is only constructed in the store).

- [ ] **Step 4: Commit**

```bash
git add src/types.ts src/api/backlog.ts
git commit -m "feat(api): backlog + translate client wrappers and types"
```

### Task 6.2: Settings store + AI panel

**Files:**
- Modify: `src/stores/settings.ts`
- Modify: `src/views/SettingsView.vue`
- Modify: `src/i18n/ja.ts`, `src/i18n/vi.ts`

- [ ] **Step 1: Store defaults + setters**

In `src/stores/settings.ts`:
- Add to `DEFAULTS`: `ai_model: '', translate_target_lang: 'vi',` (cast object stays `AppSettings`).
- Add actions:
  ```ts
    async setAiModel(model: string) {
      this.settings.ai_model = model
      await setSetting('ai_model', model)
    },
    async setTargetLang(lang: AppSettings['translate_target_lang']) {
      this.settings.translate_target_lang = lang
      await setSetting('translate_target_lang', lang)
    },
  ```

- [ ] **Step 2: Add i18n keys to BOTH locales**

Under `settings` in both `ja.ts` and `vi.ts`, add keys (values per locale):
`aiModel`, `aiModelDesc`, `targetLang`, `targetLangDesc`, `cliStatus`, `cliInstalled`, `cliMissing`. Keep the existing `navAi`, `aiProvider`, `model`, `modelDesc` if reused; remove now-unused AI keys (`provider`, `apiKey`, `apiKeyDesc`, `dpa`, `dpaDesc`, `pii`, `piiDesc`, `budget`, `budgetCap`, `budgetCapDesc`, `usedThisMonth`, `changeKey`, `aiProviderDesc`) from **both** files. Run the parity test after.

Example (vi):
```ts
    aiModel: 'Model dịch',
    aiModelDesc: 'Model Claude dùng để dịch.',
    targetLang: 'Ngôn ngữ đích',
    targetLangDesc: 'Dịch sang ngôn ngữ này (tự động phát hiện ngôn ngữ nguồn).',
    cliStatus: 'Claude CLI',
    cliInstalled: 'Đã phát hiện Claude CLI',
    cliMissing: 'Không tìm thấy Claude CLI — cài Claude Code và đăng nhập để dùng chức năng dịch.',
```
Example (ja):
```ts
    aiModel: '翻訳モデル',
    aiModelDesc: '翻訳に使う Claude モデル。',
    targetLang: '翻訳先の言語',
    targetLangDesc: 'この言語へ翻訳します（元の言語は自動判定）。',
    cliStatus: 'Claude CLI',
    cliInstalled: 'Claude CLI を検出しました',
    cliMissing: 'Claude CLI が見つかりません — Claude Code をインストールしてログインしてください。',
```

- [ ] **Step 3: Replace the AI panel markup**

In `src/views/SettingsView.vue`, replace the `<section v-show="panel === 'ai'">` contents with a real panel bound to the store. Remove the Budget card entirely. Model options are a fixed list:

```vue
          <section v-show="panel === 'ai'">
            <div class="card">
              <div class="card-h">{{ t('settings.aiProvider') }}</div>
              <div class="card-b">
                <div class="row">
                  <div><div class="lbl">{{ t('settings.aiModel') }}</div><div class="d">{{ t('settings.aiModelDesc') }}</div></div>
                  <select class="input" :value="settings.settings.ai_model" @change="onModel($event)">
                    <option value="">Claude Code default</option>
                    <option value="claude-opus-4-8">Opus 4.8</option>
                    <option value="claude-sonnet-5">Sonnet 5</option>
                    <option value="claude-haiku-4-5-20251001">Haiku 4.5</option>
                  </select>
                </div>
                <div class="row">
                  <div><div class="lbl">{{ t('settings.targetLang') }}</div><div class="d">{{ t('settings.targetLangDesc') }}</div></div>
                  <div class="seg">
                    <button :class="{ on: settings.settings.translate_target_lang === 'vi' }" @click="onTargetLang('vi')">VI</button>
                    <button :class="{ on: settings.settings.translate_target_lang === 'ja' }" @click="onTargetLang('ja')">JA</button>
                  </div>
                </div>
                <div class="row">
                  <div><div class="lbl">{{ t('settings.cliStatus') }}</div>
                    <div class="d">{{ cliOk === null ? '…' : cliOk ? t('settings.cliInstalled') : t('settings.cliMissing') }}</div>
                  </div>
                </div>
              </div>
            </div>
          </section>
```

Add to `<script setup>`:
```ts
import { checkClaudeCli } from '../api/backlog'
const cliOk = ref<boolean | null>(null)
async function onModel(e: Event) {
  await settings.setAiModel((e.target as HTMLSelectElement).value)
  flash(t('settings.saved'))
}
async function onTargetLang(l: 'vi' | 'ja') {
  await settings.setTargetLang(l)
  flash(t('settings.saved'))
}
```
In `onMounted`, after `await settings.load()`: `try { cliOk.value = await checkClaudeCli() } catch { cliOk.value = false }`.
Remove the now-unused `sw.dpa`, `sw.pii` (leave `sw.jp/vn/os/slack/autoUpdate` used by other panels) — check for template references before deleting.

- [ ] **Step 4: Parity + build**

Run: `npx vitest run src/i18n/__tests__/parity.spec.ts && npm run build`
Expected: PASS + build succeeds.

- [ ] **Step 5: Commit**

```bash
git add src/stores/settings.ts src/views/SettingsView.vue src/i18n/ja.ts src/i18n/vi.ts
git commit -m "feat(settings): real AI panel (model, target lang, Claude CLI status)"
```

---

## Chunk 7: Frontend — task detail rebuild + review modal

### Task 7.1: Title-split helper (TDD, pure)

**Files:**
- Create: `src/utils/translation.ts`
- Test: `src/utils/__tests__/translation.spec.ts`

- [ ] **Step 1: Write failing test**

Create `src/utils/__tests__/translation.spec.ts`:

```ts
import { describe, it, expect } from 'vitest'
import { originalBase, assembleTitle } from '../translation'

describe('title translation helpers', () => {
  it('originalBase is the whole title when there is no slash', () => {
    expect(originalBase('ログイン')).toBe('ログイン')
  })
  it('originalBase is the text before the first slash', () => {
    expect(originalBase('ログイン / cũ')).toBe('ログイン')
  })
  it('originalBase trims surrounding spaces', () => {
    expect(originalBase('  A / B / C ')).toBe('A')
  })
  it('assembleTitle joins base and translation', () => {
    expect(assembleTitle('ログイン', 'Đăng nhập')).toBe('ログイン / Đăng nhập')
  })
  it('assembleTitle re-translating replaces the old translation', () => {
    expect(assembleTitle('ログイン / cũ', 'mới')).toBe('ログイン / mới')
  })
})
```

- [ ] **Step 2: Run — expect FAIL**

Run: `npx vitest run src/utils/__tests__/translation.spec.ts`
Expected: FAIL (module missing).

- [ ] **Step 3: Implement**

Create `src/utils/translation.ts`:

```ts
/** The original-language part of a title: text before the first "/", trimmed. */
export function originalBase(title: string): string {
  const i = title.indexOf('/')
  return (i === -1 ? title : title.slice(0, i)).trim()
}

/** Final title = "<originalBase> / <translation>". */
export function assembleTitle(currentTitle: string, translation: string): string {
  return `${originalBase(currentTitle)} / ${translation.trim()}`
}
```

- [ ] **Step 4: Run — expect PASS**

Run: `npx vitest run src/utils/__tests__/translation.spec.ts`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/utils/translation.ts src/utils/__tests__/translation.spec.ts
git commit -m "feat(translation): title split/assemble helpers"
```

### Task 7.2: Review modal component

**Files:**
- Create: `src/components/ReviewTranslationModal.vue`
- Modify: `src/i18n/ja.ts`, `src/i18n/vi.ts` (add `reviewTranslation.*`)

- [ ] **Step 1: Add i18n keys to BOTH locales**

Add a `reviewTranslation` block to both `ja.ts` and `vi.ts` with keys: `title`, `titleField`, `descriptionField`, `commentField`, `include`, `notify`, `transferTo`, `keepAssignee`, `submit`, `submitting`, `preview`, `errorGeneric`. (vi + ja values.)

- [ ] **Step 2: Create the component**

Create `src/components/ReviewTranslationModal.vue`. Props: the current task title, the translated items (title/description/comments), and the project user list. Emits `close` and `submit` with the assembled payload pieces. Mirrors `NewTodoModal.vue` structure/styles.

```vue
<template>
  <div class="overlay" @click.self="$emit('close')">
    <div class="modal wide" role="dialog" aria-modal="true">
      <header class="modal-head">
        <h2>{{ t('reviewTranslation.title') }}</h2>
        <button type="button" class="btn-icon" @click="$emit('close')">×</button>
      </header>

      <div class="body">
        <!-- Title -->
        <div class="field" v-if="titleTr !== null">
          <span class="field-label">{{ t('reviewTranslation.titleField') }}</span>
          <input v-model="titleTr" type="text" />
          <div class="preview">{{ t('reviewTranslation.preview') }}: {{ assembleTitle(currentTitle, titleTr) }}</div>
        </div>

        <!-- Description -->
        <div class="field" v-if="descTr !== null">
          <label class="chk"><input type="checkbox" v-model="descInclude" /> {{ t('reviewTranslation.descriptionField') }}</label>
          <textarea v-model="descTr" :disabled="!descInclude"></textarea>
        </div>

        <!-- Comments -->
        <div class="field" v-for="c in commentTrs" :key="c.id">
          <label class="chk"><input type="checkbox" v-model="c.include" /> {{ t('reviewTranslation.commentField') }}</label>
          <textarea v-model="c.text" :disabled="!c.include"></textarea>
        </div>

        <div class="row">
          <div class="field">
            <span class="field-label">{{ t('reviewTranslation.notify') }}</span>
            <select multiple v-model="notifyIds" class="multi">
              <option v-for="u in users" :key="u.id" :value="u.id">{{ u.name }}</option>
            </select>
          </div>
          <div class="field">
            <span class="field-label">{{ t('reviewTranslation.transferTo') }}</span>
            <select v-model="assigneeId">
              <option :value="null">{{ t('reviewTranslation.keepAssignee') }}</option>
              <option v-for="u in users" :key="u.id" :value="u.id">{{ u.name }}</option>
            </select>
          </div>
        </div>

        <p v-if="error" class="pw-error">{{ error }}</p>
      </div>

      <div class="actions">
        <button type="button" class="btn btn-ghost" @click="$emit('close')">{{ t('todo.cancel') }}</button>
        <button type="button" class="btn btn-primary" :disabled="submitting || !hasSomething" @click="onSubmit">
          {{ submitting ? t('reviewTranslation.submitting') : t('reviewTranslation.submit') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { assembleTitle } from '../utils/translation'
import type { BacklogUser, SubmitTranslationPayload } from '../types'

const props = defineProps<{
  taskId: number
  currentTitle: string
  currentAssigneeId: number | null
  titleTranslation: string | null
  descriptionTranslation: string | null
  commentTranslations: { id: string; text: string }[]
  users: BacklogUser[]
}>()
const emit = defineEmits<{ close: []; submit: [payload: SubmitTranslationPayload] }>()
const { t } = useI18n()

const titleTr = ref<string | null>(props.titleTranslation)
const descTr = ref<string | null>(props.descriptionTranslation)
const descInclude = ref(props.descriptionTranslation !== null)
const commentTrs = reactive(props.commentTranslations.map((c) => ({ ...c, include: true })))
const notifyIds = ref<number[]>([])
const assigneeId = ref<number | null>(props.currentAssigneeId)
const submitting = ref(false)
const error = ref('')

const includedComments = computed(() => {
  const out: string[] = []
  if (descInclude.value && descTr.value && descTr.value.trim()) out.push(descTr.value.trim())
  for (const c of commentTrs) if (c.include && c.text.trim()) out.push(c.text.trim())
  return out
})
const newTitle = computed<string | null>(() => {
  if (!titleTr.value || !titleTr.value.trim()) return null
  const assembled = assembleTitle(props.currentTitle, titleTr.value)
  return assembled === props.currentTitle ? null : assembled
})
const assigneeChanged = computed(() =>
  assigneeId.value !== null && assigneeId.value !== props.currentAssigneeId ? assigneeId.value : null,
)
const hasSomething = computed(
  () => newTitle.value !== null || assigneeChanged.value !== null || includedComments.value.length > 0,
)

function onSubmit() {
  if (!hasSomething.value) return
  submitting.value = true
  error.value = ''
  emit('submit', {
    task_id: props.taskId,
    new_title: newTitle.value,
    comments: includedComments.value,
    assignee_id: assigneeChanged.value,
    notified_user_ids: notifyIds.value,
  })
}
defineExpose({
  fail(msg: string) { submitting.value = false; error.value = msg },
})
</script>

<style scoped>
/* reuse NewTodoModal look; widen the dialog */
.overlay { position: fixed; inset: 0; background: rgba(16,24,40,.5); display: flex; align-items: center; justify-content: center; padding: 1rem; }
.modal { background: var(--surface); padding: 1.5rem; border-radius: var(--radius-lg); width: 640px; max-width: 100%; box-shadow: var(--shadow-lg); }
.modal.wide { width: 680px; }
.modal-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 1rem; }
.body { display: flex; flex-direction: column; gap: 1rem; max-height: 62vh; overflow-y: auto; }
.field { display: flex; flex-direction: column; gap: .35rem; }
.row { display: flex; gap: 1rem; }
.row .field { flex: 1; }
.preview { font-size: 12px; color: var(--text-3); }
.chk { display: flex; gap: .5rem; align-items: center; font-size: 13px; font-weight: 600; }
.multi { min-height: 96px; }
.actions { display: flex; justify-content: flex-end; gap: .6rem; margin-top: 1rem; }
.pw-error { color: var(--red); margin: 0; font-size: var(--fs-sm); }
</style>
```

- [ ] **Step 3: Write a component test for payload assembly**

Create `src/components/__tests__/ReviewTranslationModal.spec.ts`:

```ts
import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import ReviewTranslationModal from '../ReviewTranslationModal.vue'
import ja from '../../i18n/ja'
import vi from '../../i18n/vi'

const i18n = createI18n({ legacy: false, locale: 'vi', messages: { ja, vi } })

function mountModal(props: Partial<any> = {}) {
  return mount(ReviewTranslationModal, {
    global: { plugins: [i18n] },
    props: {
      taskId: 1,
      currentTitle: 'ログイン',
      currentAssigneeId: 7,
      titleTranslation: 'Đăng nhập',
      descriptionTranslation: 'mô tả',
      commentTranslations: [{ id: 'c:11', text: 'bình luận' }],
      users: [{ id: 7, name: 'A' }, { id: 8, name: 'B' }],
      ...props,
    },
  })
}

describe('ReviewTranslationModal', () => {
  it('assembles a payload with title, comments, unchanged assignee → null', async () => {
    const w = mountModal()
    await w.find('.btn-primary').trigger('click')
    const payload = w.emitted('submit')![0][0] as any
    expect(payload.new_title).toBe('ログイン / Đăng nhập')
    expect(payload.comments).toEqual(['mô tả', 'bình luận'])
    expect(payload.assignee_id).toBeNull() // same as current
  })

  it('disables submit when nothing is included', () => {
    const w = mountModal({ titleTranslation: null, descriptionTranslation: null, commentTranslations: [] })
    expect((w.find('.btn-primary').element as HTMLButtonElement).disabled).toBe(true)
  })
})
```

> Uses the `@vue/test-utils` `emitted()` idiom (not an `$emit` spy — `defineEmits` captures its own reference at setup, so spying after mount would miss it). Drop the unused `vi` import if your lint flags it.

- [ ] **Step 4: Run tests + parity**

Run: `npx vitest run src/components/__tests__/ReviewTranslationModal.spec.ts src/i18n/__tests__/parity.spec.ts`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/components/ReviewTranslationModal.vue src/components/__tests__/ReviewTranslationModal.spec.ts src/i18n/ja.ts src/i18n/vi.ts
git commit -m "feat(translation): review modal with editable translations + notify/assignee"
```

### Task 7.3: Rewrite `TaskDetailView.vue` (Backlog branch + wiring)

**Files:**
- Modify: `src/views/TaskDetailView.vue`
- Modify: `src/i18n/ja.ts`, `src/i18n/vi.ts` (add `taskDetail.*` keys: `comments`, `noComments`, `translate`, `translating`, `unlockNeeded`, `cliMissing`, `submitDone`)

- [ ] **Step 1: Add i18n keys to BOTH locales**

Add under `taskDetail` in both files: `comments`, `noComments`, `translate`, `translating`, `unlockNeeded`, `cliMissing`, `submitDone`. Remove now-dead `taskDetail` keys used only by deleted placeholder cards (`descTag`, `trNote`, `history`, `historyTag`, `mappingTrace`, `identity`, `member`, `match`, `confirmed`, `viewRaw`) from **both** files.

- [ ] **Step 2: Rewrite the view**

Replace `TaskDetailView.vue` with a Backlog-aware version. Keep the breadcrumb/header/right "Task Source" card; drop the mock History/Mapping/Identity cards and the `DEMO` fallback and fake lang tabs. Behavior:

- On mount, load the task via `listTasks({})` (as today) to get cached `title`/`description`/`source`.
- If `source === 'backlog'`: attempt `getBacklogIssue(task.id)`.
  - Success → show real description + comments; store `detail`.
  - `Locked` error → set `locked=true`, keep cached title/description, show comments area as "unlock needed", route to `/unlock` only when the user clicks Translate (or a "unlock" button).
- Call `checkClaudeCli()` → `cliOk`. Translate button disabled (with `cliMissing` banner) when `cliOk === false`, and disabled when `locked`.
- **Translate** click:
  1. If `locked` → `router.push('/unlock')` and return.
  2. Build `TranslateItem[]`: `{id:'title', text: base title}`, `{id:'desc', text: description}` (if any), one per comment `{id:'c:'+comment.id, text: content}`.
  3. `translateTexts(items)`; map results back by id into the modal props (`titleTranslation`, `descriptionTranslation`, `commentTranslations`).
  4. Also `getBacklogProjectUsers(task.id, detail.project_id)` for the pickers.
  5. Open `ReviewTranslationModal`.
- **Modal submit** → `submitBacklogTranslation(payload)`:
  - Success → flash `submitDone`, close modal, re-fetch `getBacklogIssue`, and if `payload.new_title` update local `task.title`.
  - `Locked` → `router.push('/unlock')`.
  - Else → call the modal's exposed `fail(String(e))`.

Reference implementation for `<script setup>` (template mirrors the existing header + a Content card + Comments card + right Task Source card; add a `<ReviewTranslationModal ref="modalRef" v-if="showModal" … />`):

```ts
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import { openUrl } from '@tauri-apps/plugin-opener'
import ProjectChrome from '../components/ProjectChrome.vue'
import ReviewTranslationModal from '../components/ReviewTranslationModal.vue'
import { listTasks, listProjects } from '../api/tasks'
import {
  getBacklogIssue, getBacklogProjectUsers, translateTexts, submitBacklogTranslation, checkClaudeCli,
} from '../api/backlog'
import { originalBase } from '../utils/translation'
import { formatDate, formatDateTime } from '../utils/datetime'
import type { Task, Project, BacklogIssueDetail, BacklogComment, BacklogUser, TranslateItem } from '../types'

const { t } = useI18n()
const route = useRoute(); const router = useRouter()
const taskId = computed(() => Number(route.params.id))
const task = ref<Task | null>(null)
const project = ref<Project | null>(null)
const detail = ref<BacklogIssueDetail | null>(null)
const comments = ref<BacklogComment[]>([])
const users = ref<BacklogUser[]>([])
const locked = ref(false)
const cliOk = ref<boolean | null>(null)
const translating = ref(false)
const showModal = ref(false)
const modalRef = ref<InstanceType<typeof ReviewTranslationModal> | null>(null)
const modalProps = ref<any>(null)
const toast = ref('')

const isBacklog = computed(() => task.value?.source === 'backlog')
const shownTitle = computed(() => detail.value?.summary ?? task.value?.title ?? '')
const shownDesc = computed(() => detail.value?.description ?? task.value?.description ?? '')

function flash(m: string) { toast.value = m; setTimeout(() => { if (toast.value === m) toast.value = '' }, 3000) }
function isLockedErr(e: unknown) { return String(e).toLowerCase().includes('locked') }

async function loadBacklog() {
  try {
    const p = await getBacklogIssue(taskId.value)
    detail.value = p.detail; comments.value = p.comments; locked.value = false
  } catch (e) {
    if (isLockedErr(e)) { locked.value = true } else { flash(String(e)) }
  }
}

async function onTranslate() {
  if (locked.value) { router.push('/unlock'); return }
  if (!task.value || !detail.value) return
  translating.value = true
  try {
    const items: TranslateItem[] = [{ id: 'title', text: originalBase(shownTitle.value) }]
    if (shownDesc.value) items.push({ id: 'desc', text: shownDesc.value })
    for (const c of comments.value) if (c.content) items.push({ id: 'c:' + c.id, text: c.content })
    const results = await translateTexts(items)
    const map = new Map(results.map((r) => [r.id, r.translated]))
    users.value = await getBacklogProjectUsers(taskId.value, detail.value.project_id)
    modalProps.value = {
      taskId: taskId.value,
      currentTitle: shownTitle.value,
      currentAssigneeId: detail.value.assignee_id,
      titleTranslation: map.get('title') ?? null,
      descriptionTranslation: map.get('desc') ?? null,
      commentTranslations: comments.value
        .filter((c) => map.has('c:' + c.id))
        .map((c) => ({ id: 'c:' + c.id, text: map.get('c:' + c.id)! })),
      users: users.value,
    }
    showModal.value = true
  } catch (e) {
    if (isLockedErr(e)) router.push('/unlock')
    else flash(String(e))
  } finally {
    translating.value = false
  }
}

async function onModalSubmit(payload: any) {
  try {
    await submitBacklogTranslation(payload)
    showModal.value = false
    flash(t('taskDetail.submitDone'))
    if (payload.new_title && task.value) task.value.title = payload.new_title
    await loadBacklog()
  } catch (e) {
    if (isLockedErr(e)) { router.push('/unlock'); return }
    modalRef.value?.fail(String(e))
  }
}

async function open(url: string) { await openUrl(url) }

onMounted(async () => {
  const all = await listTasks({})
  task.value = all.find((x) => x.id === taskId.value) ?? null
  if (task.value?.project_id != null) {
    const ps = await listProjects()
    project.value = ps.find((p) => p.id === task.value!.project_id) ?? null
  }
  if (isBacklog.value) {
    checkClaudeCli().then((v) => (cliOk.value = v)).catch(() => (cliOk.value = false))
    await loadBacklog()
  }
})
```

Template essentials (keep the existing SCSS-styled shells; new bits):
- Translate button: `:disabled="translating || cliOk === false || locked"`; label `translating ? t('taskDetail.translating') : t('taskDetail.translate')`.
- Banner when `cliOk === false`: `t('taskDetail.cliMissing')`; when `locked`: `t('taskDetail.unlockNeeded')` with a link/button to `/unlock`.
- Comments card: `v-for` over `comments`, show author/created/content; empty → `t('taskDetail.noComments')`.
- Non-backlog branch: render title/description/badges read-only + external link; no translate button.
- Modal: `<ReviewTranslationModal v-if="showModal" ref="modalRef" v-bind="modalProps" @close="showModal=false" @submit="onModalSubmit" />`.

- [ ] **Step 3: Typecheck + tests**

Run: `npm run build && npx vitest run`
Expected: build succeeds; all tests pass (parity included).

- [ ] **Step 4: Manual smoke via `verify` skill (recommended)**

Use the `run`/`verify` skills to launch `npm run tauri dev`, open a Backlog task, confirm: content+comments load after unlock, Translate opens the modal, edits + notify/assignee submit and appear on Backlog, title shows `orig / translated`. (No automated e2e for the CLI/network path.)

- [ ] **Step 5: Commit**

```bash
git add src/views/TaskDetailView.vue src/i18n/ja.ts src/i18n/vi.ts
git commit -m "feat(task-detail): Backlog content+comments, translate flow, sync-back"
```

---

## Final verification

- [ ] `cd src-tauri && cargo test && cargo clippy` — all green.
- [ ] `npx vitest run` — all green (incl. i18n parity).
- [ ] `npm run build` — vue-tsc clean.
- [ ] `grep -rn "translation\|/translation\|TranslationView" src/ | grep -v translateY | grep -vi reviewTranslation` — only intended references (none for the removed tab).
- [ ] Manual: Backlog task detail loads, translate → review → submit round-trips to Backlog; Settings AI panel persists model + target lang and shows CLI status; missing CLI disables Translate.
