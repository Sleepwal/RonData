use aes_gcm::{
    Aes256Gcm, Key, Nonce,
    aead::{Aead, KeyInit, OsRng, rand_core::RngCore},
};
use anyhow::{Context, Result};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};

const NONCE_SIZE: usize = 12;
const KEY_SIZE: usize = 32;

/// Generate a new random 256-bit key
pub fn generate_key() -> [u8; KEY_SIZE] {
    let mut key = [0u8; KEY_SIZE];
    OsRng.fill_bytes(&mut key);
    key
}

/// Encrypt a password using AES-256-GCM
/// Returns base64 encoded string containing: nonce(12 bytes) + ciphertext + tag(16 bytes)
pub fn encrypt(password: &str, key: &[u8; KEY_SIZE]) -> Result<String> {
    let key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(key);

    // Generate random nonce
    let nonce_bytes = generate_nonce();
    let nonce = Nonce::from_slice(&nonce_bytes);

    // Encrypt the password
    let ciphertext = cipher
        .encrypt(nonce, password.as_bytes())
        .map_err(|e| anyhow::anyhow!("Encryption failed: {:?}", e))?;

    // Combine nonce and ciphertext
    let mut result = Vec::with_capacity(NONCE_SIZE + ciphertext.len());
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&ciphertext);

    // Encode as base64
    Ok(BASE64.encode(&result))
}

/// Decrypt a password from base64 encoded ciphertext
/// The ciphertext should contain: nonce(12 bytes) + ciphertext + tag(16 bytes)
pub fn decrypt(ciphertext_b64: &str, key: &[u8; KEY_SIZE]) -> Result<String> {
    let data = BASE64
        .decode(ciphertext_b64)
        .context("Failed to decode base64")?;

    if data.len() < NONCE_SIZE + 16 {
        // Minimum: nonce + tag
        return Err(anyhow::anyhow!("Invalid ciphertext length"));
    }

    let (nonce_bytes, ciphertext) = data.split_at(NONCE_SIZE);
    let nonce = Nonce::from_slice(nonce_bytes);

    let key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(key);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| anyhow::anyhow!("Decryption failed: {:?}", e))?;

    String::from_utf8(plaintext).context("Invalid UTF-8 in decrypted data")
}

/// Generate a random 96-bit nonce
fn generate_nonce() -> [u8; NONCE_SIZE] {
    let mut nonce = [0u8; NONCE_SIZE];
    OsRng.fill_bytes(&mut nonce);
    nonce
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let key = generate_key();
        let password = "my_secret_password123!@#";

        let encrypted = encrypt(password, &key).unwrap();
        assert_ne!(encrypted, password);

        let decrypted = decrypt(&encrypted, &key).unwrap();
        assert_eq!(decrypted, password);
    }

    #[test]
    fn test_different_keys() {
        let key1 = generate_key();
        let key2 = generate_key();
        let password = "test_password";

        let encrypted = encrypt(password, &key1).unwrap();

        // Decrypting with wrong key should fail
        assert!(decrypt(&encrypted, &key2).is_err());
    }

    #[test]
    fn test_empty_password() {
        let key = generate_key();
        let password = "";

        let encrypted = encrypt(password, &key).unwrap();
        let decrypted = decrypt(&encrypted, &key).unwrap();
        assert_eq!(decrypted, password);
    }

    #[test]
    fn test_unicode_password() {
        let key = generate_key();
        let password = "密码 пароль 🔐 ñoño";

        let encrypted = encrypt(password, &key).unwrap();
        let decrypted = decrypt(&encrypted, &key).unwrap();
        assert_eq!(decrypted, password);
    }
}
