pub mod crypto;
pub mod envelope;
pub mod error;
pub mod model;
pub mod storgae;
pub mod vault;

pub use error::{PwmError, PwmResult};
pub use model::{EntryId, Location, PasswordEntry, Secret};
pub use storgae::{init_encrypted_vault, load_encrypted_vault, save_encrypted_vault};
pub use vault::Vault;

pub const APP_NAME: &str = "pwm";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_app_name() {
        assert_eq!(APP_NAME, "pwm");
    }
}
