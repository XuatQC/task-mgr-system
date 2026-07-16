use crate::error::AppResult;
use serde::Serialize;
use sqlx::SqlitePool;
use std::path::Path;

pub async fn get_meta(pool: &SqlitePool, key: &str) -> AppResult<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value FROM app_meta WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| r.0))
}

pub async fn set_meta(pool: &SqlitePool, key: &str, value: &str) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO app_meta(key,value) VALUES(?,?) \
         ON CONFLICT(key) DO UPDATE SET value=excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AppSettings {
    pub theme: String,
    pub timezone: String,
    pub language: String,
    pub poll_minutes: u64,
    pub tray_enabled: bool,
    pub ai_model: String,
    pub translate_target_lang: String,
}

pub async fn set_setting(pool: &SqlitePool, key: &str, value: &str) -> AppResult<()> {
    set_meta(pool, key, value).await
}

pub async fn get_settings(pool: &SqlitePool) -> AppResult<AppSettings> {
    let theme = get_meta(pool, "theme").await?.unwrap_or_else(|| "system".into());
    let timezone = get_meta(pool, "timezone").await?.unwrap_or_else(|| "Asia/Tokyo".into());
    let language = get_meta(pool, "language").await?.unwrap_or_else(|| "ja".into());
    let poll_minutes = get_meta(pool, "poll_minutes")
        .await?
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(15);
    let tray_enabled = get_meta(pool, "tray_enabled")
        .await?
        .map(|v| v != "false")
        .unwrap_or(true);
    let ai_model = get_meta(pool, "ai_model").await?.unwrap_or_default();
    let translate_target_lang = get_meta(pool, "translate_target_lang")
        .await?
        .unwrap_or_else(|| "vi".into());
    Ok(AppSettings { theme, timezone, language, poll_minutes, tray_enabled, ai_model, translate_target_lang })
}

/// Xoá "cache": các task `archived` (không phải done/manual) cũ hơn `days` ngày.
/// KHÔNG bao giờ đụng tới open/done/manual. Trả về số dòng đã xoá.
pub async fn clear_cache(pool: &SqlitePool, days: i64) -> AppResult<u64> {
    let cutoff = (chrono::Utc::now() - chrono::Duration::days(days)).to_rfc3339();
    let res = sqlx::query(
        "DELETE FROM tasks \
         WHERE status = 'archived' AND relation != 'manual' AND updated_at < ?",
    )
    .bind(cutoff)
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

#[derive(Debug, Serialize)]
pub struct DbInfo {
    pub path: String,
    pub size_bytes: u64,
}

/// Đường dẫn + kích thước file DB hiện tại (để hiển thị ở UI).
pub async fn db_info(_pool: &SqlitePool, db_path: &Path) -> AppResult<DbInfo> {
    let size_bytes = std::fs::metadata(db_path).map(|m| m.len()).unwrap_or(0);
    Ok(DbInfo { path: db_path.to_string_lossy().into_owned(), size_bytes })
}

/// Copy file DB ra `dst` (backup thủ công). Pure file copy.
pub async fn backup_file(src: &Path, dst: &Path) -> AppResult<()> {
    std::fs::copy(src, dst)
        .map_err(|e| crate::error::AppError::Invalid(format!("backup failed: {e}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn pool(name: &str) -> sqlx::SqlitePool {
        let tmp = std::env::temp_dir()
            .join(format!("tool_settings_test_{}_{}.db", std::process::id(), name));
        std::fs::remove_file(&tmp).ok();
        crate::db::init_pool(tmp).await.unwrap()
    }

    #[tokio::test]
    async fn set_meta_ghi_va_get_meta_doc_lai() {
        // set_meta ghi giá trị, get_meta đọc lại đúng giá trị đó
        let pool = pool("get_set").await;
        assert_eq!(get_meta(&pool, "theme").await.unwrap(), None);
        set_meta(&pool, "theme", "dark").await.unwrap();
        assert_eq!(get_meta(&pool, "theme").await.unwrap(), Some("dark".into()));
    }

    #[tokio::test]
    async fn set_meta_upsert_ghi_de_gia_tri_cu() {
        // gọi set_meta hai lần trên cùng key -> giá trị mới ghi đè, không lỗi UNIQUE
        let pool = pool("upsert").await;
        set_meta(&pool, "language", "ja").await.unwrap();
        set_meta(&pool, "language", "vi").await.unwrap();
        assert_eq!(get_meta(&pool, "language").await.unwrap(), Some("vi".into()));
    }

    #[tokio::test]
    async fn get_settings_tra_ve_mac_dinh_khi_trong() {
        // DB trống -> trả về defaults: system / Asia/Tokyo / ja / 15 / tray on
        let pool = pool("defaults").await;
        let s = get_settings(&pool).await.unwrap();
        assert_eq!(s, AppSettings {
            theme: "system".into(),
            timezone: "Asia/Tokyo".into(),
            language: "ja".into(),
            poll_minutes: 15,
            tray_enabled: true,
            ai_model: "".into(),
            translate_target_lang: "vi".into(),
        });
    }

    #[tokio::test]
    async fn get_settings_doc_gia_tri_da_luu() {
        // sau khi set_setting, get_settings phản ánh giá trị đã lưu
        let pool = pool("stored").await;
        set_setting(&pool, "theme", "light").await.unwrap();
        set_setting(&pool, "poll_minutes", "30").await.unwrap();
        set_setting(&pool, "tray_enabled", "false").await.unwrap();
        set_setting(&pool, "ai_model", "claude-opus-4-8").await.unwrap();
        set_setting(&pool, "translate_target_lang", "ja").await.unwrap();
        let s = get_settings(&pool).await.unwrap();
        assert_eq!(s.theme, "light");
        assert_eq!(s.poll_minutes, 30);
        assert!(!s.tray_enabled);
        assert_eq!(s.ai_model, "claude-opus-4-8");
        assert_eq!(s.translate_target_lang, "ja");
    }

    #[tokio::test]
    async fn poll_minutes_hong_thi_ve_mac_dinh_15() {
        // poll_minutes lưu giá trị không parse được -> fallback 15
        let pool = pool("bad_poll").await;
        set_setting(&pool, "poll_minutes", "abc").await.unwrap();
        assert_eq!(get_settings(&pool).await.unwrap().poll_minutes, 15);
    }

    #[tokio::test]
    async fn clear_cache_chi_xoa_archived_cu() {
        // clear_cache xoá task archived cũ hơn N ngày; giữ open/done/manual và archived mới
        let pool = pool("clear").await;
        // 4 task: archived cũ (xoá), archived mới (giữ), done cũ (giữ), manual cũ (giữ)
        let old = "2000-01-01T00:00:00+00:00";
        let now = chrono::Utc::now().to_rfc3339();
        for (src, ext, status, rel, upd) in [
            ("github", Some("1"), "archived", "assigned", old),
            ("github", Some("2"), "archived", "assigned", now.as_str()),
            ("github", Some("3"), "done", "assigned", old),
            ("manual", None, "archived", "manual", old),
        ] {
            sqlx::query(
                "INSERT INTO tasks(source,external_id,title,status,relation,created_at,updated_at) \
                 VALUES(?,?,?,?,?,?,?)",
            )
            .bind(src).bind(ext).bind("t").bind(status).bind(rel).bind(old).bind(upd)
            .execute(&pool).await.unwrap();
        }
        let deleted = clear_cache(&pool, 90).await.unwrap();
        assert_eq!(deleted, 1);
        let remaining: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tasks")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(remaining.0, 3);
    }

    #[tokio::test]
    async fn db_info_bao_cao_path_va_size() {
        // db_info trả về path chứa 'tasks' hoặc file tồn tại và size > 0 sau migrate
        let tmp = std::env::temp_dir()
            .join(format!("tool_settings_test_{}_dbinfo.db", std::process::id()));
        std::fs::remove_file(&tmp).ok();
        let pool = crate::db::init_pool(tmp.clone()).await.unwrap();
        let info = db_info(&pool, &tmp).await.unwrap();
        assert_eq!(info.path, tmp.to_string_lossy());
        assert!(info.size_bytes > 0);
        std::fs::remove_file(&tmp).ok();
    }

    #[tokio::test]
    async fn backup_file_sao_chep_ra_dich() {
        // backup_file copy src -> dst, file đích tồn tại và cùng kích thước
        let tmp = std::env::temp_dir()
            .join(format!("tool_settings_test_{}_bk_src.db", std::process::id()));
        let dst = std::env::temp_dir()
            .join(format!("tool_settings_test_{}_bk_dst.db", std::process::id()));
        std::fs::remove_file(&tmp).ok();
        std::fs::remove_file(&dst).ok();
        crate::db::init_pool(tmp.clone()).await.unwrap();
        backup_file(&tmp, &dst).await.unwrap();
        assert!(dst.exists());
        assert_eq!(
            std::fs::metadata(&tmp).unwrap().len(),
            std::fs::metadata(&dst).unwrap().len()
        );
        std::fs::remove_file(&tmp).ok();
        std::fs::remove_file(&dst).ok();
    }
}
