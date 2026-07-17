use crate::connectors::normalized::{NormalizedTask, Relation, SourceStatus};
use crate::connectors::SourceConnector;
use crate::error::{AppError, AppResult};
use async_trait::async_trait;

pub struct GoogleConnector {
    access_token: String,
    tasks_base: String,
    calendar_base: String,
    lookahead_days: i64,
    now_rfc3339: String,
    client: reqwest::Client,
}

impl GoogleConnector {
    /// Test/deterministic: override base URLs + now. Trailing '/' is trimmed
    /// on both bases so path joins stay well-formed.
    pub fn with_bases(
        access_token: String,
        tasks_base: String,
        calendar_base: String,
        lookahead_days: i64,
        now_rfc3339: String,
    ) -> Self {
        Self {
            access_token,
            tasks_base: tasks_base.trim_end_matches('/').to_string(),
            calendar_base: calendar_base.trim_end_matches('/').to_string(),
            lookahead_days,
            now_rfc3339,
            client: reqwest::Client::new(),
        }
    }

    /// Production: default base URLs + now = chrono::Utc::now().to_rfc3339().
    pub fn new(access_token: String, lookahead_days: i64) -> Self {
        Self::with_bases(
            access_token,
            "https://tasks.googleapis.com".into(),
            "https://www.googleapis.com".into(),
            lookahead_days,
            chrono::Utc::now().to_rfc3339(),
        )
    }

    /// Issue an authenticated GET, mapping non-2xx and transport failures to
    /// Err (mirrors the github.rs conventions).
    async fn get_json(
        &self,
        url: String,
        query: &[(&str, &str)],
        label: &str,
    ) -> AppResult<serde_json::Value> {
        let resp = self
            .client
            .get(url)
            .query(query)
            .header("Authorization", format!("Bearer {}", self.access_token))
            .send()
            .await
            .map_err(crate::connectors::net_err)?;
        if !resp.status().is_success() {
            return Err(AppError::Network(format!(
                "google {} on {}",
                resp.status(),
                label
            )));
        }
        resp.json()
            .await
            .map_err(crate::connectors::net_err)
    }

    /// Fetch every page of a Google list endpoint following `nextPageToken`,
    /// returning the concatenated raw `items` Values.
    ///
    /// Items handling (Google-specific): a body whose `items` field is ABSENT
    /// (null / not present) is a legitimate empty list for Google (e.g. Tasks
    /// omits `items` when the list is empty) → Ok, no items. A body whose
    /// `items` is PRESENT but not an array is malformed → Err.
    async fn get_paginated_items(
        &self,
        url: String,
        base_query: &[(&str, &str)],
        label: &str,
    ) -> AppResult<Vec<serde_json::Value>> {
        let max = crate::connectors::MAX_TASKS;
        let mut out: Vec<serde_json::Value> = Vec::new();
        let mut page_token: Option<String> = None;
        loop {
            let token = page_token.clone();
            let mut query: Vec<(&str, &str)> = base_query.to_vec();
            query.push(("maxResults", "100"));
            if let Some(ref t) = token {
                query.push(("pageToken", t.as_str()));
            }
            let v = self.get_json(url.clone(), &query, label).await?;
            let items = match &v["items"] {
                serde_json::Value::Null => Vec::new(),
                serde_json::Value::Array(a) => a.clone(),
                _ => {
                    return Err(AppError::Network(format!(
                        "google: expected array or absent items at {}",
                        label
                    )))
                }
            };
            out.extend(items);
            // Follow nextPageToken while there is one and we are still under the
            // combined cap; otherwise stop.
            let next = v["nextPageToken"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            match next {
                Some(t) if out.len() < max => page_token = Some(t),
                _ => break,
            }
        }
        Ok(out)
    }

    /// Fetch Google Tasks (default list) mapped to NormalizedTask.
    async fn fetch_google_tasks(&self) -> AppResult<Vec<NormalizedTask>> {
        let url = format!("{}/tasks/v1/lists/@default/tasks", self.tasks_base);
        let raw = self
            .get_paginated_items(url, &[("showCompleted", "false")], "tasks")
            .await?;
        let out = raw
            .iter()
            .map(|it| {
                let completed = it["status"]
                    .as_str()
                    .map(|s| s == "completed")
                    .unwrap_or(false);
                NormalizedTask {
                    external_id: it["id"].as_str().unwrap_or("").to_string(),
                    project_key: "google_tasks".to_string(),
                    project_name: "Google Tasks".to_string(),
                    title: it["title"].as_str().unwrap_or("").to_string(),
                    description: it["notes"].as_str().map(|s| s.to_string()),
                    url: it["selfLink"].as_str().map(|s| s.to_string()),
                    priority: None,
                    due_date: it["due"].as_str().map(|s| s.to_string()),
                    relation: Relation::Assigned,
                    source_status: if completed {
                        SourceStatus::Closed
                    } else {
                        SourceStatus::Open
                    },
                    source_updated: it["updated"].as_str().map(|s| s.to_string()),
                    issue_type: None, category: None, milestone: None, version: None,
                    assignee_id: None, assignee_name: None,
                    status_native: it["status"].as_str().map(|s| s.to_string()),
                    start_date: None, estimated_hours: None, actual_hours: None,
                    parent_external_id: it["parent"].as_str().map(|s| s.to_string()),
                    is_parent: false, has_attachments: false, extra_json: None,
                }
            })
            .collect();
        Ok(out)
    }

    /// Fetch upcoming Calendar events (primary calendar) mapped to NormalizedTask.
    async fn fetch_calendar(&self) -> AppResult<Vec<NormalizedTask>> {
        // timeMax = now + lookahead_days, computed via chrono. A now that does
        // not parse as RFC3339 is a caller/config error → Invalid.
        let now = chrono::DateTime::parse_from_rfc3339(&self.now_rfc3339)
            .map_err(|e| AppError::Invalid(format!("google: invalid now_rfc3339: {}", e)))?;
        let time_max = now
            .checked_add_signed(chrono::Duration::days(self.lookahead_days))
            .ok_or_else(|| AppError::Invalid("lookahead_days out of range".into()))?
            .to_rfc3339();

        let url = format!("{}/calendar/v3/calendars/primary/events", self.calendar_base);
        let raw = self
            .get_paginated_items(
                url,
                &[
                    ("timeMin", self.now_rfc3339.as_str()),
                    ("timeMax", time_max.as_str()),
                    ("singleEvents", "true"),
                    ("orderBy", "startTime"),
                ],
                "calendar",
            )
            .await?;
        let out = raw
            .iter()
            .map(|it| {
                let due = it["start"]["dateTime"]
                    .as_str()
                    .or_else(|| it["start"]["date"].as_str())
                    .map(|s| s.to_string());
                NormalizedTask {
                    external_id: it["id"].as_str().unwrap_or("").to_string(),
                    project_key: "google_calendar".to_string(),
                    project_name: "Google Calendar".to_string(),
                    title: it["summary"].as_str().unwrap_or("").to_string(),
                    description: it["description"].as_str().map(|s| s.to_string()),
                    url: it["htmlLink"].as_str().map(|s| s.to_string()),
                    priority: None,
                    due_date: due,
                    relation: Relation::Assigned,
                    source_status: SourceStatus::Open,
                    source_updated: it["updated"].as_str().map(|s| s.to_string()),
                    issue_type: None, category: None, milestone: None, version: None,
                    assignee_id: it["organizer"]["email"].as_str().map(|s| s.to_string()),
                    assignee_name: it["organizer"]["displayName"]
                        .as_str()
                        .or_else(|| it["creator"]["displayName"].as_str())
                        .map(|s| s.to_string()),
                    status_native: it["status"].as_str().map(|s| s.to_string()),
                    start_date: None, estimated_hours: None, actual_hours: None,
                    parent_external_id: None, is_parent: false,
                    has_attachments: it["attachments"].as_array().map(|a| !a.is_empty()).unwrap_or(false),
                    extra_json: None,
                }
            })
            .collect();
        Ok(out)
    }
}

#[async_trait]
impl SourceConnector for GoogleConnector {
    fn source_id(&self) -> &'static str {
        "google"
    }

    async fn validate(&self) -> AppResult<()> {
        // Lightweight probe: fetch the tasks list; any HTTP/parse failure
        // surfaces as Err, contents ignored.
        self.fetch_google_tasks().await?;
        Ok(())
    }

    async fn fetch_tasks(&self) -> AppResult<Vec<NormalizedTask>> {
        // §4 contract: Tasks then Calendar, both with `?` — if EITHER errors the
        // whole fetch errors (never Ok with only the Tasks half).
        let mut out = self.fetch_google_tasks().await?;
        out.extend(self.fetch_calendar().await?);
        // Combined cap against MAX_TASKS; only warn if truncation happened.
        let max = crate::connectors::MAX_TASKS;
        if out.len() > max {
            eprintln!("[google] cắt bớt ở {} task", max);
            out.truncate(max);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const NOW: &str = "2026-07-15T00:00:00+00:00";

    #[tokio::test]
    async fn google_dien_truong_kha_dung() {
        let tasks_server = MockServer::start().await;
        let cal_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/tasks/v1/lists/@default/tasks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{
                    "id": "t1", "title": "child", "status": "needsAction",
                    "parent": "p9", "updated": "2026-07-14T00:00:00Z"
                }]
            })))
            .mount(&tasks_server)
            .await;
        Mock::given(method("GET"))
            .and(path("/calendar/v3/calendars/primary/events"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{
                    "id": "e1", "summary": "Standup", "status": "confirmed",
                    "start": {"dateTime": "2026-07-16T09:00:00Z"},
                    "organizer": {"email": "boss@x.com", "displayName": "Boss"},
                    "attachments": [{"title": "spec.pdf"}],
                    "updated": "2026-07-14T00:00:00Z"
                }]
            })))
            .mount(&cal_server)
            .await;
        let c = GoogleConnector::with_bases(
            "TOKEN".into(), tasks_server.uri(), cal_server.uri(), 14, NOW.into());
        let tasks = c.fetch_tasks().await.unwrap();
        let child = tasks.iter().find(|t| t.external_id == "t1").unwrap();
        assert_eq!(child.parent_external_id.as_deref(), Some("p9"));
        assert_eq!(child.status_native.as_deref(), Some("needsAction"));
        let ev = tasks.iter().find(|t| t.external_id == "e1").unwrap();
        assert_eq!(ev.assignee_name.as_deref(), Some("Boss"));
        assert!(ev.has_attachments);
        assert_eq!(ev.status_native.as_deref(), Some("confirmed"));
    }

    #[tokio::test]
    async fn google_connector_maps_tasks_and_events() {
        let tasks_server = MockServer::start().await;
        let cal_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/tasks/v1/lists/@default/tasks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{
                    "id": "t1",
                    "title": "Buy milk",
                    "status": "needsAction",
                    "due": "2026-07-20T00:00:00Z",
                    "updated": "2026-07-14T00:00:00Z"
                }, {
                    "id": "t2",
                    "title": "Old chore",
                    "status": "completed",
                    "updated": "2026-07-13T00:00:00Z"
                }]
            })))
            .mount(&tasks_server)
            .await;

        Mock::given(method("GET"))
            .and(path("/calendar/v3/calendars/primary/events"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{
                    "id": "e1",
                    "summary": "Standup",
                    "start": {"dateTime": "2026-07-16T09:00:00Z"},
                    "updated": "2026-07-14T00:00:00Z"
                }]
            })))
            .mount(&cal_server)
            .await;

        let c = GoogleConnector::with_bases(
            "TOKEN".into(),
            tasks_server.uri(),
            cal_server.uri(),
            14,
            NOW.into(),
        );
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 3);

        let task = tasks.iter().find(|t| t.external_id == "t1").unwrap();
        assert_eq!(task.project_key, "google_tasks");
        assert_eq!(task.source_status, SourceStatus::Open);

        // completed → Closed branch.
        let done = tasks.iter().find(|t| t.external_id == "t2").unwrap();
        assert_eq!(done.source_status, SourceStatus::Closed);

        let event = tasks
            .iter()
            .find(|t| t.project_key == "google_calendar")
            .unwrap();
        assert_eq!(event.external_id, "e1");
        assert_eq!(event.due_date, Some("2026-07-16T09:00:00Z".to_string()));
    }

    #[tokio::test]
    async fn google_connector_errs_on_malformed_calendar_body() {
        let tasks_server = MockServer::start().await;
        let cal_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/tasks/v1/lists/@default/tasks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{
                    "id": "t1",
                    "title": "Buy milk",
                    "status": "needsAction"
                }]
            })))
            .mount(&tasks_server)
            .await;

        // 200 with `items` PRESENT but not an array — a malformed body must
        // still fail the whole fetch (§4 guard applies to shape errors, not
        // just non-2xx). (An ABSENT items key is a legitimate empty list.)
        Mock::given(method("GET"))
            .and(path("/calendar/v3/calendars/primary/events"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": "nonsense"
            })))
            .mount(&cal_server)
            .await;

        let c = GoogleConnector::with_bases(
            "TOKEN".into(),
            tasks_server.uri(),
            cal_server.uri(),
            14,
            NOW.into(),
        );
        assert!(c.fetch_tasks().await.is_err());
    }

    #[tokio::test]
    async fn google_connector_errs_when_calendar_fails() {
        let tasks_server = MockServer::start().await;
        let cal_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/tasks/v1/lists/@default/tasks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{
                    "id": "t1",
                    "title": "Buy milk",
                    "status": "needsAction"
                }]
            })))
            .mount(&tasks_server)
            .await;

        Mock::given(method("GET"))
            .and(path("/calendar/v3/calendars/primary/events"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&cal_server)
            .await;

        let c = GoogleConnector::with_bases(
            "TOKEN".into(),
            tasks_server.uri(),
            cal_server.uri(),
            14,
            NOW.into(),
        );
        // §4 contract: a Calendar failure must fail the whole fetch, not return
        // Ok with only the Tasks half.
        assert!(c.fetch_tasks().await.is_err());
    }

    #[tokio::test]
    async fn google_connector_ok_when_tasks_items_absent() {
        // Google Tasks omits the `items` field entirely for an empty list; a
        // Calendar-only user must NOT get an error, and should receive just the
        // event.
        let tasks_server = MockServer::start().await;
        let cal_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/tasks/v1/lists/@default/tasks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
            .mount(&tasks_server)
            .await;

        Mock::given(method("GET"))
            .and(path("/calendar/v3/calendars/primary/events"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{
                    "id": "e1",
                    "summary": "Standup",
                    "start": {"dateTime": "2026-07-16T09:00:00Z"}
                }]
            })))
            .mount(&cal_server)
            .await;

        let c = GoogleConnector::with_bases(
            "TOKEN".into(),
            tasks_server.uri(),
            cal_server.uri(),
            14,
            NOW.into(),
        );
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].project_key, "google_calendar");
        assert_eq!(tasks[0].external_id, "e1");
    }

    #[tokio::test]
    async fn google_connector_paginates_tasks() {
        // First page (no pageToken) hands back a nextPageToken; the token page
        // returns the second item with no token. Both must be collected.
        let tasks_server = MockServer::start().await;
        let cal_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/tasks/v1/lists/@default/tasks"))
            .and(query_param_is_missing("pageToken"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{"id": "t1", "title": "Page 1", "status": "needsAction"}],
                "nextPageToken": "p2"
            })))
            .mount(&tasks_server)
            .await;

        Mock::given(method("GET"))
            .and(path("/tasks/v1/lists/@default/tasks"))
            .and(query_param("pageToken", "p2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [{"id": "t2", "title": "Page 2", "status": "needsAction"}]
            })))
            .mount(&tasks_server)
            .await;

        Mock::given(method("GET"))
            .and(path("/calendar/v3/calendars/primary/events"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": []
            })))
            .mount(&cal_server)
            .await;

        let c = GoogleConnector::with_bases(
            "TOKEN".into(),
            tasks_server.uri(),
            cal_server.uri(),
            14,
            NOW.into(),
        );
        let tasks = c.fetch_tasks().await.unwrap();
        assert_eq!(tasks.len(), 2);
        assert!(tasks.iter().any(|t| t.external_id == "t1"));
        assert!(tasks.iter().any(|t| t.external_id == "t2"));
    }
}
