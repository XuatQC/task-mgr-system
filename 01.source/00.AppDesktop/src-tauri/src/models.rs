use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Project {
    pub id: i64,
    pub source: String,
    pub external_key: String,
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Task {
    pub id: i64,
    pub source: String,
    pub external_id: Option<String>,
    pub project_id: Option<i64>,
    pub title: String,
    pub description: Option<String>,
    pub url: Option<String>,
    pub status: String,   // open | done | archived
    pub relation: String, // assigned | watching | manual
    pub priority: Option<String>,
    pub due_date: Option<String>,
    pub completed_at: Option<String>,
    pub source_updated: Option<String>,
    // ---- Trường "giàu" (nguồn không hỗ trợ để NULL/false) ----
    pub issue_type: Option<String>,
    pub category: Option<String>,
    pub milestone: Option<String>,
    pub version: Option<String>,
    pub assignee_id: Option<String>,
    pub assignee_name: Option<String>,
    pub status_native: Option<String>,
    pub start_date: Option<String>,
    pub estimated_hours: Option<f64>,
    pub actual_hours: Option<f64>,
    pub parent_external_id: Option<String>,
    pub is_parent: bool,
    pub has_attachments: bool,
    pub extra_json: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewTodo {
    pub title: String,
    pub description: Option<String>,
    pub project_id: Option<i64>,
    pub priority: Option<String>,
    pub due_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct TaskFilter {
    pub project_id: Option<i64>,
    pub source: Option<String>,
    pub status: Option<String>,   // open | done | archived
    pub relation: Option<String>, // assigned | watching | manual
    pub search: Option<String>,
    // ---- Bộ lọc màn danh sách (Plan 2) ----
    pub issue_type: Option<String>,
    pub category: Option<String>,
    pub milestone: Option<String>,
    pub assignee_id: Option<String>,
    /// 1 trong: all | open | in_progress | review | testing | resolved | reopen | closed | not_closed
    pub status_group: Option<String>,
    /// 1 trong: all | parent-only | hide-subtask
    pub subtask_mode: Option<String>,
    pub keyword: Option<String>,
}
