use crate::error::AppResult;
use crate::models::{NewTodo, Task, TaskFilter};
use chrono::Utc;
use sqlx::SqlitePool;

pub(crate) fn now() -> String {
    Utc::now().to_rfc3339()
}

/// Tập substring (khớp không phân biệt hoa/thường cho ASCII) phân loại
/// `status_native` gốc của nguồn vào 1 nhóm trạng thái của mock. Heuristic +
/// tinh chỉnh được. **Giữ ĐỒNG BỘ** với `STATUS_GROUP_NATIVES` trong
/// `src/utils/taskTable.ts`.
fn status_group_natives(group: &str) -> Vec<&'static str> {
    match group {
        "open" => vec!["open", "未対応", "new", "todo", "to do", "backlog"],
        "in_progress" => vec!["in progress", "処理中", "doing", "wip"],
        "review" => vec!["review", "レビュー"],
        "testing" => vec!["testing", "test", "qa", "テスト"],
        "resolved" => vec!["resolved", "resolve", "処理済", "fixed"],
        "reopen" => vec!["re-open", "reopen", "再オープン"],
        "closed" => vec!["closed", "close", "完了", "クローズ", "done"],
        _ => vec![],
    }
}

/// Mệnh đề SQL cho `status_group` (rỗng nếu 'all'/không xác định). `not_closed`
/// = status_native NULL hoặc KHÔNG khớp nhóm 'closed'.
fn status_group_clause(group: &str) -> String {
    match group {
        "all" | "" => String::new(),
        "not_closed" => {
            let ors: Vec<String> = status_group_natives("closed")
                .iter()
                .map(|_| "status_native LIKE ?".to_string())
                .collect();
            format!(" AND (status_native IS NULL OR NOT ({}))", ors.join(" OR "))
        }
        other => {
            let nats = status_group_natives(other);
            if nats.is_empty() {
                return String::new();
            }
            let ors: Vec<String> = nats.iter().map(|_| "status_native LIKE ?".to_string()).collect();
            format!(" AND ({})", ors.join(" OR "))
        }
    }
}

/// Danh sách bind pattern (`%name%`) khớp thứ tự placeholder trong `status_group_clause`.
fn status_group_binds(group: &str) -> Vec<String> {
    let nats = match group {
        "not_closed" => status_group_natives("closed"),
        "all" | "" => return vec![],
        other => status_group_natives(other),
    };
    nats.iter().map(|s| format!("%{}%", s)).collect()
}

pub async fn create_todo(pool: &SqlitePool, t: NewTodo) -> AppResult<i64> {
    let ts = now();
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO tasks(source, external_id, project_id, title, description, status, relation, priority, due_date, created_at, updated_at)
         VALUES('manual', NULL, ?, ?, ?, 'open', 'manual', ?, ?, ?, ?) RETURNING id")
        .bind(t.project_id).bind(t.title).bind(t.description)
        .bind(t.priority).bind(t.due_date).bind(&ts).bind(&ts)
        .fetch_one(pool).await?;
    Ok(row.0)
}

pub async fn set_status(pool: &SqlitePool, id: i64, status: &str) -> AppResult<()> {
    let completed = if status == "done" { Some(now()) } else { None };
    sqlx::query("UPDATE tasks SET status=?, completed_at=?, updated_at=? WHERE id=?")
        .bind(status)
        .bind(completed)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Fetch a single task by id (used to resolve issueKey/source for Backlog commands).
pub async fn get_task(pool: &SqlitePool, id: i64) -> AppResult<Option<Task>> {
    Ok(sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id=?")
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

/// Update just the cached title (after pushing a translated title to the source).
pub async fn set_title(pool: &SqlitePool, id: i64, title: &str) -> AppResult<()> {
    sqlx::query("UPDATE tasks SET title=?, updated_at=? WHERE id=?")
        .bind(title)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_todo(pool: &SqlitePool, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM tasks WHERE id=? AND source='manual'")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Normalized task input already resolved to a local `project_id` (the sync
/// layer resolves it from a `NormalizedTask` before calling upsert).
pub struct SourceTaskInput {
    pub source: String,
    pub external_id: String,
    pub project_id: i64,
    pub title: String,
    pub description: Option<String>,
    pub url: Option<String>,
    pub priority: Option<String>,
    pub due_date: Option<String>,
    pub relation: String,
    pub source_status_closed: bool,
    pub source_updated: Option<String>,
    // ---- Trường "giàu" (nguồn không hỗ trợ để None/false) ----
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
}

/// Insert or update a task fetched from a source. A user's `done` status is
/// preserved across syncs; only the source-derived status transitions between
/// `open` and `archived`.
pub async fn upsert_from_source(pool: &SqlitePool, t: &SourceTaskInput) -> AppResult<()> {
    let ts = now();
    // status khi insert mới: 'archived' nếu nguồn đã đóng, ngược lại 'open'
    let new_status = if t.source_status_closed {
        "archived"
    } else {
        "open"
    };
    sqlx::query(
        "INSERT INTO tasks(source, external_id, project_id, title, description, url, status, relation, priority, due_date, source_updated, created_at, updated_at,
           issue_type, category, milestone, version, assignee_id, assignee_name, status_native, start_date, estimated_hours, actual_hours, parent_external_id, is_parent, has_attachments, extra_json)
         VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?, ?,?,?,?,?,?,?,?,?,?,?,?,?,?)
         ON CONFLICT(source, external_id) WHERE external_id IS NOT NULL DO UPDATE SET
           project_id=excluded.project_id, title=excluded.title, description=excluded.description,
           url=excluded.url, priority=excluded.priority, due_date=excluded.due_date,
           relation=excluded.relation, source_updated=excluded.source_updated, updated_at=excluded.updated_at,
           -- giữ 'done' của người dùng; chỉ đổi status khi nguồn đóng, hoặc từ archived về open khi nguồn mở lại
           status = CASE
             WHEN tasks.status='done' THEN 'done'
             WHEN excluded.status='archived' THEN 'archived'
             ELSE 'open' END,
           issue_type=excluded.issue_type, category=excluded.category, milestone=excluded.milestone,
           version=excluded.version, assignee_id=excluded.assignee_id, assignee_name=excluded.assignee_name,
           status_native=excluded.status_native, start_date=excluded.start_date,
           estimated_hours=excluded.estimated_hours, actual_hours=excluded.actual_hours,
           parent_external_id=excluded.parent_external_id, is_parent=excluded.is_parent,
           has_attachments=excluded.has_attachments, extra_json=excluded.extra_json")
        .bind(&t.source).bind(&t.external_id).bind(t.project_id).bind(&t.title)
        .bind(&t.description).bind(&t.url).bind(new_status).bind(&t.relation)
        .bind(&t.priority).bind(&t.due_date).bind(&t.source_updated).bind(&ts).bind(&ts)
        .bind(&t.issue_type).bind(&t.category).bind(&t.milestone).bind(&t.version)
        .bind(&t.assignee_id).bind(&t.assignee_name).bind(&t.status_native).bind(&t.start_date)
        .bind(t.estimated_hours).bind(t.actual_hours).bind(&t.parent_external_id)
        .bind(t.is_parent).bind(t.has_attachments).bind(&t.extra_json)
        .execute(pool).await?;
    Ok(())
}

/// Chuyển sang 'archived' các task 'open' của nguồn `source` mà external_id KHÔNG
/// nằm trong `present`. KHÔNG đụng task 'done' hay 'manual'. `present` = danh sách
/// external_id vừa fetch được.
pub async fn archive_missing(pool: &SqlitePool, source: &str, present: &[String]) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let rows: Vec<(i64, Option<String>)> =
        sqlx::query_as("SELECT id, external_id FROM tasks WHERE source=? AND status='open'")
            .bind(source)
            .fetch_all(&mut *tx)
            .await?;
    let present: std::collections::HashSet<&String> = present.iter().collect();
    for (id, ext) in rows {
        if let Some(e) = ext {
            if !present.contains(&e) {
                sqlx::query("UPDATE tasks SET status='archived', updated_at=? WHERE id=?")
                    .bind(now())
                    .bind(id)
                    .execute(&mut *tx)
                    .await?;
            }
        }
    }
    tx.commit().await?;
    Ok(())
}

pub async fn list_tasks(pool: &SqlitePool, f: TaskFilter) -> AppResult<Vec<Task>> {
    let mut sql = String::from("SELECT * FROM tasks WHERE 1=1");
    if f.project_id.is_some() {
        sql.push_str(" AND project_id = ?");
    }
    if f.source.is_some() {
        sql.push_str(" AND source = ?");
    }
    if f.status.is_some() {
        sql.push_str(" AND status = ?");
    }
    if f.relation.is_some() {
        sql.push_str(" AND relation = ?");
    }
    if f.issue_type.is_some() {
        sql.push_str(" AND issue_type = ?");
    }
    if f.category.is_some() {
        sql.push_str(" AND category LIKE ?");
    }
    if f.milestone.is_some() {
        sql.push_str(" AND milestone LIKE ?");
    }
    if f.assignee_id.is_some() {
        sql.push_str(" AND assignee_id = ?");
    }
    if let Some(g) = f.status_group.as_deref() {
        sql.push_str(&status_group_clause(g));
    }
    if let Some(m) = f.subtask_mode.as_deref() {
        match m {
            "parent-only" => sql.push_str(
                " AND (is_parent = 1 OR external_id IN \
                 (SELECT parent_external_id FROM tasks WHERE parent_external_id IS NOT NULL))",
            ),
            "hide-subtask" => sql.push_str(" AND parent_external_id IS NULL"),
            _ => {}
        }
    }
    if f.keyword.is_some() {
        sql.push_str(
            " AND (title LIKE ? OR IFNULL(external_id,'') LIKE ? OR IFNULL(description,'') LIKE ?)",
        );
    }
    if f.search.is_some() {
        sql.push_str(" AND title LIKE ?");
    }
    sql.push_str(" ORDER BY (due_date IS NULL), due_date, created_at DESC");
    let mut q = sqlx::query_as::<_, Task>(&sql);
    if let Some(v) = f.project_id {
        q = q.bind(v);
    }
    if let Some(v) = &f.source {
        q = q.bind(v);
    }
    if let Some(v) = &f.status {
        q = q.bind(v);
    }
    if let Some(v) = &f.relation {
        q = q.bind(v);
    }
    if let Some(v) = &f.issue_type {
        q = q.bind(v);
    }
    if let Some(v) = &f.category {
        q = q.bind(format!("%{}%", v));
    }
    if let Some(v) = &f.milestone {
        q = q.bind(format!("%{}%", v));
    }
    if let Some(v) = &f.assignee_id {
        q = q.bind(v);
    }
    if let Some(g) = f.status_group.as_deref() {
        for pat in status_group_binds(g) {
            q = q.bind(pat);
        }
    }
    if let Some(v) = &f.keyword {
        let like = format!("%{}%", v);
        q = q.bind(like.clone());
        q = q.bind(like.clone());
        q = q.bind(like);
    }
    if let Some(v) = &f.search {
        q = q.bind(format!("%{}%", v));
    }
    Ok(q.fetch_all(pool).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_pool;
    use crate::models::{NewTodo, TaskFilter};

    async fn pool(name: &str) -> sqlx::SqlitePool {
        let tmp =
            std::env::temp_dir().join(format!("tool_task_test_{}_{}.db", std::process::id(), name));
        std::fs::remove_file(&tmp).ok();
        init_pool(tmp).await.unwrap()
    }

    /// Dựng nhanh một SourceTaskInput "rỗng" để test override vài field bằng
    /// functional-update. Dùng chung cho Task 1 & Task 2.
    fn si(source: &str, ext: &str, pid: i64) -> SourceTaskInput {
        SourceTaskInput {
            source: source.into(),
            external_id: ext.into(),
            project_id: pid,
            title: ext.into(),
            description: None,
            url: None,
            priority: None,
            due_date: None,
            relation: "assigned".into(),
            source_status_closed: false,
            source_updated: None,
            issue_type: None, category: None, milestone: None, version: None,
            assignee_id: None, assignee_name: None, status_native: None, start_date: None,
            estimated_hours: None, actual_hours: None, parent_external_id: None,
            is_parent: false, has_attachments: false, extra_json: None,
        }
    }

    #[tokio::test]
    async fn list_tasks_returns_rich_fields() {
        let p = pool("list_rich").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        upsert_from_source(
            &p,
            &SourceTaskInput {
                issue_type: Some("Bug".into()),
                milestone: Some("Sprint 12".into()),
                status_native: Some("処理中".into()),
                estimated_hours: Some(8.0),
                is_parent: true,
                has_attachments: true,
                extra_json: Some("{\"resolution\":\"x\"}".into()),
                ..si("backlog", "PROJ-1", pid)
            },
        )
        .await
        .unwrap();
        let all = list_tasks(
            &p,
            TaskFilter { source: Some("backlog".into()), ..Default::default() },
        )
        .await
        .unwrap();
        let t = &all[0];
        assert_eq!(t.issue_type.as_deref(), Some("Bug"));
        assert_eq!(t.milestone.as_deref(), Some("Sprint 12"));
        assert_eq!(t.status_native.as_deref(), Some("処理中"));
        assert_eq!(t.estimated_hours, Some(8.0));
        assert!(t.is_parent);
        assert!(t.has_attachments);
        assert_eq!(t.extra_json.as_deref(), Some("{\"resolution\":\"x\"}"));
    }

    #[tokio::test]
    async fn list_tasks_filters_rich() {
        let p = pool("list_filters").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        // PROJ-100: Bug, 処理中, có category, là "parent" (được PROJ-101 tham chiếu)
        upsert_from_source(
            &p,
            &SourceTaskInput {
                issue_type: Some("Bug".into()),
                status_native: Some("処理中".into()),
                category: Some("Auth, Login".into()),
                milestone: Some("Sprint 12".into()),
                assignee_id: Some("7".into()),
                ..si("backlog", "PROJ-100", pid)
            },
        )
        .await
        .unwrap();
        // PROJ-101: Task, 完了 (closed), là subtask của PROJ-100
        upsert_from_source(
            &p,
            &SourceTaskInput {
                issue_type: Some("Task".into()),
                status_native: Some("完了".into()),
                parent_external_id: Some("PROJ-100".into()),
                ..si("backlog", "PROJ-101", pid)
            },
        )
        .await
        .unwrap();
        // PROJ-102: Task, Review
        upsert_from_source(
            &p,
            &SourceTaskInput {
                issue_type: Some("Task".into()),
                status_native: Some("Review".into()),
                ..si("backlog", "PROJ-102", pid)
            },
        )
        .await
        .unwrap();

        let keys = |v: &[Task]| v.iter().map(|t| t.external_id.clone().unwrap()).collect::<Vec<_>>();

        // issue_type = Bug
        let bugs = list_tasks(&p, TaskFilter { issue_type: Some("Bug".into()), ..Default::default() })
            .await
            .unwrap();
        assert_eq!(keys(&bugs), vec!["PROJ-100"]);

        // status_group = in_progress → 処理中
        let ip = list_tasks(&p, TaskFilter { status_group: Some("in_progress".into()), ..Default::default() })
            .await
            .unwrap();
        assert_eq!(keys(&ip), vec!["PROJ-100"]);

        // status_group = not_closed → loại 完了 (PROJ-101)
        let nc = list_tasks(&p, TaskFilter { status_group: Some("not_closed".into()), ..Default::default() })
            .await
            .unwrap();
        let ncs = keys(&nc);
        assert!(ncs.contains(&"PROJ-100".to_string()));
        assert!(ncs.contains(&"PROJ-102".to_string()));
        assert!(!ncs.contains(&"PROJ-101".to_string()));

        // subtask hide-subtask → loại PROJ-101 (có parent)
        let hs = list_tasks(&p, TaskFilter { subtask_mode: Some("hide-subtask".into()), ..Default::default() })
            .await
            .unwrap();
        assert!(hs.iter().all(|t| t.external_id.as_deref() != Some("PROJ-101")));

        // subtask parent-only → chỉ PROJ-100 (được tham chiếu làm cha)
        let po = list_tasks(&p, TaskFilter { subtask_mode: Some("parent-only".into()), ..Default::default() })
            .await
            .unwrap();
        assert_eq!(keys(&po), vec!["PROJ-100"]);

        // category chứa "Login"
        let cat = list_tasks(&p, TaskFilter { category: Some("Login".into()), ..Default::default() })
            .await
            .unwrap();
        assert_eq!(keys(&cat), vec!["PROJ-100"]);

        // keyword khớp external_id
        let kw = list_tasks(&p, TaskFilter { keyword: Some("PROJ-102".into()), ..Default::default() })
            .await
            .unwrap();
        assert_eq!(keys(&kw), vec!["PROJ-102"]);
    }

    #[tokio::test]
    async fn create_and_toggle_done() {
        let p = pool("toggle").await;
        let id = create_todo(
            &p,
            NewTodo {
                title: "Gọi khách".into(),
                description: None,
                project_id: None,
                priority: Some("high".into()),
                due_date: None,
            },
        )
        .await
        .unwrap();
        let open = list_tasks(
            &p,
            TaskFilter {
                status: Some("open".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(open.len(), 1);
        set_status(&p, id, "done").await.unwrap();
        let done = list_tasks(
            &p,
            TaskFilter {
                status: Some("done".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(done.len(), 1);
        assert!(done[0].completed_at.is_some());
    }

    #[tokio::test]
    async fn filter_by_project() {
        let p = pool("filter").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "X", "X", None)
            .await
            .unwrap();
        create_todo(
            &p,
            NewTodo {
                title: "a".into(),
                description: None,
                project_id: Some(pid),
                priority: None,
                due_date: None,
            },
        )
        .await
        .unwrap();
        create_todo(
            &p,
            NewTodo {
                title: "b".into(),
                description: None,
                project_id: None,
                priority: None,
                due_date: None,
            },
        )
        .await
        .unwrap();
        let f = list_tasks(
            &p,
            TaskFilter {
                project_id: Some(pid),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].title, "a");
    }

    #[tokio::test]
    async fn upsert_keeps_user_done() {
        let p = pool("upsert_keeps_done").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        // lần 1: task mới từ nguồn
        let n = SourceTaskInput {
            source: "backlog".into(),
            external_id: "PROJ-1".into(),
            project_id: pid,
            title: "Fix".into(),
            description: None,
            url: None,
            priority: Some("high".into()),
            due_date: None,
            relation: "assigned".into(),
            source_status_closed: false,
            source_updated: None,
            issue_type: None, category: None, milestone: None, version: None,
            assignee_id: None, assignee_name: None, status_native: None, start_date: None,
            estimated_hours: None, actual_hours: None, parent_external_id: None,
            is_parent: false, has_attachments: false, extra_json: None,
        };
        upsert_from_source(&p, &n).await.unwrap();
        // người dùng đánh dấu done
        let t = list_tasks(
            &p,
            TaskFilter {
                source: Some("backlog".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        set_status(&p, t[0].id, "done").await.unwrap();
        // lần 2: nguồn vẫn báo open → KHÔNG được ghi đè done
        upsert_from_source(&p, &n).await.unwrap();
        let t2 = list_tasks(
            &p,
            TaskFilter {
                source: Some("backlog".into()),
                status: Some("done".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(t2.len(), 1, "task done phải giữ nguyên, không sống lại");
    }

    #[tokio::test]
    async fn get_task_and_set_title() {
        let p = pool("get_set_title").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        upsert_from_source(
            &p,
            &SourceTaskInput {
                source: "backlog".into(),
                external_id: "PROJ-1".into(),
                project_id: pid,
                title: "orig".into(),
                description: None,
                url: None,
                priority: None,
                due_date: None,
                relation: "assigned".into(),
                source_status_closed: false,
                source_updated: None,
                issue_type: None, category: None, milestone: None, version: None,
                assignee_id: None, assignee_name: None, status_native: None, start_date: None,
                estimated_hours: None, actual_hours: None, parent_external_id: None,
                is_parent: false, has_attachments: false, extra_json: None,
            },
        )
        .await
        .unwrap();
        let all = list_tasks(&p, TaskFilter { source: Some("backlog".into()), ..Default::default() })
            .await
            .unwrap();
        let id = all[0].id;
        let got = get_task(&p, id).await.unwrap().unwrap();
        assert_eq!(got.external_id.as_deref(), Some("PROJ-1"));
        set_title(&p, id, "orig / dịch").await.unwrap();
        assert_eq!(get_task(&p, id).await.unwrap().unwrap().title, "orig / dịch");
        assert!(get_task(&p, 999_999).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn upsert_writes_rich_fields() {
        let p = pool("rich_fields").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        let input = SourceTaskInput {
            source: "backlog".into(),
            external_id: "PROJ-9".into(),
            project_id: pid,
            title: "Fix".into(),
            description: None,
            url: None,
            priority: Some("high".into()),
            due_date: None,
            relation: "assigned".into(),
            source_status_closed: false,
            source_updated: None,
            issue_type: Some("Bug".into()),
            category: Some("Auth".into()),
            milestone: Some("Sprint 12".into()),
            version: Some("Ver2".into()),
            assignee_id: Some("7".into()),
            assignee_name: Some("田中".into()),
            status_native: Some("処理中".into()),
            start_date: Some("2026-07-14".into()),
            estimated_hours: Some(8.0),
            actual_hours: Some(5.0),
            parent_external_id: None,
            is_parent: true,
            has_attachments: true,
            extra_json: Some("{\"resolution\":\"—\"}".into()),
        };
        upsert_from_source(&p, &input).await.unwrap();
        let row: (Option<String>, Option<String>, Option<String>, Option<f64>, i64, i64, Option<String>) =
            sqlx::query_as(
                "SELECT status_native, issue_type, milestone, estimated_hours, is_parent, has_attachments, extra_json \
                 FROM tasks WHERE external_id='PROJ-9'",
            )
            .fetch_one(&p)
            .await
            .unwrap();
        assert_eq!(row.0.as_deref(), Some("処理中"));
        assert_eq!(row.1.as_deref(), Some("Bug"));
        assert_eq!(row.2.as_deref(), Some("Sprint 12"));
        assert_eq!(row.3, Some(8.0));
        assert_eq!(row.4, 1);
        assert_eq!(row.5, 1);
        assert_eq!(row.6.as_deref(), Some("{\"resolution\":\"—\"}"));
    }

    #[tokio::test]
    async fn archive_missing_only_archives_absent_open() {
        let p = pool("archive_missing").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        for k in ["PROJ-1", "PROJ-2", "PROJ-3"] {
            upsert_from_source(
                &p,
                &SourceTaskInput {
                    source: "backlog".into(),
                    external_id: k.into(),
                    project_id: pid,
                    title: k.into(),
                    description: None,
                    url: None,
                    priority: None,
                    due_date: None,
                    relation: "assigned".into(),
                    source_status_closed: false,
                    source_updated: None,
                    issue_type: None, category: None, milestone: None, version: None,
                    assignee_id: None, assignee_name: None, status_native: None, start_date: None,
                    estimated_hours: None, actual_hours: None, parent_external_id: None,
                    is_parent: false, has_attachments: false, extra_json: None,
                },
            )
            .await
            .unwrap();
        }
        // người dùng done PROJ-2
        let all = list_tasks(
            &p,
            TaskFilter {
                source: Some("backlog".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let id2 = all
            .iter()
            .find(|t| t.external_id.as_deref() == Some("PROJ-2"))
            .unwrap()
            .id;
        set_status(&p, id2, "done").await.unwrap();
        // fetch mới chỉ còn PROJ-1 → PROJ-3 biến mất, PROJ-2 done phải giữ
        archive_missing(&p, "backlog", &["PROJ-1".to_string()])
            .await
            .unwrap();
        let open = list_tasks(
            &p,
            TaskFilter {
                source: Some("backlog".into()),
                status: Some("open".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(
            open.iter()
                .map(|t| t.external_id.clone().unwrap())
                .collect::<Vec<_>>(),
            vec!["PROJ-1"]
        );
        let archived = list_tasks(
            &p,
            TaskFilter {
                source: Some("backlog".into()),
                status: Some("archived".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(archived.len(), 1); // chỉ PROJ-3
        let done = list_tasks(
            &p,
            TaskFilter {
                source: Some("backlog".into()),
                status: Some("done".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(done.len(), 1); // PROJ-2 vẫn done, KHÔNG bị archive
    }

    #[tokio::test]
    async fn upsert_updates_rich_fields_on_conflict() {
        // Regression cho nhánh ON CONFLICT ... DO UPDATE: upsert lần 2 cùng
        // external_id phải cập nhật (ghi đè) các trường "giàu" bằng giá trị mới,
        // bắt lỗi gán nhầm cột trong danh sách SET.
        let p = pool("upsert_update_rich").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        // Lần 1: INSERT với bộ giá trị "cũ" (điền ĐỦ 14 field giàu).
        let first = SourceTaskInput {
            source: "backlog".into(),
            external_id: "PROJ-U1".into(),
            project_id: pid,
            title: "Fix".into(),
            description: None,
            url: None,
            priority: Some("high".into()),
            due_date: None,
            relation: "assigned".into(),
            source_status_closed: false,
            source_updated: None,
            issue_type: Some("Bug".into()),
            category: Some("Auth".into()),
            milestone: Some("Sprint 11".into()),
            version: Some("Ver1".into()),
            assignee_id: Some("7".into()),
            assignee_name: Some("田中".into()),
            status_native: Some("Open".into()),
            start_date: Some("2026-07-10".into()),
            estimated_hours: Some(3.0),
            actual_hours: Some(1.0),
            parent_external_id: None,
            is_parent: false,
            has_attachments: false,
            extra_json: Some("{\"resolution\":\"—\"}".into()),
        };
        upsert_from_source(&p, &first).await.unwrap();

        // Lần 2: UPDATE với giá trị KHÁC cho vài trường then chốt.
        let second = SourceTaskInput {
            milestone: Some("Sprint 12".into()),
            status_native: Some("処理中".into()),
            estimated_hours: Some(9.0),
            ..first
        };
        upsert_from_source(&p, &second).await.unwrap();

        // Không được tạo bản ghi trùng — vẫn đúng 1 dòng cho external_id này.
        let count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM tasks WHERE external_id='PROJ-U1'")
                .fetch_one(&p)
                .await
                .unwrap();
        assert_eq!(count.0, 1, "upsert lần 2 phải UPDATE, không INSERT thêm");

        // Giá trị lần 2 phải THẮNG.
        let row: (Option<String>, Option<String>, Option<f64>) = sqlx::query_as(
            "SELECT milestone, status_native, estimated_hours FROM tasks WHERE external_id='PROJ-U1'",
        )
        .fetch_one(&p)
        .await
        .unwrap();
        assert_eq!(row.0.as_deref(), Some("Sprint 12"));
        assert_eq!(row.1.as_deref(), Some("処理中"));
        assert_eq!(row.2, Some(9.0));
    }

    #[tokio::test]
    async fn upsert_conflict_keeps_done_but_refreshes_status_native() {
        // Bảo toàn invariant: người dùng đặt 'done' là bất khả xâm phạm, NHƯNG
        // nhánh UPDATE vẫn phải refresh trường giàu (status_native) từ nguồn.
        let p = pool("upsert_done_refresh_native").await;
        let pid = crate::repository::projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        let first = SourceTaskInput {
            source: "backlog".into(),
            external_id: "PROJ-U1".into(),
            project_id: pid,
            title: "Fix".into(),
            description: None,
            url: None,
            priority: Some("high".into()),
            due_date: None,
            relation: "assigned".into(),
            source_status_closed: false,
            source_updated: None,
            issue_type: Some("Bug".into()),
            category: Some("Auth".into()),
            milestone: Some("Sprint 11".into()),
            version: Some("Ver1".into()),
            assignee_id: Some("7".into()),
            assignee_name: Some("田中".into()),
            status_native: Some("Open".into()),
            start_date: Some("2026-07-10".into()),
            estimated_hours: Some(3.0),
            actual_hours: Some(1.0),
            parent_external_id: None,
            is_parent: false,
            has_attachments: false,
            extra_json: Some("{\"resolution\":\"—\"}".into()),
        };
        upsert_from_source(&p, &first).await.unwrap();

        // Người dùng đánh dấu done.
        let t = list_tasks(
            &p,
            TaskFilter {
                source: Some("backlog".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let id = t[0].id;
        set_status(&p, id, "done").await.unwrap();

        // Lần 2: nguồn vẫn open nhưng status_native đã đổi.
        let second = SourceTaskInput {
            status_native: Some("処理中".into()),
            ..first
        };
        upsert_from_source(&p, &second).await.unwrap();

        // status người dùng ('done') giữ nguyên; status_native được refresh.
        let row: (String, Option<String>) =
            sqlx::query_as("SELECT status, status_native FROM tasks WHERE external_id='PROJ-U1'")
                .fetch_one(&p)
                .await
                .unwrap();
        assert_eq!(row.0, "done", "done bất khả xâm phạm");
        assert_eq!(
            row.1.as_deref(),
            Some("処理中"),
            "status_native phải refresh dù task đang done"
        );
    }
}
