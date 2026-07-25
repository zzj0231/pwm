use argon2::Argon2;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chacha20poly1305::{
    XChaCha20Poly1305,
    aead::{Aead, AeadCore, KeyInit, OsRng},
};
use rand_core::RngCore;

use crate::error::{PwmError, PwmResult};
use crate::vault::Vault;

use super::envelope::{CipherConfig, EncryptedVault, KdfConfig};

const VAULT_VERSION: u32 = 1;
const SALT_LEN: usize = 16;
const KEY_LEN: usize = 32;

pub fn encrypt_vault(vault: &Vault, master_password: &str) -> PwmResult<EncryptedVault> {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);

    let key = derive_key(master_password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(&key)
        .map_err(|_| PwmError::InvalidVaultFormat("invalid key length".to_string()))?;

    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let plaintext = serde_json::to_vec(vault)?;
    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_ref())
        .map_err(|_| PwmError::DecryptionFailed)?;

    Ok(EncryptedVault {
        version: VAULT_VERSION,
        salt: STANDARD.encode(salt),
        nonce: STANDARD.encode(nonce),
        kdf: KdfConfig {
            name: "argon2".to_string(),
        },
        cipher: CipherConfig {
            name: "xchacha20poly1305".to_string(),
        },
        ciphertxt: STANDARD.encode(ciphertext),
    })
}

pub fn decrypt_vault(encrypted: &EncryptedVault, master_password: &str) -> PwmResult<Vault> {
    if encrypted.version != VAULT_VERSION {
        return Err(PwmError::InvalidVaultFormat(format!(
            "unsupported version {}",
            encrypted.version
        )));
    }

    let salt = STANDARD.decode(&encrypted.salt)?;
    let nonce = STANDARD.decode(&encrypted.nonce)?;
    let ciphertext = STANDARD.decode(&encrypted.ciphertxt)?;

    let key = derive_key(master_password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(&key)
        .map_err(|_| PwmError::InvalidVaultFormat("invalid key length".to_string()))?;

    let plaintext = cipher
        .decrypt(nonce.as_slice().into(), ciphertext.as_ref())
        .map_err(|_| PwmError::DecryptionFailed)?;

    let vault: Vault = serde_json::from_slice(&plaintext)?;
    Ok(vault)
}

pub fn derive_key(master_password: &str, salt: &[u8]) -> PwmResult<[u8; KEY_LEN]> {
    let mut key = [0u8; KEY_LEN];
    Argon2::default().hash_password_into(master_password.as_bytes(), salt, &mut key)?;
    Ok(key)
}
