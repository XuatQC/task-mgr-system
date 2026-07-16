# TODO — Mock → App UI port

Ported the entire `00.docs/mock/task-sync/*` design into the real Tauri app so the
UI matches the mock 1:1 (blue/purple palette, dark mode via `prefers-color-scheme`,
global top-bar chrome). Screens the app didn't have were built from the mock; where a
screen needs backend that doesn't exist yet, the UI is built with placeholder data and
marked `TODO(backend)` in code.

Legend: ✅ done & wired to real data · 🟡 UI ported, partially wired · 🔴 UI ported, backend missing (placeholder data)

## Design system (done)
- ✅ `src/styles/theme.css` — replaced green Backlog theme with the mock tokens (`--brand`, `--purple`, green/amber/red), dark mode, shared classes (`.btn`, `.card`, `.badge`, `.switch`, `.seg`, `.chip`, `.note`, `.sq/.src-ic`, `.topbar`, `.content`). Old token names kept as aliases so legacy components still compile.
- ✅ `components/GlobalTopBar.vue` + `AppShell.vue` — the mock "gbar" (logo, nav, search, 🔔 badge, ⚙, space, avatar).
- ✅ `components/ProjectChrome.vue` — project header bar + left project menu (shared by Project Home & Task Detail).
- ✅ Router restructured (`/`, `/project/:id`, `/task/:id`, `/connectors`, `/connectors/add`, `/reminders`, `/translation`, `/notifications`, `/settings`, `/unlock`).
- ✅ i18n `ja` + `vi` extended with all new namespaces (parity test passes). Mock text is Vietnamese; Japanese translations added.

## Screens
| Mock | App view | Route | Status |
|------|----------|-------|--------|
| gallery.html | (index only — not built) | — | n/a |
| dashboard.html | `DashboardView.vue` | `/` | ✅ project cards + summary computed from real tasks/projects/sync-status |
| project-home.html | `ProjectHomeView.vue` | `/project/:id` | 🟡 Tasks pane + Status/Attention widgets wired to real data; **Add Task** opens real NewTodoModal; Home feed / Members = placeholder |
| task-detail.html | `TaskDetailView.vue` | `/task/:id` | 🟡 real task fields/badges; falls back to demo task when id has no row; history/mapping/identity/translation tabs = placeholder |
| index.html (connectors) | `ConnectorsView.vue` | `/connectors` | 🟡 connector cards + config modal + Sync-all wired to sources store; History/DLQ tabs = placeholder |
| add-connector.html | `AddConnectorView.vue` | `/connectors/add` | 🔴 5-step wizard, UI-only (local state + simulated sync) |
| notifications.html | `NotificationsView.vue` | `/notifications` | 🟡 wired to `stores/notifications` (placeholder feed), filters + mark-all-read + top-bar badge work |
| reminder.html | `RemindersView.vue` | `/reminders` | 🔴 rule config / candidates / history / scheduler — placeholder |
| translation.html | `TranslationView.vue` | `/translation` | 🔴 translation table + budget + batch bar — placeholder |
| settings.html | `SettingsView.vue` | `/settings` | 🟡 nav+panels match mock; Language switch + Change master password are real; rest visual-only |
| (no mock) | `UnlockView.vue` | `/unlock` | ✅ kept, now inherits the new theme automatically |

## Backend work required (each has a `TODO(backend)` marker in code)

### 🔴 Notifications — `stores/notifications.ts`
No `notifications` table or command. Add a `notifications` table + `list_notifications_cmd` / `mark_all_read_cmd`; emit rows from the sync engine (`sync/mod.rs` upsert path: new task / status change) and from DLQ failures. Replace placeholder `items` with a `load()` action.

### 🔴 Sync history + DLQ — `ConnectorsView.vue`
`get_sync_status_cmd` only returns last_synced_at/last_error per source. Add a `sync_runs` table (time, source, type, created/updated/skipped, duration, result) + a dead-letter queue table, and `get_sync_history_cmd` / `list_dlq_cmd` / `retry_dlq_cmd`. Also: per-source sync (currently only global `sync_now_cmd`).

### 🔴 Reminders engine — `RemindersView.vue`
Rule-based near-deadline / overdue / no-update with a business-day working calendar, anti-spam dedup window, and OS-toast / Slack-webhook delivery + scan history. New tables + `list_reminder_rules_cmd`, `run_reminder_scan_cmd`, delivery via Tauri notification plugin.

### 🔴 Translation — `TranslationView.vue`
Manual + batch JA→VI through an AI provider, content-hash cache, no-overwrite versioning, monthly budget cap. New tables (translations + cache) + `list_translatable_cmd`, `translate_batch_cmd`, provider client in the Rust core (reusing `CredentialStore` for the API key).

### 🔴 Add-connector wizard — `AddConnectorView.vue`
UI-only. Wire step 2 (credential) → `sources.save()` + `test_connection_cmd`; step 3/4 → `save_source_config_cmd`; step 5 → `sync_now_cmd` + a real progress stream (Tauri event).

### 🟡 Task detail extras — `TaskDetailView.vue`, `ProjectHomeView.vue`
- `task_event` append-only table → real History snapshot + Project Home activity feed.
- Stored raw JSON → real "view raw" + mapping trace.
- Member/identity federation table → real assignee + identity panel.
- Per-language description translations (see Translation).

### 🟡 Settings (visual-only panels) — `SettingsView.vue`
- Theme (system/light/dark) + default timezone → persist to `app_meta` and apply.
- Autostart + minimize-to-tray → Tauri autostart plugin + window config.
- AI Provider config + keychain API key + DPA/PII flags + budget → commands (ties into Translation).
- Working Calendar (business hours + JP/VN holidays) → feeds Reminders.
- Notification channels (OS + Slack webhook + default channel) → feeds Reminders.
- Data & Storage (open folder / backup db / clear translation cache) → Tauri commands + real paths/sizes.
- Auto-update → Tauri updater.
- English locale option is shown but disabled (only ja/vi exist).

## Notes
- `vue-tsc --noEmit` clean, `vitest run` 21/21 pass (incl. i18n parity), `npm run build` OK.
- Not yet exercised in the running Tauri shell (needs the Rust backend + a display); verified via typecheck/build/tests.
- `TasksView.vue` was removed — the mock has no standalone task list (tasks live inside a project). Its sub-components (TaskTabs/FilterBar/TaskList/TaskRow/ProjectSidebar/NewTodoModal/SourceCard/LangSwitch/AppLayout) are retained; NewTodoModal is reused by Project Home.
