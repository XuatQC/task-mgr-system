# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

**task-mgr-system** (product codename **task-sync** / window title "Task Aggregator") is a **Tauri 2 desktop app** that aggregates tasks assigned to you across multiple external sources (Backlog, GitHub, Google Calendar) into one local, offline-first task list, plus manual to-dos. It is an independent git repo — **unrelated to the parent `ecs/` ECS project**; ignore the parent `../CLAUDE.md`.

Everything runs locally. There is no backend server: the Rust/Tauri core is the "backend," a bundled SQLite file is the only datastore, and source credentials are encrypted at rest with a key derived from a user-chosen master password.

## Layout

```
00.docs/
  db/                     # (placeholder)
  mock/task-sync/*.html   # static HTML UI mockups — design reference only, not built
01.source/00.AppDesktop/  # THE app — all real code lives here
    src/                  # Vue 3 + TS frontend (Vite)
    src-tauri/            # Rust Tauri core (the "backend")
```

**Work almost exclusively in `01.source/00.AppDesktop/`.** The numeric prefixes (`00.docs`, `01.source`, `00.AppDesktop`) suggest room for future services/apps, but only this one exists today.

## Commands

All commands run from `01.source/00.AppDesktop/`.

```bash
# Frontend (Vue) only
npm run dev                 # Vite dev server on :1420 (strict port)
npm run build               # vue-tsc typecheck + Vite build → dist/

# Full desktop app (spawns Vite via beforeDevCommand, then the Rust shell)
npm run tauri dev
npm run tauri build         # production bundle (all targets)

# Frontend tests (Vitest + @vue/test-utils, jsdom)
npx vitest run              # all TS/Vue unit tests (*.spec.ts under src/**/__tests__)
npx vitest run src/stores/__tests__/tasks.spec.ts   # single file
npx vitest                  # watch mode

# Rust tests (unit + integration, from src-tauri/)
cd src-tauri && cargo test
cd src-tauri && cargo test sync::tests::sync_error_does_not_archive   # single test
cd src-tauri && cargo clippy
```

There is no configured ESLint/Prettier; `vue-tsc --noEmit` (run by `npm run build`) is the TypeScript gate. Rust tests use `wiremock` (dev-dep) to fake HTTP source endpoints and temp-file SQLite pools — no network or shared DB needed.

## Architecture

### Two halves, one IPC boundary

- **Frontend** (`src/`): Vue 3 `<script setup>`, Pinia stores, Vue Router (history mode, 3 routes: `/unlock`, `/` tasks, `/settings`), vue-i18n. It holds **no business logic and never talks to the network** — it only calls Tauri commands.
- **Rust core** (`src-tauri/src/`): owns the SQLite DB, all credential crypto, and all outbound HTTP to sources.
- **Boundary**: `src/api/*.ts` wraps `invoke('<command>_cmd', args)`. Every function there maps 1:1 to a `#[tauri::command]` registered in [`lib.rs`](01.source/00.AppDesktop/src-tauri/src/lib.rs#L39). When adding a feature that needs data, you add a command in `src-tauri/src/commands/`, register it in `lib.rs`'s `invoke_handler!`, then wrap it in `src/api/`. Keep argument names identical across the boundary (Tauri matches by name).

### Rust core module map (`src-tauri/src/`)

- `commands/` — thin Tauri command handlers (`auth`, `tasks`, `sync`, `settings`, `oauth`). Delegate to `repository`/`sync`; do minimal logic themselves.
- `repository/` — all SQL (sqlx, raw queries) for `tasks`, `projects`, `source_configs`. This is the only layer that touches the DB.
- `connectors/` — one module per external source (`backlog`, `github`, `google` + `google_oauth`), all implementing the `SourceConnector` trait, plus `normalized.rs` (the `NormalizedTask` shape every connector must emit). `build_connector()` dispatches on the source id string.
- `sync/` — the sync engine (`mod.rs`) and background `scheduler`.
- `crypto.rs` — `CredentialStore`: Argon2id key derivation + AES-256-GCM encrypt/decrypt.
- `db.rs` — sqlx pool init + migrations. `models.rs` — shared structs. `error.rs` — `AppError`/`AppResult`.

### Security model (get this right)

- On first run the user sets a **master password** (min 8 chars). A random salt + Argon2 **verifier** (PHC string) are stored in `app_meta`; the password itself is never persisted.
- Unlock derives an AES-256 key via Argon2id and holds it **only in RAM** in `Vault(Mutex<Option<CredentialStore>>)` (managed Tauri state, see [`lib.rs`](01.source/00.AppDesktop/src-tauri/src/lib.rs#L13)). Locked = `None`.
- Source secrets (API keys, OAuth tokens) are stored **AES-GCM encrypted** in `source_configs.secret_enc` + `nonce`. They can only be decrypted while unlocked.
- **Read-only-while-locked**: after initialization the app does NOT force `/unlock` — cached tasks are viewable, but any secret-requiring action (sync, save credentials) returns a `Locked` error and the UI routes to `/unlock` on demand. Only a never-initialized app is forced to `/unlock` (see the router guard).
- Changing the master password (`change_master_password_cmd`) **re-encrypts every stored secret** under a new key inside a transaction *before* rotating salt/verifier, so a mid-operation failure leaves the old password still valid.
- **Never leak credentials into logs/errors.** `connectors::net_err()` strips URLs from `reqwest` errors specifically because some sources (e.g. Backlog `?apiKey=...`) carry the secret in the query string. Preserve this when adding connectors or error paths.

### Sync engine invariants (the subtle, well-tested part)

Sync lives in [`sync/mod.rs`](01.source/00.AppDesktop/src-tauri/src/sync/mod.rs). Preserve these when editing — each has a regression test:

1. **Fetch-fails → do NOT archive.** `sync_source` returns early on any `fetch_tasks()` error, leaving existing tasks untouched, so a transient source outage never wrongly archives your tasks.
2. **Per-source error isolation.** `sync_all_with` runs each enabled source independently; one source's failure records its `last_error` but never blocks the others.
3. **User `done` is sacred.** `upsert_from_source` preserves a user-set `done` status across syncs. Source status only ever toggles a task between `open` and `archived`; a `done` task never resurrects.
4. **Diff-archive by presence.** After a successful fetch, `archive_missing` archives `open` source tasks whose `external_id` wasn't in the fetch — but never touches `done` or `manual` tasks.
5. **`MAX_TASKS = 500`** — each connector must self-cap fetched tasks at this limit.
6. **Google token refresh** happens in the sync path (`maybe_refresh_google`) before building the connector; it must re-persist `client_secret` and the old `refresh_token` when the token endpoint omits them, or the next refresh breaks.

The scheduler (`sync/scheduler.rs`) runs a global poll cadence read from `app_meta.poll_minutes` (default 15).

### Data model (`migrations/0001_init.sql`)

Four tables: `projects` (unique per `source`+`external_key`), `tasks`, `source_configs`, `app_meta` (key/value config incl. salt, verifier, `poll_minutes`).

`tasks` combines two origins distinguished by the `source` column:
- **Manual to-dos**: `source='manual'`, `external_id=NULL`, `relation='manual'`. Only these can be `delete_todo`'d.
- **Synced tasks**: `source` = connector id, non-null `external_id` (unique per source via a partial index). Managed entirely by the sync upsert/archive logic — don't mutate them by hand except via `set_status`.

`status` ∈ `open|done|archived`; `relation` ∈ `assigned|watching|manual`. These string enums are mirrored in [`src/types.ts`](01.source/00.AppDesktop/src/types.ts) — **keep the two in sync** when changing either side.

### Frontend conventions

- Pinia stores (`src/stores/`: `auth`, `tasks`, `sources`) are the only place `src/api/` is called; components read from stores.
- **i18n is enforced**: `src/i18n/{ja,vi}.ts` (Japanese + Vietnamese). A test (`i18n/__tests__/parity.spec.ts`) fails if the two locales' key sets diverge — add every new UI string to **both** locale files.
- Comments and test descriptions in the Rust core are frequently written in Vietnamese; follow the surrounding language when editing a file.

## Conventions

- **Rust**: `AppResult<T>`/`AppError` everywhere; raw sqlx queries confined to `repository/`; new external sources = a new `connectors/` module implementing `SourceConnector` + a `build_connector` match arm + tests using `wiremock`.
- **Adding a Tauri command**: implement in `commands/`, register in `lib.rs` `invoke_handler!`, wrap in `src/api/`, call from a Pinia store. Argument names must match on both sides.
- The Cargo package/lib is named `tool`/`tool_lib` (from the scaffold); the Tauri identifier is `com.tainm.tool`.
