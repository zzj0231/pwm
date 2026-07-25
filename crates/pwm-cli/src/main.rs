use clap::{Parser, Subcommand, ValueEnum};
use crossterm::{
    event::{Event, KeyCode, KeyEventKind, KeyModifiers, read},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use std::{
    io::{self, Write},
    path::PathBuf,
};

use pwm_core::{
    Location, PasswordEntry, Secret, init_encrypted_vault, load_encrypted_vault,
    save_encrypted_vault,
};

const DEFAULT_VAULT_PATH: &str = "pwm.vault.json";

#[derive(Debug, Parser)]
#[command(name = "pwm")]
#[command(about = "A local password manager")]
struct Cli {
    #[arg(long, default_value = DEFAULT_VAULT_PATH)]
    vault: PathBuf,

    #[arg(long, value_enum, default_value = "visible")]
    password_display: PasswordDisplayMode,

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
}

#[derive(Debug, Clone, ValueEnum)]
enum LocationKind {
    Domain,
    App,
    Device,
    Wifi,
    Other,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum PasswordDisplayMode {
    Visible,
    Masked,
    Hidden,
}

#[derive(Debug, Clone, Copy)]
struct PasswordPromptOptions {
    display: PasswordDisplayMode,
    confirm: bool,
}

impl Default for PasswordPromptOptions {
    fn default() -> Self {
        Self {
            display: PasswordDisplayMode::Visible,
            confirm: false,
        }
    }
}

fn ask_master_password(display: PasswordDisplayMode) -> Result<String, Box<dyn std::error::Error>> {
    ask_password(PasswordPromptOptions {
        display,
        ..PasswordPromptOptions::default()
    })
}

fn ask_new_master_password(
    display: PasswordDisplayMode,
) -> Result<String, Box<dyn std::error::Error>> {
    ask_password(PasswordPromptOptions {
        display,
        confirm: true,
        ..PasswordPromptOptions::default()
    })
}

fn ask_password(options: PasswordPromptOptions) -> Result<String, Box<dyn std::error::Error>> {
    let password = read_password("Master password: ", options.display)?;

    if !options.confirm {
        return Ok(password);
    }

    let confirm = read_password("Confirm master password: ", options.display)?;

    if password != confirm {
        return Err("master passwords do not match".into());
    }

    Ok(password)
}

fn read_password(
    prompt: &str,
    display: PasswordDisplayMode,
) -> Result<String, Box<dyn std::error::Error>> {
    match display {
        PasswordDisplayMode::Visible => read_visible_password(prompt),
        PasswordDisplayMode::Masked => read_masked_password(prompt),
        PasswordDisplayMode::Hidden => Ok(rpassword::prompt_password(prompt)?),
    }
}

fn read_visible_password(prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut password = String::new();
    io::stdin().read_line(&mut password)?;

    Ok(password.trim_end_matches(['\r', '\n']).to_string())
}

fn read_masked_password(prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    print!("{prompt}");
    io::stdout().flush()?;

    enable_raw_mode()?;
    let _raw_mode = RawModeGuard;

    let mut password = String::new();

    loop {
        let Event::Key(event) = read()? else {
            continue;
        };

        if event.kind != KeyEventKind::Press {
            continue;
        }

        match event.code {
            KeyCode::Enter => {
                println!();
                break;
            }
            KeyCode::Char('c') if event.modifiers.contains(KeyModifiers::CONTROL) => {
                println!();
                return Err(
                    io::Error::new(io::ErrorKind::Interrupted, "password input cancelled").into(),
                );
            }
            KeyCode::Char(ch) => {
                password.push(ch);
                print!("*");
                io::stdout().flush()?; // 刷新缓冲区，将 * 显示出来
            }
            KeyCode::Backspace => {
                if password.pop().is_some() {
                    print!("\x08 \x08");
                    io::stdout().flush()?;
                }
            }
            _ => {}
        }
    }

    Ok(password)
}

struct RawModeGuard;

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let password_display = cli.password_display;

    match cli.command {
        Command::Init => {
            let master_password = ask_new_master_password(password_display)?;
            init_encrypted_vault(&cli.vault, &master_password)?;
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
            let mut vault = load_encrypted_vault(&cli.vault, &master_password)?;
            let entry = PasswordEntry::new(
                title,
                Secret::new(secret),
                vec![to_location(location_kind, location)],
                tag,
                note,
            );

            println!("Added entry: {}", entry.title);

            vault.add_entry(entry);
            save_encrypted_vault(&cli.vault, &vault, &master_password)?;
        }

        Command::List => {
            let master_password = ask_master_password(password_display)?;
            let vault = load_encrypted_vault(&cli.vault, &master_password)?;

            for entry in vault.entries() {
                println!("- {}", entry.title);
            }
        }
        Command::Search { keyword } => {
            let master_password = ask_master_password(password_display)?;
            let vault = load_encrypted_vault(&cli.vault, &master_password)?;

            for entry in vault.search(&keyword) {
                println!("- {}", entry.title);
            }
        }
        Command::Match { location } => {
            let master_password = ask_master_password(password_display)?;
            let vault = load_encrypted_vault(&cli.vault, &master_password)?;

            for entry in vault.match_location(&location) {
                println!("- {}", entry.title);
            }
        }

        Command::Show { title } => {
            let password = ask_master_password(password_display)?;
            let vault = load_encrypted_vault(&cli.vault, &password)?;

            let matches = vault.search(&title);
            if matches.is_empty() {
                println!("No entry found for title: {}", title);
                return Ok(());
            }

            for entry in matches {
                println!("Title: {}", entry.title);
                println!("Secret: {}", entry.secret.expose());
                println!("Tags: {}", entry.tags.join(", "));
            }
        }
        Command::Copy { title, clear_after } => {
            let master_password = ask_master_password(password_display)?;
            let vault = load_encrypted_vault(&cli.vault, &master_password)?;
            let matches = vault.search(&title);
            if matches.is_empty() {
                println!("No entry found for title: {}", title);
                return Ok(());
            }

            let entry = matches[0];
            copy_secret(&entry.secret.expose(), clear_after)?;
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

fn copy_secret(secret: &str, clear_after: u64) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(secret)?;

    println!("Secret copied. Clipboard will be cleared in {clear_after} seconds.");
    std::thread::sleep(std::time::Duration::from_secs(clear_after));

    clipboard.set_text("")?;
    Ok(())
}
