use clap::ValueEnum;
use crossterm::{
    event::{Event, KeyCode, KeyEventKind, KeyModifiers, read},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use serde::{Deserialize, Serialize};
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum PasswordDisplayMode {
    Visible,
    Masked,
    Hidden,
}

impl PasswordDisplayMode {
    pub fn as_str(self) -> &'static str {
        match self {
            PasswordDisplayMode::Visible => "visible",
            PasswordDisplayMode::Masked => "masked",
            PasswordDisplayMode::Hidden => "hidden",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PasswordPromptOptions {
    pub display: PasswordDisplayMode,
    pub confirm: bool,
}

struct RawModeGuard;

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

impl Default for PasswordPromptOptions {
    fn default() -> Self {
        Self {
            display: PasswordDisplayMode::Visible,
            confirm: false,
        }
    }
}

pub fn ask_master_password(
    display: PasswordDisplayMode,
) -> Result<String, Box<dyn std::error::Error>> {
    ask_password(PasswordPromptOptions {
        display,
        ..PasswordPromptOptions::default()
    })
}

pub fn ask_new_master_password(
    display: PasswordDisplayMode,
) -> Result<String, Box<dyn std::error::Error>> {
    ask_password(PasswordPromptOptions {
        display,
        confirm: true,
        ..PasswordPromptOptions::default()
    })
}

pub fn ask_password(options: PasswordPromptOptions) -> Result<String, Box<dyn std::error::Error>> {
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

pub fn read_password(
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
