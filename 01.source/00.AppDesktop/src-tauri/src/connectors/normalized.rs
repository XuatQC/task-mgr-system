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
}
