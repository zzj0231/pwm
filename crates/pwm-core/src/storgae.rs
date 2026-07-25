use std::fs;
use std::path::Path;

use crate::crypto::{decrypt_vault, encrypt_vault};
use crate::envelope::EncryptedVault;
use crate::error::{PwmError, PwmResult};
use crate::vault::Vault;

pub fn init_encrypted_vault(path: impl AsRef<Path>, master_password: &str) -> PwmResult<()> {
    let path = path.as_ref();

    if path.exists() {
        return Err(PwmError::VaultAlreadyExists(path.display().to_string()));
    }

    save_encrypted_vault(path, &Vault::new(), master_password)
}

pub fn load_encrypted_vault(path: impl AsRef<Path>, master_password: &str) -> PwmResult<Vault> {
    let path = path.as_ref();

    if !path.exists() {
        return Err(PwmError::VaultNotFound(path.display().to_string()));
    }

    let content = fs::read_to_string(path)?;
    let encrypted: EncryptedVault = serde_json::from_str(&content)?;

    let vault = decrypt_vault(&encrypted, master_password)?;
    Ok(vault)
}

pub fn save_encrypted_vault(
    path: impl AsRef<Path>,
    vault: &Vault,
    master_password: &str,
) -> PwmResult<()> {
    let encrypted = encrypt_vault(vault, master_password)?;
    let content = serde_json::to_string_pretty(&encrypted)?;
    fs::write(path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Location, PasswordEntry, Secret};
    use std::env;
    // 1. 创建临时文件路径
    // 2. 创建 vault 并添加 entry
    // 3. save_vault
    // 4. load_vault
    // 5. assert entry count
    #[test]
    fn can_save_and_load_vault() {
        let path = env::temp_dir().join("test_vault.json");

        // 2. 创建 vault 并添加 entry
        let mut vault = Vault::new();
        vault.add_entry(PasswordEntry::new(
            "test",
            Secret::new("test"),
            vec![Location::Domain("test".to_string())],
            vec!["test".to_string()],
            None,
        ));

        let master_password = "test";

        // 3. save_vault
        save_encrypted_vault(&path, &vault, master_password).unwrap();

        let vault = load_encrypted_vault(&path, master_password).unwrap();

        assert_eq!(vault.entries().len(), 1);
    }
}
