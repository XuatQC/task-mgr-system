-- Trường "giàu" cho màn danh sách/chi tiết. Đều nullable / mặc định 0 để
-- các nguồn không hỗ trợ (GitHub/Google) và task 'manual' không bị vỡ.
ALTER TABLE tasks ADD COLUMN issue_type TEXT;
ALTER TABLE tasks ADD COLUMN category TEXT;
ALTER TABLE tasks ADD COLUMN milestone TEXT;
ALTER TABLE tasks ADD COLUMN version TEXT;
ALTER TABLE tasks ADD COLUMN assignee_id TEXT;
ALTER TABLE tasks ADD COLUMN assignee_name TEXT;
ALTER TABLE tasks ADD COLUMN status_native TEXT;
ALTER TABLE tasks ADD COLUMN start_date TEXT;
ALTER TABLE tasks ADD COLUMN estimated_hours REAL;
ALTER TABLE tasks ADD COLUMN actual_hours REAL;
ALTER TABLE tasks ADD COLUMN parent_external_id TEXT;
ALTER TABLE tasks ADD COLUMN is_parent INTEGER NOT NULL DEFAULT 0;
ALTER TABLE tasks ADD COLUMN has_attachments INTEGER NOT NULL DEFAULT 0;
ALTER TABLE tasks ADD COLUMN extra_json TEXT;
