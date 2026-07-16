use crate::crypto::CredentialStore;
use crate::error::AppResult;
use sqlx::SqlitePool;

pub async fn save_config(
    pool: &SqlitePool,
    source: &str,
    enabled: bool,
    config_json: &str,
    secret: Option<&[u8]>,
    store: &CredentialStore,
) -> AppResult<()> {
    let (enc, nonce) = match secret {
        Some(s) => {
            let (c, n) = store.encrypt(s)?;
            (Some(c), Some(n))
        }
        None => (None, None),
    };
    sqlx::query(
        "INSERT INTO source_configs(source, enabled, config_json, secret_enc, nonce)
         VALUES(?,?,?,?,?)
         ON CONFLICT(source) DO UPDATE SET enabled=excluded.enabled, config_json=excluded.config_json,
           secret_enc=COALESCE(excluded.secret_enc, source_configs.secret_enc),
           nonce=COALESCE(excluded.nonce, source_configs.nonce)")
        .bind(source).bind(enabled as i64).bind(config_json).bind(enc).bind(nonce)
        .execute(pool).await?;
    Ok(())
}

/// Returns (config_json, Option<decrypted secret>). None if no config row.
pub async fn read_config(
    pool: &SqlitePool,
    source: &str,
    store: &CredentialStore,
) -> AppResult<Option<(String, Option<Vec<u8>>)>> {
    let row: Option<(Option<String>, Option<Vec<u8>>, Option<Vec<u8>>)> =
        sqlx::query_as("SELECT config_json, secret_enc, nonce FROM source_configs WHERE source=?")
            .bind(source)
            .fetch_optional(pool)
            .await?;
    match row {
        None => Ok(None),
        Some((cfg, enc, nonce)) => {
            let secret = match (enc, nonce) {
                (Some(c), Some(n)) => Some(store.decrypt(&c, &n)?),
                _ => None,
            };
            Ok(Some((cfg.unwrap_or_default(), secret)))
        }
    }
}

/// List enabled sources as (source, config_json). Used by the sync loop to know
/// which sources to poll.
pub async fn list_enabled(pool: &SqlitePool) -> AppResult<Vec<(String, String)>> {
    let rows: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT source, config_json FROM source_configs WHERE enabled=1 ORDER BY source")
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(s, c)| (s, c.unwrap_or_default()))
        .collect())
}

/// Record a successful sync time for a source.
pub async fn set_last_synced(pool: &SqlitePool, source: &str, ts: &str) -> AppResult<()> {
    sqlx::query("UPDATE source_configs SET last_synced_at=? WHERE source=?")
        .bind(ts)
        .bind(source)
        .execute(pool)
        .await?;
    Ok(())
}

/// Set (or clear, with `None`) the last error message for a source.
pub async fn set_last_error(pool: &SqlitePool, source: &str, msg: Option<&str>) -> AppResult<()> {
    sqlx::query("UPDATE source_configs SET last_error=? WHERE source=?")
        .bind(msg)
        .bind(source)
        .execute(pool)
        .await?;
    Ok(())
}

/// Overwrite only the encrypted secret for an existing source (leaves
/// `config_json`/`enabled` untouched). Used after refreshing a Google token.
pub async fn update_secret(
    pool: &SqlitePool,
    source: &str,
    secret: &[u8],
    store: &CredentialStore,
) -> AppResult<()> {
    let (enc, nonce) = store.encrypt(secret)?;
    sqlx::query("UPDATE source_configs SET secret_enc=?, nonce=? WHERE source=?")
        .bind(enc)
        .bind(nonce)
        .bind(source)
        .execute(pool)
        .await?;
    Ok(())
}

/// Per-source status rows: (source, last_synced_at, last_error).
pub async fn list_status(
    pool: &SqlitePool,
) -> AppResult<Vec<(String, Option<String>, Option<String>)>> {
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT source, last_synced_at, last_error FROM source_configs ORDER BY source",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Whether a source has a stored (encrypted) secret. Never exposes the secret
/// itself — lets the frontend show a "saved" indicator without round-tripping it.
pub async fn secret_exists(pool: &SqlitePool, source: &str) -> AppResult<bool> {
    let row: Option<(Option<Vec<u8>>,)> =
        sqlx::query_as("SELECT secret_enc FROM source_configs WHERE source=?")
            .bind(source)
            .fetch_optional(pool)
            .await?;
    Ok(matches!(row, Some((Some(_),))))
}

/// Return only the non-secret `config_json` for a source (never the secret).
/// Safe to expose to the frontend.
pub async fn get_config_json(pool: &SqlitePool, source: &str) -> AppResult<Option<String>> {
    let row: Option<(Option<String>,)> =
        sqlx::query_as("SELECT config_json FROM source_configs WHERE source=?")
            .bind(source)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|r| r.0.unwrap_or_default()))
}

/// Re-encrypt every stored secret from the `old` key to the `new` key in a
/// single transaction. Used when changing the master password so no secret is
/// left readable only by the old key (and none is left half-migrated).
pub async fn reencrypt_all(
    pool: &SqlitePool,
    old: &CredentialStore,
    new: &CredentialStore,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let rows: Vec<(String, Vec<u8>, Vec<u8>)> = sqlx::query_as(
        "SELECT source, secret_enc, nonce FROM source_configs
         WHERE secret_enc IS NOT NULL AND nonce IS NOT NULL",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (source, enc, nonce) in rows {
        let plain = old.decrypt(&enc, &nonce)?;
        let (c, n) = new.encrypt(&plain)?;
        sqlx::query("UPDATE source_configs SET secret_enc=?, nonce=? WHERE source=?")
            .bind(c)
            .bind(n)
            .bind(source)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::CredentialStore;
    use crate::db::init_pool;

    async fn pool() -> SqlitePool {
        let name = format!(
            "tool_cfg_extra_{}_{:?}.db",
            std::process::id(),
            std::thread::current().id()
        );
        let tmp = std::env::temp_dir().join(name);
        std::fs::remove_file(&tmp).ok();
        init_pool(tmp).await.unwrap()
    }

    #[tokio::test]
    async fn reencrypt_all_rekeys_secrets() {
        let p = pool().await;
        let salt_old = CredentialStore::generate_salt();
        let old = CredentialStore::derive("oldpw", &salt_old).unwrap();
        save_config(&p, "backlog", true, "{}", Some(b"api-123"), &old)
            .await
            .unwrap();
        let salt_new = CredentialStore::generate_salt();
        let new = CredentialStore::derive("newpw", &salt_new).unwrap();
        reencrypt_all(&p, &old, &new).await.unwrap();
        // đọc bằng khóa mới → đúng; bằng khóa cũ → lỗi
        let (_c, s) = read_config(&p, "backlog", &new).await.unwrap().unwrap();
        assert_eq!(s.unwrap(), b"api-123");
        assert!(read_config(&p, "backlog", &old).await.is_err());
    }

    #[tokio::test]
    async fn set_last_error_roundtrip() {
        let tmp =
            std::env::temp_dir().join(format!("tool_cfg_err_test_{}.db", std::process::id()));
        std::fs::remove_file(&tmp).ok();
        let pool = init_pool(tmp.clone()).await.unwrap();
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("pw", &salt).unwrap();
        save_config(&pool, "backlog", true, "{}", Some(b"k"), &store)
            .await
            .unwrap();
        set_last_error(&pool, "backlog", Some("boom")).await.unwrap();
        let st = list_status(&pool).await.unwrap();
        let row = st.iter().find(|(s, _, _)| s == "backlog").unwrap();
        assert_eq!(row.2.as_deref(), Some("boom"));
        // clear it
        set_last_error(&pool, "backlog", None).await.unwrap();
        let st2 = list_status(&pool).await.unwrap();
        assert!(st2.iter().find(|(s, _, _)| s == "backlog").unwrap().2.is_none());
        std::fs::remove_file(&tmp).ok();
    }

    #[tokio::test]
    async fn secret_exists_reflects_stored_secret() {
        let p = pool().await;
        // no row yet
        assert!(!secret_exists(&p, "backlog").await.unwrap());
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("pw", &salt).unwrap();
        // config without a secret → false
        save_config(&p, "github", true, "{}", None, &store)
            .await
            .unwrap();
        assert!(!secret_exists(&p, "github").await.unwrap());
        // config with a secret → true
        save_config(&p, "backlog", true, "{}", Some(b"api-123"), &store)
            .await
            .unwrap();
        assert!(secret_exists(&p, "backlog").await.unwrap());
    }

    #[tokio::test]
    async fn save_and_read_secret() {
        let tmp = std::env::temp_dir().join(format!("tool_cfg_test_{}.db", std::process::id()));
        std::fs::remove_file(&tmp).ok();
        let pool = init_pool(tmp.clone()).await.unwrap();
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("pw", &salt).unwrap();
        save_config(
            &pool,
            "backlog",
            true,
            "{\"space_url\":\"x.backlog.com\"}",
            Some(b"api-key"),
            &store,
        )
        .await
        .unwrap();
        let (cfg, secret) = read_config(&pool, "backlog", &store)
            .await
            .unwrap()
            .unwrap();
        assert!(cfg.contains("space_url"));
        assert_eq!(secret.unwrap(), b"api-key");
        std::fs::remove_file(&tmp).ok();
    }
}
