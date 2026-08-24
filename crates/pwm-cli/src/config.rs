use std::fs;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use directories::BaseDirs;
use serde::{Deserialize, Serialize};

use crate::password::PasswordDisplayMode;

pub const DEFAULT_VAULT_PATH: &str = "pwm.vault.json";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CliConfig {
    pub vault_path: Option<PathBuf>,
    pub password_display: Option<PasswordDisplayMode>,
}

impl CliConfig {
    pub fn with_defaults() -> Self {
        Self {
            vault_path: Some(PathBuf::from(DEFAULT_VAULT_PATH)),
            password_display: Some(PasswordDisplayMode::Visible),
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    Init,
    SetVault { path: PathBuf },
    SetPasswordDisplay { display: PasswordDisplayMode },
    Show,
}

#[derive(Debug)]
pub enum InitConfigResult {
    Created(PathBuf),
    AlreadyExists(PathBuf),
}

pub fn config_file_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let base_dirs = BaseDirs::new().ok_or("could not determine user config directory")?;
    Ok(base_dirs.config_dir().join("pwm").join("config.toml"))
}

pub fn load_config() -> Result<CliConfig, Box<dyn std::error::Error>> {
    let path = config_file_path()?;
    load_config_from_path(&path)
}

pub fn save_config(config: &CliConfig) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let path = config_file_path()?;
    save_config_to_path(config, &path)?;
    Ok(path)
}

pub fn init_config() -> Result<InitConfigResult, Box<dyn std::error::Error>> {
    let path = config_file_path()?;
    init_config_at_path(&path)
}

pub fn resolve_vault_path(cli_vault: Option<PathBuf>, config: &CliConfig) -> PathBuf {
    cli_vault
        .or_else(|| config.vault_path.clone())
        .unwrap_or_else(|| PathBuf::from(DEFAULT_VAULT_PATH))
}

pub fn resolve_password_display(
    cli_password_display: Option<PasswordDisplayMode>,
    config: &CliConfig,
) -> PasswordDisplayMode {
    cli_password_display
        .or(config.password_display)
        .unwrap_or(PasswordDisplayMode::Visible)
}

fn load_config_from_path(path: &Path) -> Result<CliConfig, Box<dyn std::error::Error>> {
    if !path.exists() {
        return Ok(CliConfig::default());
    }

    let contents = fs::read_to_string(path)?;
    Ok(toml::from_str(&contents)?)
}

fn save_config_to_path(config: &CliConfig, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let contents = toml::to_string_pretty(config)?;
    fs::write(path, contents)?;
    Ok(())
}

fn init_config_at_path(path: &Path) -> Result<InitConfigResult, Box<dyn std::error::Error>> {
    if path.exists() {
        return Ok(InitConfigResult::AlreadyExists(path.to_path_buf()));
    }

    save_config_to_path(&CliConfig::with_defaults(), path)?;
    Ok(InitConfigResult::Created(path.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_cli_vault_before_config_file() {
        let config = CliConfig {
            vault_path: Some(PathBuf::from("configured.vault.json")),
            password_display: None,
        };

        let resolved = resolve_vault_path(Some(PathBuf::from("cli.vault.json")), &config);

        assert_eq!(resolved, PathBuf::from("cli.vault.json"));
    }

    #[test]
    fn resolves_config_vault_before_default() {
        let config = CliConfig {
            vault_path: Some(PathBuf::from("configured.vault.json")),
            password_display: None,
        };

        let resolved = resolve_vault_path(None, &config);

        assert_eq!(resolved, PathBuf::from("configured.vault.json"));
    }

    #[test]
    fn resolves_default_vault_when_unconfigured() {
        let config = CliConfig::default();

        let resolved = resolve_vault_path(None, &config);

        assert_eq!(resolved, PathBuf::from(DEFAULT_VAULT_PATH));
    }

    #[test]
    fn resolves_cli_password_display_before_config_file() {
        let config = CliConfig {
            vault_path: None,
            password_display: Some(PasswordDisplayMode::Hidden),
        };

        let resolved = resolve_password_display(Some(PasswordDisplayMode::Masked), &config);

        assert!(matches!(resolved, PasswordDisplayMode::Masked));
    }

    #[test]
    fn reads_and_writes_config_file() {
        let path = std::env::temp_dir().join(format!(
            "pwm-config-test-{}-{}.toml",
            std::process::id(),
            "reads-and-writes"
        ));
        let config = CliConfig {
            vault_path: Some(PathBuf::from("stored.vault.json")),
            password_display: Some(PasswordDisplayMode::Masked),
        };

        save_config_to_path(&config, &path).expect("save config");
        let loaded = load_config_from_path(&path).expect("load config");
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.vault_path, Some(PathBuf::from("stored.vault.json")));
        assert!(matches!(
            loaded.password_display,
            Some(PasswordDisplayMode::Masked)
        ));
    }

    #[test]
    fn init_config_creates_default_config_file() {
        let path = std::env::temp_dir().join(format!(
            "pwm-config-test-{}-{}.toml",
            std::process::id(),
            "init-creates"
        ));
        let _ = fs::remove_file(&path);

        let result = init_config_at_path(&path).expect("init config");
        let loaded = load_config_from_path(&path).expect("load config");
        let _ = fs::remove_file(&path);

        assert!(matches!(result, InitConfigResult::Created(_)));
        assert_eq!(loaded.vault_path, Some(PathBuf::from(DEFAULT_VAULT_PATH)));
        assert!(matches!(
            loaded.password_display,
            Some(PasswordDisplayMode::Visible)
        ));
    }

    #[test]
    fn init_config_does_not_overwrite_existing_config_file() {
        let path = std::env::temp_dir().join(format!(
            "pwm-config-test-{}-{}.toml",
            std::process::id(),
            "init-preserves"
        ));
        let existing = CliConfig {
            vault_path: Some(PathBuf::from("custom.vault.json")),
            password_display: Some(PasswordDisplayMode::Hidden),
        };
        save_config_to_path(&existing, &path).expect("save existing config");

        let result = init_config_at_path(&path).expect("init config");
        let loaded = load_config_from_path(&path).expect("load config");
        let _ = fs::remove_file(&path);

        assert!(matches!(result, InitConfigResult::AlreadyExists(_)));
        assert_eq!(loaded.vault_path, Some(PathBuf::from("custom.vault.json")));
        assert!(matches!(
            loaded.password_display,
            Some(PasswordDisplayMode::Hidden)
        ));
    }
}
