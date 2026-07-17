pub mod scheduler;

use crate::connectors::normalized::{NormalizedTask, Relation, SourceStatus};
use crate::connectors::SourceConnector;
use crate::crypto::CredentialStore;
use crate::error::{AppError, AppResult};
use crate::repository::source_configs;
use crate::repository::tasks::SourceTaskInput;
use crate::repository::{projects, tasks};
use sqlx::SqlitePool;

/// Đồng bộ một nguồn. Trả về số task fetch được.
///
/// Chốt an toàn: nếu `fetch_tasks()` trả `Err` thì trả `Err` NGAY, KHÔNG chạy
/// archive — giữ nguyên task cũ để tránh archive nhầm khi nguồn tạm lỗi.
pub async fn sync_source(
    pool: &SqlitePool,
    source: &str,
    conn: &dyn SourceConnector,
) -> AppResult<usize> {
    // Best-effort: ghi mọi project user thuộc về (kể cả project chưa có task nào
    // được giao/theo dõi) để chúng vẫn hiện ở sidebar. Lỗi ở đây KHÔNG chặn sync
    // task và KHÔNG kích hoạt archive — chỉ bỏ qua.
    match conn.fetch_projects().await {
        Ok(projs) => {
            for p in &projs {
                projects::upsert_project(pool, source, &p.key, &p.name, None).await?;
            }
        }
        Err(e) => eprintln!("[{source}] fetch_projects lỗi (bỏ qua): {e}"),
    }

    let fetched: Vec<NormalizedTask> = conn.fetch_tasks().await?; // lỗi → dừng, không archive

    let mut present = Vec::with_capacity(fetched.len());
    for nt in &fetched {
        // resolve project_id (upsert project theo source)
        let pid = projects::upsert_project(pool, source, &nt.project_key, &nt.project_name, None)
            .await?;
        let input = SourceTaskInput {
            source: source.to_string(),
            external_id: nt.external_id.clone(),
            project_id: pid,
            title: nt.title.clone(),
            description: nt.description.clone(),
            url: nt.url.clone(),
            priority: nt.priority.clone(),
            due_date: nt.due_date.clone(),
            relation: match nt.relation {
                Relation::Assigned => "assigned",
                Relation::Watching => "watching",
            }
            .to_string(),
            source_status_closed: nt.source_status == SourceStatus::Closed,
            source_updated: nt.source_updated.clone(),
            // Bắc cầu trường "giàu" từ NormalizedTask sang SourceTaskInput.
            issue_type: nt.issue_type.clone(),
            category: nt.category.clone(),
            milestone: nt.milestone.clone(),
            version: nt.version.clone(),
            assignee_id: nt.assignee_id.clone(),
            assignee_name: nt.assignee_name.clone(),
            status_native: nt.status_native.clone(),
            start_date: nt.start_date.clone(),
            estimated_hours: nt.estimated_hours,
            actual_hours: nt.actual_hours,
            parent_external_id: nt.parent_external_id.clone(),
            is_parent: nt.is_parent,
            has_attachments: nt.has_attachments,
            extra_json: nt.extra_json.clone(),
        };
        tasks::upsert_from_source(pool, &input).await?;
        present.push(nt.external_id.clone());
    }
    // Chỉ tới đây (fetch thành công) mới diff-archive.
    tasks::archive_missing(pool, source, &present).await?;
    Ok(fetched.len())
}

/// Dựng connector từ (source, config_json, secret_đã_giải_mã). Cho phép test
/// inject connector giả để kiểm tra error-isolation mà không cần mạng thật.
pub type ConnectorFactory<'a> =
    dyn Fn(&str, &str, &[u8]) -> AppResult<Box<dyn SourceConnector>> + Send + Sync + 'a;

/// Bản chạy thật: đồng bộ mọi nguồn đang bật bằng `build_connector`.
pub async fn sync_all(pool: &SqlitePool, store: &CredentialStore) -> AppResult<()> {
    sync_all_with(pool, store, &|s, c, sec| {
        crate::connectors::build_connector(s, c, sec)
    })
    .await
}

/// Lõi có inject factory. Lỗi 1 nguồn KHÔNG chặn nguồn khác; ghi `last_error`
/// (hoặc xóa nó + cập nhật `last_synced_at` khi thành công).
pub async fn sync_all_with(
    pool: &SqlitePool,
    store: &CredentialStore,
    factory: &ConnectorFactory<'_>,
) -> AppResult<()> {
    let enabled = source_configs::list_enabled(pool).await?;
    for (source, _cfg) in enabled {
        sync_and_record(pool, &source, store, factory).await;
    }
    Ok(())
}

/// Sync one source and record its status. Errors are ISOLATED: written to
/// `last_error` and swallowed (never propagated) so one source can't block others.
async fn sync_and_record(
    pool: &SqlitePool,
    source: &str,
    store: &CredentialStore,
    factory: &ConnectorFactory<'_>,
) {
    match sync_one_source(pool, source, store, factory).await {
        Ok(_) => {
            source_configs::set_last_error(pool, source, None).await.ok();
            source_configs::set_last_synced(pool, source, &tasks::now())
                .await
                .ok();
        }
        Err(e) => {
            source_configs::set_last_error(pool, source, Some(&e.to_string()))
                .await
                .ok();
        }
    }
}

/// Sync a single enabled source by id using the real connector factory, recording
/// its status. Errors are isolated (recorded, not propagated). Used by the
/// per-source scheduler.
pub async fn sync_source_by_id(pool: &SqlitePool, source: &str, store: &CredentialStore) {
    sync_and_record(pool, source, store, &|s, c, sec| {
        crate::connectors::build_connector(s, c, sec)
    })
    .await
}

async fn sync_one_source(
    pool: &SqlitePool,
    source: &str,
    store: &CredentialStore,
    factory: &ConnectorFactory<'_>,
) -> AppResult<()> {
    let (cfg, secret) = source_configs::read_config(pool, source, store)
        .await?
        .ok_or(AppError::NotFound)?;
    let secret = secret.ok_or(AppError::Invalid("no secret".into()))?;
    // Google: làm mới access_token trước khi dựng connector.
    let secret = maybe_refresh_google(pool, source, &cfg, secret, store).await?;
    let conn = factory(source, &cfg, &secret)?;
    sync_source(pool, source, conn.as_ref()).await.map(|_| ())
}

/// Refresh a Google access token before building its connector. No-op for other
/// sources. Persists the merged secret so subsequent syncs keep a valid token.
async fn maybe_refresh_google(
    pool: &SqlitePool,
    source: &str,
    cfg: &str,
    secret: Vec<u8>,
    store: &CredentialStore,
) -> AppResult<Vec<u8>> {
    maybe_refresh_google_with_base(
        pool,
        source,
        cfg,
        secret,
        store,
        "https://oauth2.googleapis.com".to_string(),
    )
    .await
}

async fn maybe_refresh_google_with_base(
    pool: &SqlitePool,
    source: &str,
    cfg: &str,
    secret: Vec<u8>,
    store: &CredentialStore,
    token_base: String,
) -> AppResult<Vec<u8>> {
    if source != "google" {
        return Ok(secret);
    }
    let tok: serde_json::Value =
        serde_json::from_slice(&secret).map_err(|e| AppError::Invalid(e.to_string()))?;
    let cfgv: serde_json::Value = serde_json::from_str(cfg).unwrap_or_default();
    let client_id = cfgv["client_id"].as_str().unwrap_or("").to_string();
    let client_secret = tok["client_secret"].as_str().unwrap_or("").to_string();
    let refresh = tok["refresh_token"].as_str().unwrap_or("").to_string();

    let oauth = crate::connectors::google_oauth::GoogleOAuth::with_token_base(
        client_id,
        client_secret.clone(),
        token_base,
    );
    // Lỗi refresh → Err → chỉ google báo lỗi, nguồn khác vẫn chạy.
    let newtok = oauth.refresh(&refresh).await?;

    // GHI LẠI ĐỦ 3 FIELD — đặc biệt giữ client_secret, nếu không lần refresh sau
    // sẽ đọc rỗng và hỏng.
    let merged = serde_json::json!({
        "access_token": newtok.access_token,
        "refresh_token": newtok.refresh_token.unwrap_or(refresh),
        "client_secret": client_secret,
    });
    let bytes = serde_json::to_vec(&merged).unwrap();
    source_configs::update_secret(pool, "google", &bytes, store).await?;
    Ok(bytes)
}

#[cfg(test)]
mod test_helpers {
    use crate::connectors::normalized::{
        NormalizedProject, NormalizedTask, Relation, SourceStatus,
    };
    use crate::connectors::SourceConnector;
    use crate::error::{AppError, AppResult};
    use async_trait::async_trait;

    pub fn fake_task(_source: &str, project_key: &str, ext: &str) -> NormalizedTask {
        NormalizedTask {
            external_id: ext.into(),
            project_key: project_key.into(),
            project_name: project_key.into(),
            title: format!("Task {ext}"),
            description: None,
            url: None,
            priority: None,
            due_date: None,
            relation: Relation::Assigned,
            source_status: SourceStatus::Open,
            source_updated: None,
            issue_type: None, category: None, milestone: None, version: None,
            assignee_id: None, assignee_name: None, status_native: None, start_date: None,
            estimated_hours: None, actual_hours: None, parent_external_id: None,
            is_parent: false, has_attachments: false, extra_json: None,
        }
    }

    /// Như `fake_task` nhưng có sẵn vài trường giàu để kiểm tra đường ống lưu.
    pub fn fake_rich_task(source: &str, project_key: &str, ext: &str) -> NormalizedTask {
        NormalizedTask {
            issue_type: Some("Bug".into()),
            status_native: Some("処理中".into()),
            estimated_hours: Some(8.0),
            ..fake_task(source, project_key, ext)
        }
    }

    pub struct FakeConnector {
        ok: Option<Vec<NormalizedTask>>,
        projects: Vec<NormalizedProject>,
    }
    impl FakeConnector {
        pub fn ok(v: Vec<NormalizedTask>) -> Self {
            Self {
                ok: Some(v),
                projects: vec![],
            }
        }
        pub fn err() -> Self {
            Self {
                ok: None,
                projects: vec![],
            }
        }
        /// Attach member projects returned by `fetch_projects`.
        pub fn with_projects(mut self, projects: Vec<NormalizedProject>) -> Self {
            self.projects = projects;
            self
        }
    }
    #[async_trait]
    impl SourceConnector for FakeConnector {
        fn source_id(&self) -> &'static str {
            "fake"
        }
        async fn validate(&self) -> AppResult<()> {
            Ok(())
        }
        async fn fetch_tasks(&self) -> AppResult<Vec<NormalizedTask>> {
            match &self.ok {
                Some(v) => Ok(v.clone()),
                None => Err(AppError::Network("fake fetch failed".into())),
            }
        }
        async fn fetch_projects(&self) -> AppResult<Vec<NormalizedProject>> {
            Ok(self.projects.clone())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_helpers::{fake_task, FakeConnector};
    use super::*;
    use crate::db::init_pool;
    use crate::models::TaskFilter;
    use crate::repository::tasks::list_tasks;

    async fn pool(name: &str) -> SqlitePool {
        let tmp =
            std::env::temp_dir().join(format!("tool_sync_test_{}_{}.db", std::process::id(), name));
        std::fs::remove_file(&tmp).ok();
        init_pool(tmp).await.unwrap()
    }

    fn seed_input(ext: &str, pid: i64) -> SourceTaskInput {
        SourceTaskInput {
            source: "backlog".into(),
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
    async fn sync_success_upserts_and_archives() {
        let p = pool("success").await;
        // seed 1 task cũ 'open' external "OLD-1"
        let pid = projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        tasks::upsert_from_source(&p, &seed_input("OLD-1", pid))
            .await
            .unwrap();
        // connector trả về NEW-1 (không có OLD-1) — project_key "PROJ"
        let conn = FakeConnector::ok(vec![fake_task("backlog", "PROJ", "NEW-1")]);
        let n = sync_source(&p, "backlog", &conn).await.unwrap();
        assert!(n >= 1);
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
            vec!["NEW-1"]
        );
        // OLD-1 bị archive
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
        assert_eq!(
            archived
                .iter()
                .map(|t| t.external_id.clone().unwrap())
                .collect::<Vec<_>>(),
            vec!["OLD-1"]
        );
    }

    #[tokio::test]
    async fn sync_persists_rich_fields() {
        use super::test_helpers::fake_rich_task;
        let p = pool("rich_sync").await;
        let conn = FakeConnector::ok(vec![fake_rich_task("backlog", "PROJ", "PROJ-7")]);
        sync_source(&p, "backlog", &conn).await.unwrap();
        let row: (Option<String>, Option<String>, Option<f64>) = sqlx::query_as(
            "SELECT status_native, issue_type, estimated_hours FROM tasks WHERE external_id='PROJ-7'",
        )
        .fetch_one(&p)
        .await
        .unwrap();
        assert_eq!(row.0.as_deref(), Some("処理中"));
        assert_eq!(row.1.as_deref(), Some("Bug"));
        assert_eq!(row.2, Some(8.0));
    }

    #[tokio::test]
    async fn sync_upserts_member_projects_without_tasks() {
        use crate::connectors::normalized::NormalizedProject;
        let p = pool("member_projects").await;
        // Nguồn trả 1 task ở project "HAS" + 2 project thành viên, trong đó "EMPTY"
        // không có task nào.
        let conn = FakeConnector::ok(vec![fake_task("backlog", "HAS", "T-1")]).with_projects(vec![
            NormalizedProject {
                key: "HAS".into(),
                name: "Has Tasks".into(),
            },
            NormalizedProject {
                key: "EMPTY".into(),
                name: "No Tasks".into(),
            },
        ]);
        sync_source(&p, "backlog", &conn).await.unwrap();
        let all = projects::list_projects(&p).await.unwrap();
        let keys: Vec<String> = all.iter().map(|pr| pr.external_key.clone()).collect();
        assert!(keys.contains(&"HAS".to_string()));
        assert!(
            keys.contains(&"EMPTY".to_string()),
            "project thành viên không có task vẫn phải được tạo"
        );
    }

    #[tokio::test]
    async fn sync_error_does_not_archive() {
        let p = pool("error_no_archive").await;
        let pid = projects::upsert_project(&p, "backlog", "PROJ", "Project", None)
            .await
            .unwrap();
        tasks::upsert_from_source(&p, &seed_input("KEEP-1", pid))
            .await
            .unwrap();
        let conn = FakeConnector::err(); // fetch_tasks trả Err
        let res = sync_source(&p, "backlog", &conn).await;
        assert!(res.is_err());
        // KEEP-1 vẫn 'open' — KHÔNG bị archive khi fetch lỗi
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
        assert_eq!(open.len(), 1);
    }

    #[tokio::test]
    async fn sync_all_isolates_source_errors() {
        let p = pool("all_isolate").await;
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("pw", &salt).unwrap();
        // bật 2 nguồn "a" và "b" với secret giả
        for s in ["a", "b"] {
            source_configs::save_config(&p, s, true, "{}", Some(b"x"), &store)
                .await
                .unwrap();
        }
        // factory: "a" trả connector Err, "b" trả connector Ok với 1 task project "PB"
        let factory = move |source: &str, _c: &str, _sec: &[u8]| -> AppResult<Box<dyn SourceConnector>> {
            if source == "a" {
                Ok(Box::new(FakeConnector::err()))
            } else {
                Ok(Box::new(FakeConnector::ok(vec![fake_task("b", "PB", "B-1")])))
            }
        };
        sync_all_with(&p, &store, &factory).await.unwrap(); // tổng KHÔNG Err
        let st = source_configs::list_status(&p).await.unwrap();
        let a = st.iter().find(|(s, _, _)| s == "a").unwrap();
        let b = st.iter().find(|(s, _, _)| s == "b").unwrap();
        assert!(a.2.is_some(), "nguồn a phải có last_error");
        assert!(b.2.is_none(), "nguồn b không lỗi");
        let bt = list_tasks(
            &p,
            TaskFilter {
                source: Some("b".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(bt.len(), 1);
    }

    #[tokio::test]
    async fn refresh_preserves_client_secret_and_updates_access() {
        let p = pool("refresh_google").await;
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("pw", &salt).unwrap();
        // seed google config + secret {access_token:"old", refresh_token:"R", client_secret:"CS"}
        let secret0 =
            serde_json::json!({"access_token":"old","refresh_token":"R","client_secret":"CS"});
        source_configs::save_config(
            &p,
            "google",
            true,
            "{\"client_id\":\"CID\",\"calendar_lookahead_days\":14}",
            Some(serde_json::to_vec(&secret0).unwrap().as_slice()),
            &store,
        )
        .await
        .unwrap();
        // mock token endpoint trả access_token mới, không trả refresh_token
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .and(wiremock::matchers::path("/token"))
            .respond_with(
                wiremock::ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"access_token":"NEW","expires_in":3600})),
            )
            .mount(&server)
            .await;
        let bytes = maybe_refresh_google_with_base(
            &p,
            "google",
            "{\"client_id\":\"CID\",\"calendar_lookahead_days\":14}",
            serde_json::to_vec(&secret0).unwrap(),
            &store,
            server.uri(),
        )
        .await
        .unwrap();
        let merged: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(merged["access_token"], "NEW");
        assert_eq!(merged["refresh_token"], "R"); // giữ refresh cũ
        assert_eq!(merged["client_secret"], "CS"); // KHÔNG mất client_secret
                                                    // đọc lại từ DB cũng phải khớp
        let (_c, s) = source_configs::read_config(&p, "google", &store)
            .await
            .unwrap()
            .unwrap();
        let stored: serde_json::Value = serde_json::from_slice(&s.unwrap()).unwrap();
        assert_eq!(stored["client_secret"], "CS");
        assert_eq!(stored["access_token"], "NEW");
    }
}
