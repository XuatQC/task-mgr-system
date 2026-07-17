use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::path::PathBuf;
use std::str::FromStr;

pub async fn init_pool(db_path: PathBuf) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let url = format!("sqlite://{}", db_path.to_string_lossy());
    let opts = SqliteConnectOptions::from_str(&url)?.create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opts)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn migrations_run_on_fresh_db() {
        let tmp = std::env::temp_dir().join("tool_test_migrate.db");
        std::fs::remove_file(&tmp).ok();
        let pool = init_pool(tmp.clone()).await.unwrap();
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tasks")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(row.0, 0);
        std::fs::remove_file(&tmp).ok();
    }

    #[tokio::test]
    async fn migration_0002_them_cot_giau() {
        let tmp = std::env::temp_dir().join("tool_test_migrate_rich.db");
        std::fs::remove_file(&tmp).ok();
        let pool = init_pool(tmp.clone()).await.unwrap();
        // Truy vấn các cột mới; nếu migration chưa chạy sẽ lỗi "no such column".
        let row: (Option<String>, Option<String>, Option<f64>, i64, i64) = sqlx::query_as(
            "SELECT status_native, issue_type, estimated_hours, is_parent, has_attachments \
             FROM tasks LIMIT 1",
        )
        .fetch_optional(&pool)
        .await
        .unwrap()
        .unwrap_or((None, None, None, 0, 0));
        assert_eq!(row, (None, None, None, 0, 0));
        std::fs::remove_file(&tmp).ok();
    }
}
