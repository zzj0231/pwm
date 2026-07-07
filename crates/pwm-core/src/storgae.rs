use std::fs;
use std::path::Path;

use crate::error::{PwmError, PwmResult};
use crate::vault::Vault;

pub fn init_vault(path: impl AsRef<Path>) -> PwmResult<()> {
    let path = path.as_ref();

    if path.exists() {
        return Err(PwmError::VaultAlreadyExists(path.display().to_string()));
    }

    save_vault(path, &Vault::new())
}

pub fn load_vault(path: impl AsRef<Path>) -> PwmResult<Vault> {
    let path = path.as_ref();

    if !path.exists() {
        return Err(PwmError::VaultNotFound(path.display().to_string()));
    }

    let content = fs::read_to_string(path)?;
    let vault: Vault = serde_json::from_str(&content)?;

    Ok(vault)
}

pub fn save_vault(path: impl AsRef<Path>, vault: &Vault) -> PwmResult<()> {
    let content = serde_json::to_string_pretty(vault)?;
    fs::write(path, content)?;
    Ok(())
}
