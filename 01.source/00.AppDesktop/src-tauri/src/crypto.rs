use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand::RngCore;

use crate::error::{AppError, AppResult};

const KEY_LEN: usize = 32; // AES-256
const NONCE_LEN: usize = 12; // AES-GCM standard nonce
const SALT_BYTES: usize = 16;

/// Holds an AES-256 key derived from the master password. The key lives only in
/// RAM; source secrets are AES-GCM encrypted at rest.
///
/// `Clone` is cheap (a 32-byte key copy) and lets the scheduler/commands hand a
/// snapshot of the derived key to background sync tasks. The key still never
/// leaves RAM.
#[derive(Clone)]
pub struct CredentialStore {
    key: [u8; KEY_LEN],
}

impl CredentialStore {
    /// Generate a fresh random salt encoded as a b64 PHC-compatible string.
    pub fn generate_salt() -> String {
        let mut bytes = [0u8; SALT_BYTES];
        rand::rng().fill_bytes(&mut bytes);
        // encode_b64 only fails if the input length is out of PHC bounds; 16
        // bytes is always within range, so this is safe.
        SaltString::encode_b64(&bytes)
            .expect("16 bytes is a valid salt length")
            .as_str()
            .to_string()
    }

    /// Derive a stable AES-256 key from the master password + salt (Argon2id).
    /// Deterministic for a given (password, salt).
    pub fn derive(password: &str, salt: &str) -> AppResult<Self> {
        let mut key = [0u8; KEY_LEN];
        Argon2::default()
            .hash_password_into(password.as_bytes(), salt.as_bytes(), &mut key)
            .map_err(|e| AppError::Crypto(format!("key derivation failed: {e}")))?;
        Ok(Self { key })
    }

    /// Produce a PHC verifier string stored in app_meta to confirm the master
    /// password on unlock without persisting the password itself.
    pub fn make_verifier(password: &str, salt: &str) -> AppResult<String> {
        let salt = SaltString::from_b64(salt)
            .map_err(|e| AppError::Crypto(format!("invalid salt: {e}")))?;
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AppError::Crypto(format!("verifier creation failed: {e}")))?;
        Ok(hash.to_string())
    }

    /// Verify a master password against a stored PHC verifier string.
    /// Ok(()) for the correct password, Err(AppError::Crypto) otherwise.
    pub fn verify(password: &str, _salt: &str, verifier: &str) -> AppResult<()> {
        let parsed = PasswordHash::new(verifier)
            .map_err(|e| AppError::Crypto(format!("invalid verifier: {e}")))?;
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .map_err(|e| AppError::Crypto(format!("password verification failed: {e}")))
    }

    /// Encrypt plaintext with a fresh random nonce. Returns (ciphertext, nonce).
    pub fn encrypt(&self, plain: &[u8]) -> AppResult<(Vec<u8>, Vec<u8>)> {
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&self.key));
        let mut nonce_bytes = [0u8; NONCE_LEN];
        rand::rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ct = cipher
            .encrypt(nonce, plain)
            .map_err(|e| AppError::Crypto(format!("encryption failed: {e}")))?;
        Ok((ct, nonce_bytes.to_vec()))
    }

    /// Decrypt ciphertext given the nonce produced by `encrypt`.
    pub fn decrypt(&self, ct: &[u8], nonce: &[u8]) -> AppResult<Vec<u8>> {
        if nonce.len() != NONCE_LEN {
            return Err(AppError::Crypto(format!(
                "invalid nonce length: expected {NONCE_LEN}, got {}",
                nonce.len()
            )));
        }
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&self.key));
        let nonce = Nonce::from_slice(nonce);
        cipher
            .decrypt(nonce, ct)
            .map_err(|e| AppError::Crypto(format!("decryption failed: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encrypt_decrypt_roundtrip() {
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("hunter2", &salt).unwrap();
        let (ct, nonce) = store.encrypt(b"secret-token").unwrap();
        let pt = store.decrypt(&ct, &nonce).unwrap();
        assert_eq!(pt, b"secret-token");
    }
    #[test]
    fn wrong_password_fails_verify() {
        let salt = CredentialStore::generate_salt();
        let verifier = CredentialStore::make_verifier("right", &salt).unwrap();
        assert!(CredentialStore::verify("wrong", &salt, &verifier).is_err());
        assert!(CredentialStore::verify("right", &salt, &verifier).is_ok());
    }

    #[test]
    fn decrypt_rejects_bad_nonce_length() {
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("hunter2", &salt).unwrap();
        let (ct, _nonce) = store.encrypt(b"secret-token").unwrap();
        // A 5-byte nonce is the wrong length; must return Err, not panic.
        assert!(store.decrypt(&ct, &[0u8; 5]).is_err());
    }

    #[test]
    fn decrypt_rejects_tampered_ciphertext() {
        let salt = CredentialStore::generate_salt();
        let store = CredentialStore::derive("hunter2", &salt).unwrap();
        let (mut ct, nonce) = store.encrypt(b"secret").unwrap();
        // Flip one byte to trigger the AES-GCM authentication failure.
        ct[0] ^= 0xFF;
        assert!(store.decrypt(&ct, &nonce).is_err());
    }

    #[test]
    fn derive_is_deterministic() {
        let salt = CredentialStore::generate_salt();
        let store_a = CredentialStore::derive("hunter2", &salt).unwrap();
        let store_b = CredentialStore::derive("hunter2", &salt).unwrap();
        let (ct, nonce) = store_a.encrypt(b"secret-token").unwrap();
        // store_b must derive the same key, so it can decrypt store_a's output.
        let pt = store_b.decrypt(&ct, &nonce).unwrap();
        assert_eq!(pt, b"secret-token");
    }
}
