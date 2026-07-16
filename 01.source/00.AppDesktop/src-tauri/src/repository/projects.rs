use crate::error::AppResult;
use crate::models::Project;
use sqlx::SqlitePool;

pub async fn upsert_project(
    pool: &SqlitePool,
    source: &str,
    key: &str,
    name: &str,
    color: Option<&str>,
) -> AppResult<i64> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO projects(source, external_key, name, color) VALUES(?,?,?,?)
         ON CONFLICT(source, external_key) DO UPDATE SET name=excluded.name, color=COALESCE(excluded.color, projects.color)
         RETURNING id")
        .bind(source).bind(key).bind(name).bind(color)
        .fetch_one(pool).await?;
    Ok(row.0)
}

pub async fn list_projects(pool: &SqlitePool) -> AppResult<Vec<Project>> {
    Ok(
        sqlx::query_as::<_, Project>("SELECT * FROM projects ORDER BY source, name")
            .fetch_all(pool)
            .await?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_pool;
    #[tokio::test]
    async fn upsert_project_idempotent() {
        let tmp = std::env::temp_dir().join(format!("tool_proj_test_{}.db", std::process::id()));
        std::fs::remove_file(&tmp).ok();
        let pool = init_pool(tmp.clone()).await.unwrap();
        let id1 = upsert_project(&pool, "backlog", "PROJ-A", "Project A", Some("#3b82f6"))
            .await
            .unwrap();
        let id2 = upsert_project(&pool, "backlog", "PROJ-A", "Project A renamed", None)
            .await
            .unwrap();
        assert_eq!(id1, id2);
        let all = list_projects(&pool).await.unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, "Project A renamed");
        std::fs::remove_file(&tmp).ok();
    }
}
