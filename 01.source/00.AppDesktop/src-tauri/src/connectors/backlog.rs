use crate::connectors::normalized::{NormalizedProject, NormalizedTask, Relation, SourceStatus};
use crate::connectors::SourceConnector;
use crate::error::{AppError, AppResult};
use async_trait::async_trait;
use std::collections::HashMap;

const PAGE_SIZE: usize = 100;

#[derive(Debug, Clone, serde::Serialize)]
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

#[derive(Debug, Clone, serde::Serialize)]
pub struct BacklogComment {
    pub id: i64,
    pub author: Option<String>,
    pub created: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct BacklogUser {
    pub id: i64,
    pub name: String,
}

/// Nối tên các phần tử trong mảng object Backlog (category/milestone/versions).
/// Trả None nếu rỗng.
fn join_names(v: &serde_json::Value) -> Option<String> {
    let arr = v.as_array()?;
    let names: Vec<String> = arr
        .iter()
        .filter_map(|x| x["name"].as_str().map(|s| s.to_string()))
        .collect();
    if names.is_empty() {
        None
    } else {
        Some(names.join(", "))
    }
}

/// Gom các trường phụ (resolution, custom fields, creator, created) thành 1 chuỗi
/// JSON để lưu vào cột `extra_json`. Trả None nếu không có gì.
fn backlog_extra_json(v: &serde_json::Value) -> Option<String> {
    let mut extra = serde_json::Map::new();
    if let Some(r) = v["resolution"]["name"].as_str() {
        extra.insert("resolution".into(), serde_json::Value::from(r));
    }
    if let Some(cf) = v["customFields"].as_array() {
        let items: Vec<serde_json::Value> = cf
            .iter()
            .map(|f| {
                serde_json::json!({
                    "name": f["name"].as_str().unwrap_or(""),
                    "value": f["value"].clone(),
                })
            })
            .collect();
        if !items.is_empty() {
            extra.insert("custom_fields".into(), serde_json::Value::Array(items));
        }
    }
    if let Some(cu) = v["createdUser"]["name"].as_str() {
        extra.insert("creator".into(), serde_json::Value::from(cu));
    }
    if let Some(cr) = v["created"].as_str() {
        extra.insert("created".into(), serde_json::Value::from(cr));
    }
    if extra.is_empty() {
        None
    } else {
        Some(serde_json::Value::Object(extra).to_string())
    }
}

/// Build a `BacklogConnector` from a decrypted config triple (returns the
/// concrete type so callers can use the read/write methods below).
pub fn build(config_json: &str, secret: &[u8]) -> AppResult<BacklogConnector> {
    let cfg: serde_json::Value = serde_json::from_str(config_json)
        .map_err(|e| AppError::Invalid(format!("config_json: {e}")))?;
    let space = cfg["space_url"]
        .as_str()
        .ok_or_else(|| AppError::Invalid("config missing space_url".into()))?;
    Ok(BacklogConnector::new(
        format!("https://{}", space),
        String::from_utf8_lossy(secret).to_string(),
    ))
}

pub struct BacklogConnector {
    base: String,
    api_key: String,
    client: reqwest::Client,
}

impl BacklogConnector {
    pub fn new(base: String, api_key: String) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            api_key,
            client: reqwest::Client::new(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    async fn get_json(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> AppResult<serde_json::Value> {
        let mut q: Vec<(&str, &str)> = vec![("apiKey", &self.api_key)];
        q.extend_from_slice(query);
        let resp = self
            .client
            .get(self.url(path))
            .query(&q)
            .send()
            .await
            .map_err(crate::connectors::net_err)?;
        if !resp.status().is_success() {
            return Err(AppError::Network(format!(
                "backlog {} on {}",
                resp.status(),
                path
            )));
        }
        resp.json()
            .await
            .map_err(crate::connectors::net_err)
    }

    async fn send_form(
        &self,
        method: reqwest::Method,
        path: &str,
        form: &[(&str, String)],
    ) -> AppResult<serde_json::Value> {
        let resp = self
            .client
            .request(method, self.url(path))
            .query(&[("apiKey", &self.api_key)])
            .form(form)
            .send()
            .await
            .map_err(crate::connectors::net_err)?;
        if !resp.status().is_success() {
            return Err(AppError::Network(format!(
                "backlog {} on {}",
                resp.status(),
                path
            )));
        }
        resp.json().await.map_err(crate::connectors::net_err)
    }

    pub async fn get_issue(&self, issue_key: &str) -> AppResult<BacklogIssueDetail> {
        let v = self
            .get_json(&format!("/api/v2/issues/{}", issue_key), &[])
            .await?;
        Ok(BacklogIssueDetail {
            issue_key: v["issueKey"].as_str().unwrap_or(issue_key).to_string(),
            summary: v["summary"].as_str().unwrap_or("").to_string(),
            description: v["description"].as_str().map(|s| s.to_string()),
            status: v["status"]["name"].as_str().unwrap_or("").to_string(),
            project_id: v["projectId"].as_i64().unwrap_or(0),
            assignee_id: v["assignee"]["id"].as_i64(),
            assignee_name: v["assignee"]["name"].as_str().map(|s| s.to_string()),
            url: format!("{}/view/{}", self.base, issue_key),
        })
    }

    /// Fetch up to 100 comments, oldest first.
    pub async fn get_comments(&self, issue_key: &str) -> AppResult<Vec<BacklogComment>> {
        let v = self
            .get_json(
                &format!("/api/v2/issues/{}/comments", issue_key),
                &[("count", "100"), ("order", "asc")],
            )
            .await?;
        let arr = v.as_array().ok_or_else(|| {
            AppError::Network("backlog: expected JSON array for comments".into())
        })?;
        Ok(arr
            .iter()
            .map(|c| BacklogComment {
                id: c["id"].as_i64().unwrap_or(0),
                author: c["createdUser"]["name"].as_str().map(|s| s.to_string()),
                created: c["created"].as_str().map(|s| s.to_string()),
                content: c["content"].as_str().map(|s| s.to_string()),
            })
            .collect())
    }

    pub async fn get_project_users(&self, project_id: i64) -> AppResult<Vec<BacklogUser>> {
        let v = self
            .get_json(&format!("/api/v2/projects/{}/users", project_id), &[])
            .await?;
        let arr = v.as_array().ok_or_else(|| {
            AppError::Network("backlog: expected JSON array for project users".into())
        })?;
        Ok(arr
            .iter()
            .filter_map(|u| {
                Some(BacklogUser {
                    id: u["id"].as_i64()?,
                    name: u["name"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect())
    }

    /// PATCH an issue. Any of summary/assignee/comment may be set; `notified` adds
    /// `notifiedUserId[]` so Backlog notifies those users of this update.
    pub async fn update_issue(
        &self,
        issue_key: &str,
        summary: Option<&str>,
        assignee_id: Option<i64>,
        notified: &[i64],
        comment: Option<&str>,
    ) -> AppResult<()> {
        let mut form: Vec<(&str, String)> = Vec::new();
        if let Some(s) = summary {
            form.push(("summary", s.to_string()));
        }
        if let Some(a) = assignee_id {
            form.push(("assigneeId", a.to_string()));
        }
        if let Some(c) = comment {
            form.push(("comment", c.to_string()));
        }
        for id in notified {
            form.push(("notifiedUserId[]", id.to_string()));
        }
        self.send_form(
            reqwest::Method::PATCH,
            &format!("/api/v2/issues/{}", issue_key),
            &form,
        )
        .await
        .map(|_| ())
    }

    pub async fn add_comment(
        &self,
        issue_key: &str,
        content: &str,
        notified: &[i64],
    ) -> AppResult<BacklogComment> {
        let mut form: Vec<(&str, String)> = vec![("content", content.to_string())];
        for id in notified {
            form.push(("notifiedUserId[]", id.to_string()));
        }
        let v = self
            .send_form(
                reqwest::Method::POST,
                &format!("/api/v2/issues/{}/comments", issue_key),
                &form,
            )
            .await?;
        Ok(BacklogComment {
            id: v["id"].as_i64().unwrap_or(0),
            author: v["createdUser"]["name"].as_str().map(|s| s.to_string()),
            created: v["created"].as_str().map(|s| s.to_string()),
            content: v["content"].as_str().map(|s| s.to_string()),
        })
    }

    async fn my_id(&self) -> AppResult<i64> {
        let v = self.get_json("/api/v2/users/myself", &[]).await?;
        v["id"]
            .as_i64()
            .ok_or_else(|| AppError::Network("no myself id".into()))
    }

    async fn project_key(&self, project_id: i64) -> AppResult<(String, String)> {
        let v = self
            .get_json(&format!("/api/v2/projects/{}", project_id), &[])
            .await?;
        Ok((
            v["projectKey"].as_str().unwrap_or("").to_string(),
            v["name"].as_str().unwrap_or("").to_string(),
        ))
    }

    fn map_issue(
        &self,
        v: &serde_json::Value,
        pkey: &str,
        pname: &str,
        rel: Relation,
    ) -> NormalizedTask {
        let closed = v["status"]["name"]
            .as_str()
            .map(|s| s.eq_ignore_ascii_case("closed"))
            .unwrap_or(false);
        NormalizedTask {
            external_id: v["issueKey"].as_str().unwrap_or("").to_string(),
            project_key: pkey.to_string(),
            project_name: pname.to_string(),
            title: v["summary"].as_str().unwrap_or("").to_string(),
            description: v["description"].as_str().map(|s| s.to_string()),
            url: Some(format!(
                "{}/view/{}",
                self.base,
                v["issueKey"].as_str().unwrap_or("")
            )),
            priority: v["priority"]["name"].as_str().map(|s| s.to_lowercase()),
            due_date: v["dueDate"].as_str().map(|s| s.to_string()),
            relation: rel,
            source_status: if closed {
                SourceStatus::Closed
            } else {
                SourceStatus::Open
            },
            source_updated: v["updated"].as_str().map(|s| s.to_string()),
            issue_type: v["issueType"]["name"].as_str().map(|s| s.to_string()),
            category: join_names(&v["category"]),
            milestone: join_names(&v["milestone"]),
            version: join_names(&v["versions"]),
            assignee_id: v["assignee"]["id"].as_i64().map(|n| n.to_string()),
            assignee_name: v["assignee"]["name"].as_str().map(|s| s.to_string()),
            status_native: v["status"]["name"].as_str().map(|s| s.to_string()),
            start_date: v["startDate"].as_str().map(|s| s.to_string()),
            estimated_hours: v["estimatedHours"].as_f64(),
            actual_hours: v["actualHours"].as_f64(),
            parent_external_id: v["parentIssueId"].as_i64().map(|n| n.to_string()),
            is_parent: false, // Backlog không cho biết trực tiếp; suy ra ở plan sau nếu cần.
            has_attachments: v["attachments"].as_array().map(|a| !a.is_empty()).unwrap_or(false),
            extra_json: backlog_extra_json(v),
        }
    }

    /// Fetch a paginated list of raw issue JSON objects from `path`.
    ///
    /// `extract` pulls the issue object out of each list element (identity for
    /// `/issues`, `["issue"]` for `/watchings`). Loops with `count=100` and an
    /// increasing `offset` until a page returns < 100 items or `remaining`
    /// (headroom against [`MAX_TASKS`]) is exhausted.
    async fn fetch_paged(
        &self,
        path: &str,
        base_query: &[(&str, &str)],
        remaining: usize,
        extract: impl Fn(&serde_json::Value) -> serde_json::Value,
    ) -> AppResult<Vec<serde_json::Value>> {
        let mut out: Vec<serde_json::Value> = Vec::new();
        let mut offset: usize = 0;
        let count = PAGE_SIZE.to_string();
        loop {
            if out.len() >= remaining {
                break;
            }
            let offset_str = offset.to_string();
            let mut q: Vec<(&str, &str)> = base_query.to_vec();
            q.push(("count", &count));
            q.push(("offset", &offset_str));
            let v = self.get_json(path, &q).await?;
            let arr = v.as_array().ok_or_else(|| {
                AppError::Network(format!("backlog: expected JSON array at {}", path))
            })?;
            let page_len = arr.len();
            for item in arr {
                out.push(extract(item));
            }
            if page_len < PAGE_SIZE {
                break;
            }
            offset += PAGE_SIZE;
        }
        Ok(out)
    }

    /// Resolve (project_key, project_name) for an issue, using and populating a
    /// per-fetch cache keyed by `projectId`.
    async fn resolve_project(
        &self,
        issue: &serde_json::Value,
        cache: &mut HashMap<i64, (String, String)>,
    ) -> AppResult<(String, String)> {
        let pid = issue["projectId"].as_i64().unwrap_or(0);
        if let Some(p) = cache.get(&pid) {
            return Ok(p.clone());
        }
        let p = self.project_key(pid).await?;
        cache.insert(pid, p.clone());
        Ok(p)
    }
}

#[async_trait]
impl SourceConnector for BacklogConnector {
    fn source_id(&self) -> &'static str {
        "backlog"
    }

    async fn validate(&self) -> AppResult<()> {
        self.my_id().await.map(|_| ())
    }

    /// All projects the caller has joined (`GET /api/v2/projects`). For a
    /// non-admin API key this returns exactly the member projects — so a project
    /// the user belongs to but has no assigned/watched issue in still shows up.
    async fn fetch_projects(&self) -> AppResult<Vec<NormalizedProject>> {
        let v = self.get_json("/api/v2/projects", &[]).await?;
        let arr = v.as_array().ok_or_else(|| {
            AppError::Network("backlog: expected JSON array at /api/v2/projects".into())
        })?;
        Ok(arr
            .iter()
            .map(|p| NormalizedProject {
                key: p["projectKey"].as_str().unwrap_or("").to_string(),
                name: p["name"].as_str().unwrap_or("").to_string(),
            })
            .filter(|p| !p.key.is_empty())
            .collect())
    }

    async fn fetch_tasks(&self) -> AppResult<Vec<NormalizedTask>> {
        let max = crate::connectors::MAX_TASKS;
        let my_id = self.my_id().await?;
        let my_id_str = my_id.to_string();

        let mut project_cache: HashMap<i64, (String, String)> = HashMap::new();
        let mut tasks: Vec<NormalizedTask> = Vec::new();

        // Assigned issues.
        let assigned = self
            .fetch_paged(
                "/api/v2/issues",
                &[("assigneeId[]", &my_id_str)],
                max,
                |item| item.clone(),
            )
            .await?;
        for issue in &assigned {
            let (pkey, pname) = self.resolve_project(issue, &mut project_cache).await?;
            tasks.push(self.map_issue(issue, &pkey, &pname, Relation::Assigned));
        }

        // Watched issues (each element wraps the issue under `issue`).
        // Backlog exposes this as `GET /api/v2/users/:userId/watchings` — the id
        // is a path segment, NOT a `userId` query param (that path 400s).
        let remaining = max.saturating_sub(tasks.len());
        let watchings_path = format!("/api/v2/users/{}/watchings", my_id);
        let watching = self
            .fetch_paged(&watchings_path, &[], remaining, |item| item["issue"].clone())
            .await?;
        for issue in &watching {
            let (pkey, pname) = self.resolve_project(issue, &mut project_cache).await?;
            tasks.push(self.map_issue(issue, &pkey, &pname, Relation::Watching));
        }

        if tasks.len() >= max {
            tasks.truncate(max);
            eprintln!("[backlog] cắt bớt ở {} task", max);
        }

        Ok(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{body_string_contains, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn issue_json(key: &str) -> serde_json::Value {
        serde_json::json!({
            "issueKey": key, "summary": "t", "projectId": 5,
            "status": {"name": "Open"}, "updated": "2026-07-10T00:00:00Z"
        })
    }
    #[tokio::test]
    async fn fetch_maps_issues_to_normalized() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/users/myself"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"id":100,"name":"me"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "issueKey":"PROJ-1","summary":"Fix login","projectId":5,
                "priority":{"name":"High"},"dueDate":"2026-08-01T00:00:00Z",
                "status":{"name":"In Progress"},"updated":"2026-07-10T00:00:00Z"
            }])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/users/100/watchings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/projects/5"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"projectKey":"PROJ","name":"Project"})),
            )
            .mount(&server)
            .await;

        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].external_id, "PROJ-1");
        assert_eq!(tasks[0].project_key, "PROJ");
        assert_eq!(
            tasks[0].relation,
            crate::connectors::normalized::Relation::Assigned
        );
    }

    #[tokio::test]
    async fn fetch_maps_watching_to_normalized() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/users/myself"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":100})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/users/100/watchings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "issue": {
                    "issueKey":"PROJ-9","summary":"Watched item","projectId":5,
                    "status":{"name":"Open"},"updated":"2026-07-11T00:00:00Z"
                }
            }])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/projects/5"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"projectKey":"PROJ","name":"Project"})),
            )
            .mount(&server)
            .await;

        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].external_id, "PROJ-9");
        assert_eq!(tasks[0].project_key, "PROJ");
        assert_eq!(tasks[0].relation, Relation::Watching);
    }

    #[tokio::test]
    async fn fetch_returns_err_on_non_array_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/users/myself"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":100})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"errors":[{"message":"boom"}]})),
            )
            .mount(&server)
            .await;

        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        assert!(c.fetch_tasks().await.is_err());
    }

    #[tokio::test]
    async fn backlog_pagination() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/users/myself"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":100})))
            .mount(&server)
            .await;

        let page0: Vec<serde_json::Value> =
            (0..100).map(|i| issue_json(&format!("PROJ-{}", i))).collect();
        Mock::given(method("GET"))
            .and(path("/api/v2/issues"))
            .and(query_param("offset", "0"))
            .respond_with(ResponseTemplate::new(200).set_body_json(page0))
            .mount(&server)
            .await;

        let page1: Vec<serde_json::Value> = (100..105)
            .map(|i| issue_json(&format!("PROJ-{}", i)))
            .collect();
        Mock::given(method("GET"))
            .and(path("/api/v2/issues"))
            .and(query_param("offset", "100"))
            .respond_with(ResponseTemplate::new(200).set_body_json(page1))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/api/v2/users/100/watchings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/projects/5"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"projectKey":"PROJ","name":"Project"})),
            )
            .mount(&server)
            .await;

        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 105);
    }

    #[tokio::test]
    async fn fetch_projects_maps_member_projects() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/projects"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"id": 1, "projectKey": "PROJ", "name": "Project One"},
                {"id": 2, "projectKey": "EMPTY", "name": "No Tasks Here"},
                {"id": 3, "projectKey": "", "name": "skipped: blank key"}
            ])))
            .mount(&server)
            .await;

        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let projects = c.fetch_projects().await.unwrap();
        assert_eq!(projects.len(), 2);
        assert_eq!(projects[0].key, "PROJ");
        assert_eq!(projects[0].name, "Project One");
        assert_eq!(projects[1].key, "EMPTY");
    }

    #[tokio::test]
    async fn fetch_projects_errs_on_non_array_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/projects"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"errors": [{"message": "boom"}]})),
            )
            .mount(&server)
            .await;

        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        assert!(c.fetch_projects().await.is_err());
    }

    #[tokio::test]
    async fn get_issue_maps_detail() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues/PROJ-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "issueKey":"PROJ-1","summary":"ログイン","description":"詳細",
                "projectId":5,"status":{"name":"Open"},
                "assignee":{"id":7,"name":"田中"}
            })))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let d = c.get_issue("PROJ-1").await.unwrap();
        assert_eq!(d.issue_key, "PROJ-1");
        assert_eq!(d.summary, "ログイン");
        assert_eq!(d.description.as_deref(), Some("詳細"));
        assert_eq!(d.project_id, 5);
        assert_eq!(d.assignee_id, Some(7));
        assert_eq!(d.assignee_name.as_deref(), Some("田中"));
        assert!(d.url.ends_with("/view/PROJ-1"));
    }

    #[tokio::test]
    async fn get_comments_maps_and_orders() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues/PROJ-1/comments"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"id":11,"content":"最初","created":"2026-07-10T00:00:00Z","createdUser":{"name":"A"}},
                {"id":12,"content":"次","created":"2026-07-11T00:00:00Z","createdUser":{"name":"B"}}
            ])))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let cs = c.get_comments("PROJ-1").await.unwrap();
        assert_eq!(cs.len(), 2);
        assert_eq!(cs[0].id, 11);
        assert_eq!(cs[0].content.as_deref(), Some("最初"));
        assert_eq!(cs[0].author.as_deref(), Some("A"));
    }

    #[tokio::test]
    async fn get_project_users_maps() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/projects/5/users"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"id":7,"name":"田中"},{"id":8,"name":"佐藤"}
            ])))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let us = c.get_project_users(5).await.unwrap();
        assert_eq!(us.len(), 2);
        assert_eq!(us[0].id, 7);
        assert_eq!(us[1].name, "佐藤");
    }

    #[tokio::test]
    async fn update_issue_sends_summary_assignee_notify() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/api/v2/issues/PROJ-1"))
            .and(body_string_contains("summary=New"))
            .and(body_string_contains("assigneeId=8"))
            .and(body_string_contains("notifiedUserId"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":1})))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        c.update_issue("PROJ-1", Some("New"), Some(8), &[7, 8], None)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn add_comment_sends_content_and_notify() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v2/issues/PROJ-1/comments"))
            .and(body_string_contains("content="))
            .and(body_string_contains("notifiedUserId"))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id":99,"content":"dịch","created":"2026-07-12T00:00:00Z","createdUser":{"name":"me"}
            })))
            .mount(&server)
            .await;
        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        let out = c.add_comment("PROJ-1", "dịch", &[7]).await.unwrap();
        assert_eq!(out.id, 99);
    }

    #[tokio::test]
    async fn map_issue_dien_truong_giau() {
        let c = BacklogConnector::new("https://x.example".into(), "APIKEY".into());
        let v = serde_json::json!({
            "issueKey": "PROJ-1",
            "summary": "ログイン",
            "description": "詳細",
            "issueType": {"name": "Bug"},
            "category": [{"name": "Auth"}, {"name": "Login"}],
            "milestone": [{"name": "Sprint 12"}],
            "versions": [{"name": "Ver2"}],
            "assignee": {"id": 7, "name": "田中"},
            "priority": {"name": "High"},
            "status": {"name": "処理中"},
            "startDate": "2026-07-14T00:00:00Z",
            "dueDate": "2026-07-16T00:00:00Z",
            "estimatedHours": 8,
            "actualHours": 5,
            "parentIssueId": 300,
            "attachments": [{"id": 1, "name": "a.xlsx"}],
            "resolution": {"name": "対応済み"},
            "customFields": [{"name": "原因", "value": "edge-case"}],
            "createdUser": {"name": "佐藤"},
            "created": "2026-07-10T00:00:00Z",
            "updated": "2026-07-12T00:00:00Z"
        });
        let t = c.map_issue(&v, "PROJ", "Project", Relation::Assigned);
        assert_eq!(t.issue_type.as_deref(), Some("Bug"));
        assert_eq!(t.category.as_deref(), Some("Auth, Login"));
        assert_eq!(t.milestone.as_deref(), Some("Sprint 12"));
        assert_eq!(t.version.as_deref(), Some("Ver2"));
        assert_eq!(t.assignee_id.as_deref(), Some("7"));
        assert_eq!(t.assignee_name.as_deref(), Some("田中"));
        assert_eq!(t.status_native.as_deref(), Some("処理中"));
        assert_eq!(t.start_date.as_deref(), Some("2026-07-14T00:00:00Z"));
        assert_eq!(t.estimated_hours, Some(8.0));
        assert_eq!(t.actual_hours, Some(5.0));
        assert_eq!(t.parent_external_id.as_deref(), Some("300"));
        assert!(t.has_attachments);
        let extra: serde_json::Value = serde_json::from_str(t.extra_json.as_deref().unwrap()).unwrap();
        assert_eq!(extra["resolution"], "対応済み");
        assert_eq!(extra["custom_fields"][0]["name"], "原因");
        assert_eq!(extra["creator"], "佐藤");
    }

    #[tokio::test]
    async fn fetch_returns_err_on_500() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/users/myself"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":100})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/issues"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let c = BacklogConnector::new(server.uri(), "APIKEY".into());
        assert!(c.fetch_tasks().await.is_err());
    }
}
