use crate::error::AppResult;
use serde::Serialize;
use sqlx::SqlitePool;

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
    Ok(AppSettings { theme, timezone, language, poll_minutes, tray_enabled })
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
        });
    }

    #[tokio::test]
    async fn get_settings_doc_gia_tri_da_luu() {
        // sau khi set_setting, get_settings phản ánh giá trị đã lưu
        let pool = pool("stored").await;
        set_setting(&pool, "theme", "light").await.unwrap();
        set_setting(&pool, "poll_minutes", "30").await.unwrap();
        set_setting(&pool, "tray_enabled", "false").await.unwrap();
        let s = get_settings(&pool).await.unwrap();
        assert_eq!(s.theme, "light");
        assert_eq!(s.poll_minutes, 30);
        assert!(!s.tray_enabled);
    }

    #[tokio::test]
    async fn poll_minutes_hong_thi_ve_mac_dinh_15() {
        // poll_minutes lưu giá trị không parse được -> fallback 15
        let pool = pool("bad_poll").await;
        set_setting(&pool, "poll_minutes", "abc").await.unwrap();
        assert_eq!(get_settings(&pool).await.unwrap().poll_minutes, 15);
    }
}
