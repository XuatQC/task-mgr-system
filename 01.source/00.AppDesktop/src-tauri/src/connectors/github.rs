use crate::connectors::normalized::{NormalizedTask, Relation, SourceStatus};
use crate::connectors::SourceConnector;
use crate::error::{AppError, AppResult};
use async_trait::async_trait;

const PAGE_SIZE: usize = 100;

/// GitHub Search API queries.
// GitHub bật "advanced search" mặc định từ 2025-09-04: query không có
// qualifier loại (is:issue / is:pull-request) sẽ bị trả về 422.
const Q_ASSIGNED: &str = "assignee:@me is:open is:issue";
// Spec note: on GitHub, "watching" is mapped to review-requested (chỉ PR mới có).
const Q_REVIEW_REQUESTED: &str = "review-requested:@me is:open is:pull-request";

pub struct GitHubConnector {
    base: String,
    token: String,
    client: reqwest::Client,
}

impl GitHubConnector {
    pub fn new(token: String) -> Self {
        Self::with_base("https://api.github.com".into(), token)
    }

    /// Build a connector pointed at `base` (used by tests to target a mock
    /// server). Trailing '/' is trimmed so path joins stay well-formed.
    pub fn with_base(base: String, token: String) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            token,
            client: reqwest::Client::new(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    async fn get_json(&self, query: &[(&str, &str)]) -> AppResult<serde_json::Value> {
        let resp = self
            .client
            .get(self.url("/search/issues"))
            .query(query)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("User-Agent", "tool-task-aggregator")
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(crate::connectors::net_err)?;
        if !resp.status().is_success() {
            return Err(AppError::Network(format!(
                "github {} on /search/issues",
                resp.status()
            )));
        }
        resp.json()
            .await
            .map_err(crate::connectors::net_err)
    }

    /// Derive the "owner/repo" string from a `repository_url` like
    /// `https://api.github.com/repos/owner/repo` (part after `/repos/`).
    fn repo_from_url(repository_url: &str) -> String {
        repository_url
            .split_once("/repos/")
            .map(|(_, r)| r)
            .unwrap_or("")
            .to_string()
    }

    fn map_item(it: &serde_json::Value, rel: Relation) -> NormalizedTask {
        let repo = Self::repo_from_url(it["repository_url"].as_str().unwrap_or(""));
        let number = it["number"].as_i64().unwrap_or(0);
        let closed = it["state"]
            .as_str()
            .map(|s| s == "closed")
            .unwrap_or(false);

        // Whether this item is a pull request; reserved for a future PR badge
        // (YAGNI: not surfaced yet).
        let is_pr = it.get("pull_request").is_some();
        let _ = is_pr;

        NormalizedTask {
            external_id: format!("{}#{}", repo, number),
            project_key: repo.clone(),
            project_name: repo,
            title: it["title"].as_str().unwrap_or("").to_string(),
            description: it["body"].as_str().map(|s| s.to_string()),
            url: it["html_url"].as_str().map(|s| s.to_string()),
            priority: None,
            due_date: None,
            relation: rel,
            source_status: if closed {
                SourceStatus::Closed
            } else {
                SourceStatus::Open
            },
            source_updated: it["updated_at"].as_str().map(|s| s.to_string()),
            issue_type: None,
            category: None,
            milestone: it["milestone"]["title"].as_str().map(|s| s.to_string()),
            version: None,
            assignee_id: it["assignee"]["id"].as_i64().map(|n| n.to_string()),
            assignee_name: it["assignee"]["login"].as_str().map(|s| s.to_string()),
            status_native: it["state"].as_str().map(|s| s.to_string()),
            start_date: None,
            estimated_hours: None,
            actual_hours: None,
            parent_external_id: None,
            is_parent: false,
            has_attachments: false,
            extra_json: github_extra_json(it),
        }
    }

    /// Run one search query, paginating until a short page or until the
    /// `remaining` budget (headroom against [`MAX_TASKS`]) is reached.
    async fn search_capped(
        &self,
        q: &str,
        rel: Relation,
        remaining: usize,
    ) -> AppResult<Vec<NormalizedTask>> {
        let per_page = PAGE_SIZE.to_string();
        let mut out: Vec<NormalizedTask> = Vec::new();
        let mut page: usize = 1;
        loop {
            if out.len() >= remaining {
                break;
            }
            let page_str = page.to_string();
            let v = self
                .get_json(&[
                    ("q", q),
                    ("per_page", &per_page),
                    ("page", &page_str),
                ])
                .await?;
            // A malformed 200 (items missing / not an array) must be an error,
            // never a silent "no results" stop-page.
            let items = v["items"].as_array().ok_or_else(|| {
                AppError::Network("github: expected `items` array in response".into())
            })?;
            let page_len = items.len();
            for it in items {
                out.push(Self::map_item(it, rel.clone()));
            }
            if page_len < PAGE_SIZE {
                break;
            }
            page += 1;
        }
        Ok(out)
    }
}

#[async_trait]
impl SourceConnector for GitHubConnector {
    fn source_id(&self) -> &'static str {
        "github"
    }

    async fn validate(&self) -> AppResult<()> {
        // Lightweight probe: a single page of one item for the assigned query.
        // Any HTTP/parse failure surfaces as Err; contents are ignored.
        let v = self
            .get_json(&[("q", Q_ASSIGNED), ("per_page", "1"), ("page", "1")])
            .await?;
        v["items"].as_array().ok_or_else(|| {
            AppError::Network("github: expected `items` array in response".into())
        })?;
        Ok(())
    }

    async fn fetch_tasks(&self) -> AppResult<Vec<NormalizedTask>> {
        let max = crate::connectors::MAX_TASKS;
        // Thread a shared budget across both queries so the combined per-source
        // total never exceeds MAX_TASKS. Assigned results are kept first.
        let mut tasks = self.search_capped(Q_ASSIGNED, Relation::Assigned, max).await?;
        let remaining = max.saturating_sub(tasks.len());
        let watching = self
            .search_capped(Q_REVIEW_REQUESTED, Relation::Watching, remaining)
            .await?;
        tasks.extend(watching);
        if tasks.len() >= max {
            tasks.truncate(max);
            eprintln!("[github] cắt bớt ở {}", max);
        }
        Ok(tasks)
    }
}

/// Gom creator/created/state_reason của một item GitHub vào 1 chuỗi JSON.
fn github_extra_json(it: &serde_json::Value) -> Option<String> {
    let mut extra = serde_json::Map::new();
    if let Some(u) = it["user"]["login"].as_str() {
        extra.insert("creator".into(), serde_json::Value::from(u));
    }
    if let Some(cr) = it["created_at"].as_str() {
        extra.insert("created".into(), serde_json::Value::from(cr));
    }
    if let Some(sr) = it["state_reason"].as_str() {
        extra.insert("state_reason".into(), serde_json::Value::from(sr));
    }
    if extra.is_empty() {
        None
    } else {
        Some(serde_json::Value::Object(extra).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn item_json(number: i64) -> serde_json::Value {
        serde_json::json!({
            "number": number,
            "title": "an issue",
            "body": "details",
            "html_url": "https://github.com/owner/repo/issues/7",
            "repository_url": "https://api.github.com/repos/owner/repo",
            "state": "open",
            "updated_at": "2026-07-10T00:00:00Z"
        })
    }

    #[tokio::test]
    async fn github_fetch_maps_assigned() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .and(query_param("q", "assignee:@me is:open is:issue"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({ "items": [item_json(7)] })),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .and(query_param("q", "review-requested:@me is:open is:pull-request"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({ "items": [] })),
            )
            .mount(&server)
            .await;

        let c = GitHubConnector::with_base(server.uri(), "TOKEN".into());
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].project_key, "owner/repo");
        assert_eq!(tasks[0].external_id, "owner/repo#7");
        assert_eq!(tasks[0].relation, Relation::Assigned);
    }

    #[tokio::test]
    async fn github_pagination() {
        let server = MockServer::start().await;
        let page1: Vec<serde_json::Value> = (0..100).map(item_json).collect();
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .and(query_param("page", "1"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({ "items": page1 })),
            )
            .mount(&server)
            .await;
        let page2: Vec<serde_json::Value> = (100..103).map(item_json).collect();
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .and(query_param("page", "2"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({ "items": page2 })),
            )
            .mount(&server)
            .await;

        let c = GitHubConnector::with_base(server.uri(), "TOKEN".into());
        let tasks = c
            .search_capped(Q_ASSIGNED, Relation::Assigned, crate::connectors::MAX_TASKS)
            .await
            .unwrap();
        assert_eq!(tasks.len(), 103);
    }

    #[tokio::test]
    async fn github_maps_review_requested_to_watching() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .and(query_param("q", "assignee:@me is:open is:issue"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({ "items": [] })),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .and(query_param("q", "review-requested:@me is:open is:pull-request"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({ "items": [item_json(12)] })),
            )
            .mount(&server)
            .await;

        let c = GitHubConnector::with_base(server.uri(), "TOKEN".into());
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].relation, Relation::Watching);
        assert_eq!(tasks[0].project_key, "owner/repo");
        assert_eq!(tasks[0].external_id, "owner/repo#12");
    }

    #[tokio::test]
    async fn github_returns_err_on_malformed_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({ "message": "boom" })),
            )
            .mount(&server)
            .await;

        let c = GitHubConnector::with_base(server.uri(), "TOKEN".into());
        assert!(c.fetch_tasks().await.is_err());
    }

    #[tokio::test]
    async fn map_item_dien_truong_kha_dung() {
        let it = serde_json::json!({
            "number": 7,
            "title": "an issue",
            "repository_url": "https://api.github.com/repos/owner/repo",
            "state": "open",
            "updated_at": "2026-07-10T00:00:00Z",
            "assignee": {"id": 42, "login": "octocat"},
            "milestone": {"title": "v1.0"},
            "user": {"login": "author1"},
            "created_at": "2026-07-01T00:00:00Z",
            "state_reason": "reopened"
        });
        let t = GitHubConnector::map_item(&it, Relation::Assigned);
        assert_eq!(t.assignee_id.as_deref(), Some("42"));
        assert_eq!(t.assignee_name.as_deref(), Some("octocat"));
        assert_eq!(t.milestone.as_deref(), Some("v1.0"));
        assert_eq!(t.status_native.as_deref(), Some("open"));
        let extra: serde_json::Value = serde_json::from_str(t.extra_json.as_deref().unwrap()).unwrap();
        assert_eq!(extra["creator"], "author1");
        assert_eq!(extra["created"], "2026-07-01T00:00:00Z");
        assert_eq!(extra["state_reason"], "reopened");
    }

    #[tokio::test]
    async fn github_returns_err_on_500() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/search/issues"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let c = GitHubConnector::with_base(server.uri(), "TOKEN".into());
        assert!(c.fetch_tasks().await.is_err());
    }
}
