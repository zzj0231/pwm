use std::path::Path;

use crate::error::{PwmError, PwmResult};
use crate::model::{Location, PasswordEntry, Secret};
use crate::storgae::{init_encrypted_vault, load_encrypted_vault, save_encrypted_vault};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntrySummary {
    pub title: String,
    pub locations: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevealedEntry {
    pub title: String,
    pub secret: String,
    pub tags: Vec<String>,
    pub locations: Vec<String>,
}

impl From<&PasswordEntry> for EntrySummary {
    fn from(entry: &PasswordEntry) -> Self {
        Self {
            title: entry.title.clone(),
            tags: entry.tags.clone(),
            locations: entry
                .locations
                .iter()
                .map(|location| location.value().to_string())
                .collect(),
        }
    }
}

pub fn init(path: impl AsRef<Path>, master_password: &str) -> PwmResult<()> {
    init_encrypted_vault(path, master_password)
}

pub fn add_entry(
    path: impl AsRef<Path>,
    master_password: &str,
    title: String,
    secret: String,
    locations: Vec<Location>,
    tags: Vec<String>,
    note: Option<String>,
) -> PwmResult<()> {
    let path = path.as_ref();
    let mut vault = load_encrypted_vault(path, master_password)?;
    let entry = PasswordEntry::new(title, Secret::new(secret), locations, tags, note);
    vault.add_entry(entry);
    save_encrypted_vault(path, &vault, master_password)?;
    Ok(())
}

pub fn list_entries(path: impl AsRef<Path>, master_password: &str) -> PwmResult<Vec<EntrySummary>> {
    let vault = load_encrypted_vault(path, master_password)?;

    let entries = vault
        .entries()
        .iter()
        .map(|entry| EntrySummary::from(entry))
        .collect();

    Ok(entries)
}

pub fn search_entries(
    path: impl AsRef<Path>,
    master_password: &str,
    keyword: &str,
) -> PwmResult<Vec<EntrySummary>> {
    let vault = load_encrypted_vault(path, master_password)?;

    let entry = vault
        .search(keyword)
        .into_iter()
        .map(EntrySummary::from)
        .collect();

    Ok(entry)
}

pub fn match_entries(
    path: impl AsRef<Path>,
    master_password: &str,
    location: &str,
) -> PwmResult<Vec<EntrySummary>> {
    let vault = load_encrypted_vault(path, master_password)?;
    let entries = vault
        .match_location(location)
        .into_iter()
        .map(|entry| EntrySummary::from(entry))
        .collect();
    Ok(entries)
}

// 用于查看带有密码的敏感信息
pub fn reveal_secret(
    path: impl AsRef<Path>,
    master_password: &str,
    title: &str,
) -> PwmResult<RevealedEntry> {
    let vault = load_encrypted_vault(path, master_password)?;
    let entry = vault
        .search(title)
        .into_iter()
        .next()
        .ok_or_else(|| PwmError::EntryNotFound(title.to_string()))?;

    Ok(RevealedEntry {
        title: entry.title.clone(),
        secret: entry.secret.expose().to_string(),
        tags: entry.tags.clone(),
        locations: entry
            .locations
            .iter()
            .map(|location| location.value().to_string())
            .collect(),
    })
}
