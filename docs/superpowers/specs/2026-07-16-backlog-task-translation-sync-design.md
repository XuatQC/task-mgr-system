# Design: Backlog Task Detail + Claude Translation + Sync-back

**Date:** 2026-07-16
**Status:** Approved (pending written-spec review)
**Component:** `task-mgr-system` — `01.source/00.AppDesktop`

## 1. Summary

Replace the placeholder Translation tab with an inline, per-task translation flow for
**Backlog** issues:

1. Remove the standalone Translation tab/route entirely.
2. Rebuild the task-detail screen for Backlog tasks so it shows the **real** issue
   content — title, description, and comments — fetched live from Backlog.
3. Add a single **Dịch (Translate)** button. Pressing it uses the user's local
   **Claude Code CLI** (their existing subscription login) with the model chosen in
   Settings to translate the title, description, and every comment in one pass.
4. Open a **review popup** where the user can edit every translation, pick people to
   notify, and pick a person to transfer the task to.
5. On **Submit**, sync the result back to Backlog: the title becomes
   `original / translated`, the translated description and each translated comment are
   posted as **new comments**, the assignee is changed (if chosen), and the selected
   users are notified.

Everything stays within the existing architecture: the Vue frontend only calls Tauri
commands; all network I/O and secret handling live in the Rust core.

## 2. Goals / Non-Goals

### Goals
- Remove the dead Translation tab and its mock UI.
- View live Backlog issue content + comments inside the app.
- One-click translation via the local Claude Code CLI, model configurable in Settings.
- Editable review + notify/assignee selection + push back to Backlog.
- Detect Claude CLI availability; warn and disable translation when it's missing.

### Non-Goals (YAGNI)
- No translation cache, content-hash versioning, or "batch translate list" screen.
- No monthly budget tracking / cost metering (subscription CLI has no per-call cost we
  can measure).
- No API-key-based AI provider; no OpenAI/Ollama; no DPA/PII toggles.
- No task-history/event table, mapping-trace, or identity-federation panels
  (the current placeholders are deleted, not reimplemented).
- No detail/translation flow for GitHub or Google sources in this iteration.

## 3. Decisions (from brainstorming)

| Topic | Decision |
|---|---|
| Claude invocation | Claude Code CLI: `claude -p <prompt> --model <model> --output-format json` |
| Translation direction | Auto-detect source language → target language from Settings |
| Model selection | Fixed dropdown in Settings (Opus 4.8 / Sonnet 5 / Haiku 4.5 …); empty = CLI default |
| Comment translation granularity | Each item (description + each comment) → its own new Backlog comment |
| Translated comment content | Plain translated text only — **no** prefix/marker |
| Scope | Backlog only |
| Old placeholder cards | Deleted; clean rebuild |
| Review popup | Every translation is editable before submit |
| Notify / transfer | Both optional. Notify = multi-select; transfer (assignee) = single select |
| Re-translating a title | Translate only the part **before the first `/`**; replace the part after it |
| Locked state | Show cached title+description; comments + translate + sync require unlock |
| Claude CLI missing | Show warning banner and disable the Translate button |

## 4. Architecture Overview

```
Vue view (TaskDetailView + ReviewTranslationModal)
   │  calls only src/api/backlog.ts wrappers
   ▼
Tauri commands (commands/backlog.rs, commands/translate.rs)
   │
   ├── repository/tasks.rs        (resolve task → issueKey, project; update cached title)
   ├── connectors/backlog.rs      (NEW read+write Backlog API methods)
   └── ai/claude_cli.rs           (NEW Translator: spawn `claude` CLI)
```

No new DB tables. `app_meta` gains two settings keys. The `SourceConnector` trait is
**unchanged** — the new Backlog read/write methods are inherent methods on
`BacklogConnector`, and the new commands build a `BacklogConnector` directly rather
than through `build_connector` (which returns a trait object).

## 5. Remove the Translation Tab

Delete / edit:
- `src/views/TranslationView.vue` (delete file).
- `src/router.ts`: remove the `TranslationView` import and the `/translation` route.
- `src/components/GlobalTopBar.vue`: remove the Translation nav entry (uses
  `nav.translation`).
- `src/components/ProjectChrome.vue`: remove the Translation tab entry (uses
  `project.translation`).
- `src/views/ProjectHomeView.vue`: remove the `pane === 'translation'` section
  (lines ~64–70) — it renders a translation summary pane with a
  `<RouterLink to="/translation">` and `t('translation.title')` /
  `t('translation.provider')` / `t('translation.monthlyBudget')`. Also remove the
  `'translation'` option from that view's pane switcher. **This is the critical one:**
  a dead `RouterLink` and missing-i18n-key `t()` calls are *runtime* warnings, not
  `vue-tsc` errors, so leaving this file would silently break the UI while
  `npm run build` still passes.
- `src/i18n/ja.ts` **and** `src/i18n/vi.ts`: remove from **both** files (the
  `i18n/__tests__/parity.spec.ts` test fails if the key sets diverge):
  - the whole `translation: { … }` block, **and**
  - the now-orphaned `nav.translation` and `project.translation` keys.
- `src/views/DashboardView.vue`: **no change needed** — it has no Translation
  reference (only a CSS `translateY`).

Verification: `npx vitest run` (parity test passes). Because dangling `t()` keys and a
dead string-literal `RouterLink` do **not** fail `vue-tsc`, additionally grep the
`src/` tree for `translation`, `/translation`, and `TranslationView` and confirm no
live references remain (only CSS `translateY` is allowed).

## 6. Rust: Backlog Connector — add read + write

Add inherent methods to `BacklogConnector` in `src-tauri/src/connectors/backlog.rs`.
Reuse the existing private `get_json`/`url` helpers and add small `patch_json`/
`post_json` helpers that also route errors through `net_err()` (which strips the URL so
`?apiKey=...` never leaks).

New serializable structs (returned to commands, then to the UI):

```rust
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
pub struct BacklogComment {
    pub id: i64,
    pub author: Option<String>,
    pub created: Option<String>,
    pub content: Option<String>,
}
pub struct BacklogUser { pub id: i64, pub name: String }
```

New methods:

| Method | HTTP | Notes |
|---|---|---|
| `get_issue(issue_key)` → `BacklogIssueDetail` | `GET /api/v2/issues/:key` | current summary/description/assignee/projectId |
| `get_comments(issue_key)` → `Vec<BacklogComment>` | `GET /api/v2/issues/:key/comments` | ascending; self-cap at a sane limit (e.g. 100) |
| `get_project_users(project_id)` → `Vec<BacklogUser>` | `GET /api/v2/projects/:id/users` | picker source for notify + assignee |
| `update_issue(issue_key, summary, assignee_id, notified_ids)` | `PATCH /api/v2/issues/:key` | fields optional; form-encoded |
| `add_comment(issue_key, content, notified_ids)` → `BacklogComment` | `POST /api/v2/issues/:key/comments` | `content` + `notifiedUserId[]` |

Backlog form-array params (`notifiedUserId[]`, `assigneeId`) are sent as
`application/x-www-form-urlencoded` with `apiKey` in the query string (consistent with
the current `get_json`).

## 7. Rust: Translation engine (Claude Code CLI)

New module `src-tauri/src/ai/claude_cli.rs` (add `mod ai;` to `lib.rs`).

Define a small trait so the prompt-building and response-parsing are unit-testable
without spawning a process:

```rust
pub struct TranslateItem { pub id: String, pub text: String }
pub struct TranslatedItem { pub id: String, pub translated: String }

#[async_trait]
pub trait Translator: Send + Sync {
    async fn translate(&self, items: &[TranslateItem], target_lang: &str)
        -> AppResult<Vec<TranslatedItem>>;
}
```

- **`ClaudeCliTranslator`** (real impl):
  - Build one prompt containing a JSON array `[{id, text}]` plus an instruction:
    *"Auto-detect the source language of each `text` and translate it to `<target_lang>`.
    Return ONLY a JSON array `[{id, translated}]` in the same order. Do not add notes."*
  - Spawn `claude -p <prompt> --output-format json` (+ `--model <model>` when the
    setting is non-empty). Use `tokio::process::Command`.
  - `--output-format json` returns an envelope object; read its `result` string, then
    parse that string as the `[{id, translated}]` array. Match results back to inputs
    by `id`; error if any id is missing.
  - **One CLI invocation per translate session** (title + description + all comments
    together) to minimize process spawns.
  - No secret/vault needed → this command does **not** require unlock.
- **CLI availability check** — `fn claude_available() -> bool`: run `claude --version`
  (short timeout); `true` on success. Surfaced via a command (§8) for the UI banner.
- **Errors** (never leak credentials — there are none here, but keep messages clean):
  - binary not found / spawn error → `AppError::Tool("claude CLI not found …")`
  - non-zero exit → `AppError::Tool(<stderr summary>)`
  - unparseable JSON / missing ids → `AppError::Invalid(...)`

Add a new error variant `AppError::Tool(String)` in `error.rs` so the UI can
distinguish "CLI problem" from network/validation. (Serializes to its `Display`
string like the others.)

**Model / target language** come from `app_meta` (§9), read inside the command.

## 8. Rust: new Tauri commands + `src/api/backlog.ts`

New file `src-tauri/src/commands/backlog.rs`. Register all in `lib.rs`
`invoke_handler!`. Task id → issueKey/projectId is resolved via a **new
`repository/tasks.rs` getter** (there is no get-by-id today — only `set_status`,
`delete_todo`, `list_tasks`, `upsert_from_source`, `archive_missing`). Add
`get_task(pool, id) -> Option<{external_id, project_id, source, title, description}>`
(or similar); all three secret-requiring Backlog commands depend on it. The task row
stores `external_id` = issueKey and links to a project.

| Command | Args | Returns | Unlock? |
|---|---|---|---|
| `get_backlog_issue_cmd` | `task_id` | `{ detail: BacklogIssueDetail, comments: BacklogComment[] }` | **Yes** |
| `get_backlog_project_users_cmd` | `task_id` | `BacklogUser[]` | **Yes** |
| `check_claude_cli_cmd` | — | `bool` | No |
| `translate_texts_cmd` | `items: {id,text}[]`, `target_lang?` | `{id, translated}[]` | No |
| `submit_backlog_translation_cmd` | `payload` (below) | `void` | **Yes** |

`submit_backlog_translation_cmd` payload:
```ts
{
  task_id: number,
  new_title: string | null,          // final "original / translated" (already assembled by caller), null = no title change
  comments: string[],                // plain translated texts to POST as new comments, in order
  assignee_id: number | null,        // null = leave unchanged
  notified_user_ids: number[]        // may be empty
}
```
Behavior (all within the command, unlock required):
1. Resolve issueKey from `task_id`; decrypt Backlog secret from the vault; build
   `BacklogConnector`.
2. If `new_title` set **or** `assignee_id` set → `update_issue(...)`.
   Attach `notified_user_ids` to this PATCH (Backlog notifies via the update).
3. For each string in `comments` → `add_comment(issueKey, text, notified_user_ids)`.
   (Notifying on every created comment is acceptable and simple; see Open Questions if
   duplicate notifications are undesirable.)
4. On success, update the **local cached** task title (`repository/tasks.rs`) to
   `new_title` so the list/detail reflect the change immediately; the next sync
   reconciles from source (which now holds the same value).

Unlock is enforced with the existing `require_store(&vault)?` pattern; a locked vault
returns `AppError::Locked`, which the frontend maps to routing `/unlock`.

`src/api/backlog.ts` (new) wraps each command 1:1 via `invoke`, matching argument
names exactly.

## 9. Settings: real AI panel

In `src/views/SettingsView.vue`, replace the placeholder **AI Provider** panel:

- **Remove**: provider segmented control, API-key row, DPA toggle, PII toggle, and the
  entire Budget card.
- **Add (real)**:
  - **Model** — dropdown of a fixed list (Opus 4.8, Sonnet 5, Haiku 4.5, plus an
    empty/"CLI default" option). Persist to `app_meta.ai_model`.
  - **Ngôn ngữ đích / Target language** — dropdown (VI / JA). Persist to
    `app_meta.translate_target_lang`.
  - **Claude CLI status** — call `check_claude_cli_cmd` on mount; show
    "đã cài / chưa cài" and a warning when missing.

Backend: extend the `ALLOWED` key list in `commands/settings.rs`
(`set_setting_cmd`) with `"ai_model"` and `"translate_target_lang"`, and expose them
in `repository::settings::AppSettings` / `get_settings_cmd` so the frontend store can
read them. Mirror the two keys in the settings store + `src/api/settings.ts` and any
`Settings` TS type.

## 10. Frontend: Task detail rebuild (Backlog)

`src/views/TaskDetailView.vue` branches on `task.source`:

**Backlog branch** (the focus of this work):
- Header: source chip, title, external id, "Open on Backlog" link, badges
  (status / priority / due) — as today but driven by real data.
- **Content** card: real description (from `get_backlog_issue_cmd`, falling back to the
  cached `task.description` while locked).
- **Comments** card: live list from `get_backlog_issue_cmd`.
- Right panel: only a minimal "Task Source" card (source, external id, last sync).
  The mock History / Mapping-trace / Identity cards are removed.
- **Dịch** button beside the content:
  - Disabled with a warning banner if `check_claude_cli_cmd` is false.
  - Disabled (or routes to `/unlock`) when locked, since comments can't be fetched.

**Locked handling:** on mount, show cached `title`/`description` immediately. Attempt
`get_backlog_issue_cmd`; if it returns `Locked`, render the comments area + Dịch button
in a "cần unlock" state. Any secret-requiring action that returns `Locked` routes to
`/unlock` (same pattern as `SettingsView`'s change-password handler).

**Non-Backlog branch:** minimal read-only card (title, description, badges) + "open
external" link. No translate button.

The `DEMO` fallback task and the fake lang-tabs (原文/VI/JA) are removed.

## 11. Frontend: Review popup + submit

New component `src/components/ReviewTranslationModal.vue` (follows the existing
modal/`provide`/`inject` pattern, e.g. `NewTodoModal.vue`).

Flow:
1. **Dịch** pressed → collect items: `title`, `description` (if any), each `comment`
   (id = `comment:<id>`). Call `translate_texts_cmd`. Open the modal with results.
2. Modal contents:
   - **Title**: editable translated text; live preview of the final value
     `originalBase / edited`, where `originalBase` = the substring **before the first
     `/`** of the current title (so re-translating replaces the previous translation
     instead of stacking). If the current title has no `/`, `originalBase` is the whole
     title.
   - **Description → new comment**: editable text + include toggle (default on).
   - **Each comment → new comment**: editable text + include toggle (default on).
   - **Người thông báo (Notify)**: multi-select of project users
     (`get_backlog_project_users_cmd`).
   - **Chuyển task cho (Transfer to)**: single-select of project users; default =
     current assignee.
   - **Submit** button.
3. Submit assembles the `submit_backlog_translation_cmd` payload:
   - `new_title` = `originalBase + " / " + editedTitleTranslation` (or null if the
     title translation is empty/unchanged).
   - `comments` = included description/comment translations, in order.
   - `assignee_id` = chosen user if different from current, else null.
   - `notified_user_ids` = selected notify users.
4. Show progress; on success close, re-fetch issue+comments, and reflect the new title.
   On `Locked` → route `/unlock`. On `Tool`/`Network`/`Invalid` → inline error message.

## 12. Internationalization

Add every new UI string to **both** `src/i18n/ja.ts` and `src/i18n/vi.ts` (parity
test enforced). New namespaces roughly: `taskDetail.*` additions (comments,
translate, unlock-needed, cli-missing) and `reviewTranslation.*` (title, description,
comment, notify, transferTo, submit, submitting, errors). Remove `translation.*`.

## 13. Testing

**Rust (`cargo test`, wiremock + temp SQLite):**
- `backlog.rs`: `get_issue`, `get_comments` (maps fields; caps count),
  `get_project_users`, `update_issue` (sends summary/assigneeId/notifiedUserId[]),
  `add_comment` (sends content + notifiedUserId[]). Assert `net_err` still strips URLs
  on error responses.
- `ai/claude_cli.rs`: prompt-build includes all items and target lang; response-parse
  handles the CLI JSON envelope → inner array, matches by id, errors on missing id /
  bad JSON. Use a fake `Translator` where a spawn isn't wanted.
- `commands/backlog.rs`: `submit_backlog_translation_cmd` calls PATCH when title/
  assignee present, POSTs one comment per included item, and updates the cached title;
  returns `Locked` when the vault is locked.
- Title-split helper (before-first-`/`) — pure unit test (Rust or TS, wherever the
  assembly lives; assembly is in the frontend per §11, so test it in TS).

**Frontend (`npx vitest run`):**
- Title assembly: `"原文"` → `"原文 / dịch"`; `"原文 / cũ"` → `"原文 / mới"`.
- Include toggles filter which comments are submitted.
- Notify (multi) / assignee (single) mapping into the payload.
- i18n parity passes after key changes.

**Gates:** `npm run build` (vue-tsc), `npx vitest run`, `cargo test`, `cargo clippy`.

## 14. Files Touched (summary)

**Rust**
- `src-tauri/src/connectors/backlog.rs` — new read/write methods + structs.
- `src-tauri/src/ai/claude_cli.rs` — **new** (`Translator`, `ClaudeCliTranslator`,
  `claude_available`).
- `src-tauri/src/commands/backlog.rs` — **new** commands.
- `src-tauri/src/commands/translate.rs` — **new** (`translate_texts_cmd`,
  `check_claude_cli_cmd`) — or fold into `commands/backlog.rs`.
- `src-tauri/src/commands/settings.rs` — extend `ALLOWED` keys.
- `src-tauri/src/repository/settings.rs` — expose `ai_model`, `translate_target_lang`.
- `src-tauri/src/repository/tasks.rs` — **new** `get_task(id)` resolver (issueKey/
  projectId/source) **and** a helper to update the cached title by id.
- `src-tauri/src/error.rs` — add `AppError::Tool(String)`.
- `src-tauri/src/lib.rs` — `mod ai;` + register new commands.

**Frontend**
- `src/api/backlog.ts` — **new** wrappers.
- `src/views/TaskDetailView.vue` — rebuild (Backlog branch + locked/CLI handling).
- `src/components/ReviewTranslationModal.vue` — **new**.
- `src/views/SettingsView.vue` — real AI panel.
- `src/stores/settings.ts`, `src/api/settings.ts`, `src/types.ts` — model/target lang.
- `src/router.ts`, `src/components/GlobalTopBar.vue`, `src/components/ProjectChrome.vue`,
  `src/views/ProjectHomeView.vue` — remove Translation route/nav/tab/pane.
- `src/views/TranslationView.vue` — **delete**.
- `src/i18n/ja.ts`, `src/i18n/vi.ts` — add new keys, remove `translation.*`.

## 15. Open Questions / Risks

- **Notify duplication:** attaching `notified_user_ids` to the PATCH *and* to every
  created comment could produce multiple notifications. If that's noisy, restrict
  notifications to the PATCH only, or to the first comment. (Default: notify on each
  created comment + the PATCH.)
- **Notify-with-nothing-to-attach-to:** if `new_title` and `assignee_id` are both null
  and `comments` is empty but `notified_user_ids` is non-empty, no notification fires
  (PATCH is skipped, no comment to carry the notify). This is an acceptable no-op —
  there is literally nothing to notify *about* — but the UI should not present it as a
  successful "notified" action. Treat submit with an empty payload as a no-op/disabled
  Submit button.
- **Claude CLI discovery:** relies on `claude` being on `PATH`. GUI apps on macOS
  typically inherit a minimal `PATH`, so `claude_available()` **must** probe common
  install locations (`/usr/local/bin`, `/opt/homebrew/bin`, `~/.claude/local`,
  `~/.local/bin`) in addition to `PATH`, and the same resolved path must be reused when
  spawning for translation. This is required behavior, not a nice-to-have — the whole
  feature is inert without a correctly located binary.
- **Large content:** very long descriptions/comment threads make a big single prompt;
  acceptable for MVP (Backlog comment count capped). Revisit chunking if needed.
