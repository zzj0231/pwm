use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use pwm_core::{Location, PasswordEntry, PwmResult, Secret, init_vault, load_vault, save_vault};
const DEFAULT_VAULT_PATH: &str = "pwm.vault.json";

#[derive(Debug, Parser)]
#[command(name = "pwm")]
#[command(about = "A local password manager")]
struct Cli {
    #[arg(long, default_value = DEFAULT_VAULT_PATH)]
    vault: PathBuf,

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
}

#[derive(Debug, Clone, ValueEnum)]
enum LocationKind {
    Domain,
    App,
    Device,
    Wifi,
    Other,
}

fn main() -> PwmResult<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Init => {
            init_vault(&cli.vault)?;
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
            let mut vault = load_vault(&cli.vault)?;
            let entry = PasswordEntry::new(
                title,
                Secret::new(secret),
                vec![to_location(location_kind, location)],
                tag,
                note,
            );

            println!("Added entry: {}", entry.title);

            vault.add_entry(entry);
            save_vault(&cli.vault, &vault)?;
        }

        Command::List => {
            let vault = load_vault(&cli.vault)?;

            for entry in vault.entries() {
                println!("- {}", entry.title);
            }
        }
        Command::Search { keyword } => {
            let vault = load_vault(&cli.vault)?;

            for entry in vault.search(&keyword) {
                println!("- {}", entry.title);
            }
        }
        Command::Match { location } => {
            let vault = load_vault(&cli.vault)?;

            for entry in vault.match_location(&location) {
                println!("- {}", entry.title);
            }
        }
    }

    Ok(())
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
