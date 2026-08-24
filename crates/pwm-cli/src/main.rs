pub mod config;
pub mod password;

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use config::{CliConfig, ConfigCommand};
use password::{PasswordDisplayMode, ask_master_password, ask_new_master_password};
use pwm_core::Location;

#[derive(Debug, Parser)]
#[command(name = "pwm")]
#[command(about = "A local password manager")]
struct Cli {
    #[arg(long)]
    vault: Option<PathBuf>,

    #[arg(long, value_enum)]
    password_display: Option<PasswordDisplayMode>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Init,
    Add {
        #[arg(long)]
        title: String,
        #[arg(long)]
        secret: String,
        #[arg(long, value_enum)]
        location_kind: LocationKind,
        #[arg(long)]
        location: String,
        #[arg(long)]
        tag: Vec<String>,
        #[arg(long)]
        note: Option<String>,
    },
    List,
    Search {
        keyword: String,
    },
    Match {
        location: String,
    },
    Show {
        title: String,
    },
    Copy {
        title: String,

        #[arg(long, default_value_t = 30)]
        clear_after: u64,
    },
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
}

#[derive(Debug, Clone, ValueEnum)]
enum LocationKind {
    Domain,
    App,
    Device,
    Wifi,
    Other,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let cli_config = config::load_config()?;
    let vault_path = config::resolve_vault_path(cli.vault, &cli_config);
    let password_display = config::resolve_password_display(cli.password_display, &cli_config);

    match cli.command {
        Command::Init => {
            let master_password = ask_new_master_password(password_display)?;
            pwm_core::init(&vault_path, &master_password)?;
            println!("Vault initialized successfully");
        }

        Command::Add {
            title,
            secret,
            location_kind,
            location,
            tag,
            note,
        } => {
            let master_password = ask_master_password(password_display)?;
            pwm_core::add_entry(
                &vault_path,
                &master_password,
                title,
                secret,
                vec![to_location(location_kind, location)],
                tag,
                note,
            )?;
        }

        Command::List => {
            let master_password = ask_master_password(password_display)?;
            let entries = pwm_core::list_entries(&vault_path, &master_password)?;

            for entry in entries {
                println!("- {}", entry.title);
            }
        }

        Command::Search { keyword } => {
            let master_password = ask_master_password(password_display)?;
            let entries = pwm_core::search_entries(&vault_path, &master_password, &keyword)?;

            for entry in entries {
                println!("- {}", entry.title);
            }
        }

        Command::Match { location } => {
            let master_password = ask_master_password(password_display)?;
            let entries = pwm_core::match_entries(&vault_path, &master_password, &location)?;

            for entry in entries {
                println!("- {}", entry.title);
            }
        }

        Command::Show { title } => {
            let password = ask_master_password(password_display)?;
            let entries = pwm_core::search_entries(&vault_path, &password, &title)?;

            for entry in entries {
                println!("- {}", entry.title);
            }
        }

        Command::Copy { title, clear_after } => {
            let master_password = ask_master_password(password_display)?;
            let entry = pwm_core::reveal_secret(&vault_path, &master_password, &title)?;

            copy_secret(&entry.secret, clear_after)?;
        }

        Command::Config { command } => {
            handle_config_command(command, cli_config)?;
        }
    }

    Ok(())
}

fn handle_config_command(
    command: ConfigCommand,
    mut cli_config: CliConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        ConfigCommand::Init => match config::init_config()? {
            config::InitConfigResult::Created(path) => {
                println!("Config initialized at {}", path.display());
            }
            config::InitConfigResult::AlreadyExists(path) => {
                println!("Config already exists at {}", path.display());
            }
        },
        ConfigCommand::SetVault { path } => {
            cli_config.vault_path = Some(path.clone());
            let config_path = config::save_config(&cli_config)?;
            println!("Vault path set to {}", path.display());
            println!("Config saved to {}", config_path.display());
        }
        ConfigCommand::SetPasswordDisplay { display } => {
            cli_config.password_display = Some(display);
            let config_path = config::save_config(&cli_config)?;
            println!("Password display set to {}", display.as_str());
            println!("Config saved to {}", config_path.display());
        }
        ConfigCommand::Show => {
            let config_path = config::config_file_path()?;
            println!("Config file: {}", config_path.display());
            print_config_value("vault_path", cli_config.vault_path.as_ref());
            match cli_config.password_display {
                Some(display) => println!("password_display = {}", display.as_str()),
                None => println!("password_display = <not set>"),
            }
        }
    }

    Ok(())
}

fn print_config_value(name: &str, value: Option<&PathBuf>) {
    match value {
        Some(path) => println!("{name} = {}", path.display()),
        None => println!("{name} = <not set>"),
    }
}

fn to_location(kind: LocationKind, value: String) -> Location {
    match kind {
        LocationKind::Domain => Location::Domain(value),
        LocationKind::App => Location::App(value),
        LocationKind::Device => Location::Device(value),
        LocationKind::Wifi => Location::Wifi(value),
        LocationKind::Other => Location::Other(value),
    }
}

fn copy_secret(secret: &str, clear_after: u64) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(secret)?;

    println!("Secret copied. Clipboard will be cleared in {clear_after} seconds.");
    std::thread::sleep(std::time::Duration::from_secs(clear_after));

    clipboard.set_text("")?;
    Ok(())
}
