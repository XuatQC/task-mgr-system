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
}
