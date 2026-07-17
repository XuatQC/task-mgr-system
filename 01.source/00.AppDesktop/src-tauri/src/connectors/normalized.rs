#[derive(Debug, Clone, PartialEq)]
pub enum SourceStatus {
    Open,
    Closed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Relation {
    Assigned,
    Watching,
}

/// A project the user belongs to at a source, independent of whether any task
/// currently references it. Lets sync surface member projects that have no
/// assigned/watched tasks yet.
#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedProject {
    /// Stable machine key for the project (e.g. "PROJ", "owner/repo").
    pub key: String,
    /// Human-readable display name for the project.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedTask {
    pub external_id: String,
    /// Stable machine key for the project (e.g. "PROJ", "owner/repo").
    pub project_key: String,
    /// Human-readable display name for the project.
    pub project_name: String,
    pub title: String,
    pub description: Option<String>,
    pub url: Option<String>,
    pub priority: Option<String>,
    /// Source-native date string (RFC3339 where the source provides it).
    pub due_date: Option<String>,
    pub relation: Relation,
    pub source_status: SourceStatus,
    /// Source-native last-updated timestamp string (RFC3339 where available).
    pub source_updated: Option<String>,
    // ---- Trường "giàu" (Backlog đầy đủ; GitHub/Google một phần; còn lại None) ----
    pub issue_type: Option<String>,
    pub category: Option<String>,
    pub milestone: Option<String>,
    pub version: Option<String>,
    pub assignee_id: Option<String>,
    pub assignee_name: Option<String>,
    /// Tên trạng thái gốc theo nguồn (vd "処理中"/"In Progress"). Khác với
    /// `source_status` (chỉ Open/Closed dùng cho logic archive).
    pub status_native: Option<String>,
    pub start_date: Option<String>,
    pub estimated_hours: Option<f64>,
    pub actual_hours: Option<f64>,
    pub parent_external_id: Option<String>,
    pub is_parent: bool,
    pub has_attachments: bool,
    /// JSON đã serialize (resolution, custom fields/phân loại lỗi, creator, created…).
    pub extra_json: Option<String>,
}
