use crate::core::crypto::generate_key;
use anyhow::{Context, Result};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use keyring::Entry;

const SERVICE_NAME: &str = "ron_data";
const ACCOUNT_NAME: &str = "master_key";

/// Get or create the master encryption key from system keyring
/// Returns a 32-byte key for AES-256
pub fn get_or_create_master_key() -> Result<[u8; 32]> {
    let entry =
        Entry::new(SERVICE_NAME, ACCOUNT_NAME).context("Failed to access system keyring")?;

    // Try to get existing key
    match entry.get_password() {
        Ok(password) => {
            // Decode base64 stored key
            let key_bytes = BASE64
                .decode(password)
                .context("Failed to decode stored key")?;

            if key_bytes.len() != 32 {
                return Err(anyhow::anyhow!("Invalid key length in keyring"));
            }

            let mut key = [0u8; 32];
            key.copy_from_slice(&key_bytes);
            Ok(key)
        }
        Err(keyring::Error::NoEntry) => {
            // No key exists, generate a new one
            let new_key = generate_key();

            // Store in keyring as base64
            let key_b64 = BASE64.encode(new_key);
            entry
                .set_password(&key_b64)
                .context("Failed to store key in system keyring")?;

            Ok(new_key)
        }
        Err(e) => Err(anyhow::anyhow!("Keyring error: {}", e)),
    }
}

/// Delete the master key from the system keyring
/// Useful for testing or resetting encryption
pub fn delete_master_key() -> Result<()> {
    let entry =
        Entry::new(SERVICE_NAME, ACCOUNT_NAME).context("Failed to access system keyring")?;

    entry
        .delete_credential()
        .context("Failed to delete key from keyring")?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_generation_and_retrieval() {
        // Clean up any existing key first
        let _ = delete_master_key();

        // Get or create should generate a new key
        let key1 = get_or_create_master_key().unwrap();
        assert_eq!(key1.len(), 32);

        // Second call should retrieve the same key
        let key2 = get_or_create_master_key().unwrap();
        assert_eq!(key1, key2);

        // Clean up
        let _ = delete_master_key();
    }

    #[test]
    fn test_key_is_random() {
        // Clean up
        let _ = delete_master_key();

        let key1 = get_or_create_master_key().unwrap();

        // Delete and generate a new key
        delete_master_key().unwrap();
        let key2 = get_or_create_master_key().unwrap();

        // Keys should be different
        assert_ne!(key1, key2);

        // Clean up
        let _ = delete_master_key();
    }

    // Helper function for tests
    fn delete_master_key() -> Result<()> {
        super::delete_master_key()
    }
}
