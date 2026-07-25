use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EncryptedVault {
    pub version: u32,
    pub salt: String,
    pub nonce: String,
    pub kdf: KdfConfig,
    pub cipher: CipherConfig,
    pub ciphertxt: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KdfConfig {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CipherConfig {
    pub name: String,
}
