CREATE TABLE projects (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  source        TEXT NOT NULL,
  external_key  TEXT NOT NULL,
  name          TEXT NOT NULL,
  color         TEXT,
  UNIQUE(source, external_key)
);

CREATE TABLE tasks (
  id             INTEGER PRIMARY KEY AUTOINCREMENT,
  source         TEXT NOT NULL,
  external_id    TEXT,
  project_id     INTEGER REFERENCES projects(id),
  title          TEXT NOT NULL,
  description    TEXT,
  url            TEXT,
  status         TEXT NOT NULL DEFAULT 'open',
  relation       TEXT NOT NULL DEFAULT 'manual',
  priority       TEXT,
  due_date       TEXT,
  completed_at   TEXT,
  source_updated TEXT,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);
CREATE UNIQUE INDEX idx_tasks_source_ext ON tasks(source, external_id)
  WHERE external_id IS NOT NULL;

CREATE TABLE source_configs (
  id             INTEGER PRIMARY KEY AUTOINCREMENT,
  source         TEXT NOT NULL UNIQUE,
  enabled        INTEGER NOT NULL DEFAULT 0,
  config_json    TEXT,
  secret_enc     BLOB,
  nonce          BLOB,
  last_synced_at TEXT,
  last_error     TEXT
);

CREATE TABLE app_meta (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
