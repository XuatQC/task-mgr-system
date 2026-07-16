use std::sync::Mutex;

use sqlx::SqlitePool;
use tauri::State;

use crate::crypto::CredentialStore;
use crate::error::{AppError, AppResult};
use crate::Vault;

const SALT_KEY: &str = "master_salt";
const VERIFIER_KEY: &str = "master_verifier";
const MIN_PASSWORD_LEN: usize = 8;

async fn meta_get(pool: &SqlitePool, key: &str) -> AppResult<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value FROM app_meta WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| r.0))
}

async fn meta_set(pool: &SqlitePool, key: &str, value: &str) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO app_meta(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn setup_impl(
    pool: &SqlitePool,
    slot: &Mutex<Option<CredentialStore>>,
    password: &str,
) -> AppResult<()> {
    if meta_get(pool, VERIFIER_KEY).await?.is_some() {
        return Err(AppError::Invalid("already initialized".into()));
    }
    if password.len() < MIN_PASSWORD_LEN {
        return Err(AppError::Invalid("password too short".into()));
    }
    let salt = CredentialStore::generate_salt();
    let verifier = CredentialStore::make_verifier(password, &salt)?;
    meta_set(pool, SALT_KEY, &salt).await?;
    meta_set(pool, VERIFIER_KEY, &verifier).await?;
    let store = CredentialStore::derive(password, &salt)?;
    *slot.lock().unwrap() = Some(store);
    Ok(())
}

pub(crate) async fn unlock_impl(
    pool: &SqlitePool,
    slot: &Mutex<Option<CredentialStore>>,
    password: &str,
) -> AppResult<()> {
    let salt = meta_get(pool, SALT_KEY)
        .await?
        .ok_or_else(|| AppError::Invalid("not initialized".into()))?;
    let verifier = meta_get(pool, VERIFIER_KEY)
        .await?
        .ok_or_else(|| AppError::Invalid("not initialized".into()))?;
    CredentialStore::verify(password, &salt, &verifier)?;
    let store = CredentialStore::derive(password, &salt)?;
    *slot.lock().unwrap() = Some(store);
    Ok(())
}

#[tauri::command]
pub async fn is_initialized(pool: State<'_, SqlitePool>) -> AppResult<bool> {
    Ok(meta_get(&pool, VERIFIER_KEY).await?.is_some())
}

#[tauri::command]
pub async fn setup_master_password(
    password: String,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    setup_impl(&pool, &vault.0, &password).await
}

#[tauri::command]
pub async fn unlock(
    password: String,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    unlock_impl(&pool, &vault.0, &password).await
}

#[tauri::command]
pub fn is_unlocked(vault: State<'_, Vault>) -> bool {
    vault.0.lock().unwrap().is_some()
}

/// Change the master password: verify current → re-encrypt every stored secret
/// under a freshly-derived key → rotate salt/verifier → replace the in-memory
/// key. Requires the vault to be unlocked is NOT necessary because `current` is
/// re-verified here from scratch.
#[tauri::command]
pub async fn change_master_password_cmd(
    current: String,
    new_password: String,
    pool: State<'_, SqlitePool>,
    vault: State<'_, Vault>,
) -> AppResult<()> {
    let salt = meta_get(&pool, SALT_KEY)
        .await?
        .ok_or_else(|| AppError::Invalid("not initialized".into()))?;
    let verifier = meta_get(&pool, VERIFIER_KEY)
        .await?
        .ok_or_else(|| AppError::Invalid("not initialized".into()))?;
    CredentialStore::verify(&current, &salt, &verifier)?;
    if new_password.len() < MIN_PASSWORD_LEN {
        return Err(AppError::Invalid("password too short".into()));
    }
    let old = CredentialStore::derive(&current, &salt)?;
    let salt_new = CredentialStore::generate_salt();
    let new = CredentialStore::derive(&new_password, &salt_new)?;
    // Re-encrypt all secrets (own transaction) before rotating the verifier so a
    // failure leaves the old salt/verifier still valid.
    crate::repository::source_configs::reencrypt_all(&pool, &old, &new).await?;
    let verifier_new = CredentialStore::make_verifier(&new_password, &salt_new)?;
    meta_set(&pool, SALT_KEY, &salt_new).await?;
    meta_set(&pool, VERIFIER_KEY, &verifier_new).await?;
    *vault.0.lock().unwrap() = Some(new);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_pool;

    async fn temp_pool() -> SqlitePool {
        let name = format!(
            "tool_auth_test_{}_{:?}.db",
            std::process::id(),
            std::thread::current().id()
        );
        let tmp = std::env::temp_dir().join(name);
        std::fs::remove_file(&tmp).ok();
        init_pool(tmp).await.unwrap()
    }

    #[tokio::test]
    async fn setup_succeeds_first_time_and_populates_slot() {
        let pool = temp_pool().await;
        let slot = Mutex::new(None);
        setup_impl(&pool, &slot, "hunter2secret").await.unwrap();
        assert!(slot.lock().unwrap().is_some());
    }

    #[tokio::test]
    async fn setup_second_time_errors() {
        let pool = temp_pool().await;
        let slot = Mutex::new(None);
        setup_impl(&pool, &slot, "hunter2secret").await.unwrap();
        assert!(setup_impl(&pool, &slot, "hunter2secret").await.is_err());
    }

    #[tokio::test]
    async fn setup_rejects_short_password() {
        let pool = temp_pool().await;
        let slot = Mutex::new(None);
        assert!(setup_impl(&pool, &slot, "short").await.is_err());
        // Nothing should have been persisted or stored.
        assert!(slot.lock().unwrap().is_none());
        assert!(meta_get(&pool, VERIFIER_KEY).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn unlock_wrong_password_errors_correct_succeeds() {
        let pool = temp_pool().await;
        let setup_slot = Mutex::new(None);
        setup_impl(&pool, &setup_slot, "hunter2secret")
            .await
            .unwrap();

        let slot = Mutex::new(None);
        assert!(unlock_impl(&pool, &slot, "wrongpassword").await.is_err());
        assert!(slot.lock().unwrap().is_none());

        unlock_impl(&pool, &slot, "hunter2secret").await.unwrap();
        assert!(slot.lock().unwrap().is_some());
    }

    #[tokio::test]
    async fn unlock_not_initialized_errors() {
        let pool = temp_pool().await;
        let slot = Mutex::new(None);
        assert!(unlock_impl(&pool, &slot, "hunter2secret").await.is_err());
    }
}
