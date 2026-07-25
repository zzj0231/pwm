# Week 3: Encryption, Secure Input And Clipboard

## 1. 本周目标

第三周把第二周的明文 JSON vault 升级成加密 vault，并补上主密码输入、查看密码、复制密码到剪贴板。

本周要完成：

- 设计加密 vault envelope。
- 使用 `Argon2id` 从主密码派生 32 字节加密 key。
- 使用 `XChaCha20-Poly1305` 加密和解密 vault JSON。
- 支持主密码输入显示模式：明文、星号掩码、完全隐藏。
- 实现 `show` 和 `copy` 命令。
- 使用 `arboard` 复制密码，并在延迟后清空剪贴板。

本周不做：

- 生物识别。
- 多设备同步。
- 自动填充。
- 复杂 keychain 集成。
- 完整安全审计。

原因是：第三周的重点不是把密码管理器做到商业级安全，而是建立正确的安全边界：主密码不保存，vault 文件不保存明文，CLI 不在不必要的时候打印 secret。

## 2. 如果是我来实现

我会在 `pwm-core` 里新增两个模块：

```text
crates/pwm-core/src/
  crypto.rs
  storage.rs
```

其中：

- `crypto.rs` 只负责密钥派生、加密、解密。
- `storage.rs` 只负责把加密 envelope 写入文件，或从文件读出并解密。
- `vault.rs` 仍然只处理业务操作：新增、搜索、匹配。
- `pwm-cli` 只负责获取主密码、调用 core、展示结果。

我不会让 CLI 直接调用 `chacha20poly1305` 或 `argon2`。原因是未来桌面端和手机端也需要复用相同加密逻辑。

推荐方向：

```text
pwm-cli
  -> ask master password
  -> pwm-core::storage::load_encrypted_vault
  -> pwm-core::crypto::decrypt_vault
  -> pwm-core::Vault
```

避免方向：

```text
pwm-cli
  -> serde_json
  -> argon2
  -> chacha20poly1305
  -> file
```

## 3. 你可以挑战我的点

你可以重点挑战这些设计：

- 第三周是否应该从明文 vault 自动迁移到加密 vault？
- 加密算法选 `XChaCha20-Poly1305` 还是 `AES-256-GCM`？
- `Argon2::default()` 是否足够，还是需要自定义参数？
- `show` 是否应该直接打印密码？
- `copy` 清空剪贴板是否应该恢复用户原剪贴板内容？
- envelope 里是否应该保存明文 metadata？

我的初始答案：

- 第三周先不做自动迁移，手动重新 init 测试即可，降低复杂度。
- 先选 `XChaCha20-Poly1305`，因为 24 字节 nonce 更宽松，适合文件加密场景。
- 学习阶段先用 `Argon2::default()`，后续再把参数写入 envelope。
- `show` 可以做，但需要明确这是调试/MVP 能力；默认更推荐 `copy`。
- `copy` 先清空剪贴板，不恢复旧内容；恢复旧内容会引入更多隐私和边界问题。
- envelope 里只保存解密必需的非敏感参数：版本、KDF、salt、nonce、ciphertext。

## 4. 本周 Rust 学习点

你会在代码里学到：

- 字符串和字节的区别：`String`、`&str`、`Vec<u8>`、`&[u8]`。
- 如何读 crate 文档并迁移到自己的项目。
- 如何把错误从第三方库转换为自己的 `PwmError`。
- `serde` 如何序列化二进制数据。
- 为什么 nonce 需要每次加密唯一。
- 为什么 salt 需要随机生成并保存。
- CLI 中如何读取主密码，以及明文、掩码、隐藏三种输入体验的取舍。
- 敏感数据为什么要避免日志、panic 和调试输出。

## 5. 第一步：添加依赖

延续第二周的 workspace 依赖管理方式：版本和 feature 统一放在根 `Cargo.toml`，具体 crate 只声明自己实际使用的依赖。

在这个项目里，推荐直接把第三方依赖登记在根 `Cargo.toml` 的 `[workspace.dependencies]`。这样版本只维护一份，子 crate 只写 `workspace = true`：

```toml
argon2 = "0.5"
arboard = "3"
base64 = "0.22"
chacha20poly1305 = { version = "0.10", features = ["std"] }
crossterm = "0.29.0"
rand_core = { version = "0.6", features = ["getrandom"] }
rpassword = "7"
zeroize = "1"
```

说明：`cargo add -p pwm-core ...` 会把依赖加到具体子包里，不符合这里“根目录统一管理版本”的目标。你当前 Cargo 版本也没有直接把依赖写入 `[workspace.dependencies]` 的 `cargo add` 参数，所以这里手动维护根 `Cargo.toml` 更清楚。

然后让具体 crate 只声明自己实际使用的 workspace 依赖。

`crates/pwm-core/Cargo.toml`：

```toml
[dependencies]
argon2 = { workspace = true }
base64 = { workspace = true }
chacha20poly1305 = { workspace = true }
rand_core = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
zeroize = { workspace = true }
```

`crates/pwm-cli/Cargo.toml`：

```toml
[dependencies]
arboard = { workspace = true }
clap = { workspace = true }
crossterm = { workspace = true }
pwm-core = { path = "../pwm-core" }
rpassword = { workspace = true }
```

说明：

- 第二周已经存在的 `serde`、`serde_json`、`thiserror`、`clap` 继续复用 workspace 版本。
- `argon2` 负责从主密码派生 key。
- `chacha20poly1305` 负责 AEAD 加密。
- `rand_core` 负责系统随机数。
- `base64` 用来把 salt、nonce、ciphertext 放进 JSON。
- `crossterm` 用来实现输入时显示 `*` 的掩码模式。
- `rpassword` 用来实现完全不回显的隐藏模式。
- `arboard` 用来操作系统剪贴板。

## 6. 第二步：扩展错误类型

目标：把加密、解密、密码错误纳入统一错误。

建议代码：

```rust
#[derive(Debug, thiserror::Error)]
pub enum PwmError {
    #[error("vault already exists: {0}")]
    VaultAlreadyExists(String),

    #[error("vault not found: {0}")]
    VaultNotFound(String),

    #[error("entry not found: {0}")]
    EntryNotFound(String),

    #[error("invalid master password or corrupted vault")]
    DecryptFailed,

    #[error("invalid vault format: {0}")]
    InvalidVaultFormat(String),

    #[error("io error")]
    Io(#[from] std::io::Error),

    #[error("json error")]
    Json(#[from] serde_json::Error),

    #[error("base64 error")]
    Base64(#[from] base64::DecodeError),

    #[error("argon2 error: {0}")]
    Argon2(argon2::Error),
}

impl From<argon2::Error> for PwmError {
    fn from(error: argon2::Error) -> Self {
        Self::Argon2(error)
    }
}

pub type PwmResult<T> = Result<T, PwmError>;
```

注意：

- 不要把错误密码和 vault 损坏区分得太细。对用户可以统一提示“无法解锁”。
- 不要在错误信息里带上主密码、secret 或明文 vault。
- `argon2::Error` 没有实现 `std::error::Error`，不能写成 `Argon2(#[from] argon2::Error)`；这里手写 `From<argon2::Error>`，仍然可以在调用 `Argon2::hash_password_into(...)` 时使用 `?`。

## 7. 第三步：设计加密 envelope

目标：vault 文件仍然是 JSON，但里面不再存明文条目。

建议代码：

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedVault {
    pub version: u32,
    pub kdf: KdfConfig,
    pub cipher: CipherConfig,
    pub salt: String,
    pub nonce: String,
    pub ciphertext: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdfConfig {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CipherConfig {
    pub name: String,
}
```

示例 vault 文件：

```json
{
  "version": 1,
  "kdf": {
    "name": "argon2id"
  },
  "cipher": {
    "name": "xchacha20poly1305"
  },
  "salt": "...base64...",
  "nonce": "...base64...",
  "ciphertext": "...base64..."
}
```

为什么 envelope 是明文：

- 解密前必须知道 salt 和 nonce。
- `kdf.name` 和 `cipher.name` 方便未来升级格式。
- 真正敏感的是 ciphertext 解密后的 vault 内容。

## 8. 第四步：实现 crypto.rs

目标：输入 `Vault + master_password`，输出 `EncryptedVault`；反过来也能解密。

建议代码：

```rust
use argon2::Argon2;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    XChaCha20Poly1305,
};
use rand_core::RngCore;

use crate::error::{PwmError, PwmResult};
use crate::vault::Vault;

use super::envelope::{CipherConfig, EncryptedVault, KdfConfig};

const VAULT_VERSION: u32 = 1;
const SALT_LEN: usize = 16;
const KEY_LEN: usize = 32;

pub fn encrypt_vault(vault: &Vault, master_password: &str) -> PwmResult<EncryptedVault> {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);

    let key = derive_key(master_password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(&key)
        .map_err(|_| PwmError::InvalidVaultFormat("invalid key length".to_string()))?;

    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let plaintext = serde_json::to_vec(vault)?;
    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_ref())
        .map_err(|_| PwmError::DecryptFailed)?;

    Ok(EncryptedVault {
        version: VAULT_VERSION,
        kdf: KdfConfig {
            name: "argon2id".to_string(),
        },
        cipher: CipherConfig {
            name: "xchacha20poly1305".to_string(),
        },
        salt: STANDARD.encode(salt),
        nonce: STANDARD.encode(nonce),
        ciphertext: STANDARD.encode(ciphertext),
    })
}

pub fn decrypt_vault(
    encrypted: &EncryptedVault,
    master_password: &str,
) -> PwmResult<Vault> {
    if encrypted.version != VAULT_VERSION {
        return Err(PwmError::InvalidVaultFormat(format!(
            "unsupported version {}",
            encrypted.version
        )));
    }

    let salt = STANDARD.decode(&encrypted.salt)?;
    let nonce = STANDARD.decode(&encrypted.nonce)?;
    let ciphertext = STANDARD.decode(&encrypted.ciphertext)?;

    let key = derive_key(master_password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(&key)
        .map_err(|_| PwmError::InvalidVaultFormat("invalid key length".to_string()))?;

    let plaintext = cipher
        .decrypt(nonce.as_slice().into(), ciphertext.as_ref())
        .map_err(|_| PwmError::DecryptFailed)?;

    let vault = serde_json::from_slice(&plaintext)?;
    Ok(vault)
}

fn derive_key(master_password: &str, salt: &[u8]) -> PwmResult<[u8; KEY_LEN]> {
    let mut key = [0u8; KEY_LEN];
    Argon2::default().hash_password_into(master_password.as_bytes(), salt, &mut key)?;
    Ok(key)
}
```

这里有一个值得你挑战的细节：

- `nonce.as_slice().into()` 对新手不直观。
- 如果你觉得可读性差，可以改成显式校验 nonce 长度，再使用 `XNonce::from_slice`。

更啰嗦但更清晰的写法：

```rust
use chacha20poly1305::XNonce;

if nonce.len() != 24 {
    return Err(PwmError::InvalidVaultFormat(
        "invalid nonce length".to_string(),
    ));
}

let nonce = XNonce::from_slice(&nonce);
let plaintext = cipher
    .decrypt(nonce, ciphertext.as_ref())
    .map_err(|_| PwmError::DecryptFailed)?;
```

## 9. 第五步：改造 storage.rs

目标：`storage.rs` 不再读写明文 vault，而是读写加密 envelope。

建议代码：

```rust
use std::fs;
use std::path::Path;

use crate::crypto::{decrypt_vault, encrypt_vault};
use crate::envelope::EncryptedVault;
use crate::error::{PwmError, PwmResult};
use crate::vault::Vault;

pub fn init_encrypted_vault(
    path: impl AsRef<Path>,
    master_password: &str,
) -> PwmResult<()> {
    let path = path.as_ref();

    if path.exists() {
        return Err(PwmError::VaultAlreadyExists(path.display().to_string()));
    }

    save_encrypted_vault(path, &Vault::new(), master_password)
}

pub fn load_encrypted_vault(
    path: impl AsRef<Path>,
    master_password: &str,
) -> PwmResult<Vault> {
    let path = path.as_ref();

    if !path.exists() {
        return Err(PwmError::VaultNotFound(path.display().to_string()));
    }

    let content = fs::read_to_string(path)?;
    let encrypted: EncryptedVault = serde_json::from_str(&content)?;

    decrypt_vault(&encrypted, master_password)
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
```

第一版可接受的取舍：

- 每次保存都会重新生成 salt 和 nonce。
- 这会导致整个 vault 文件变化，但对 MVP 没问题。
- 后续做同步时，再考虑 entry 级别加密或增量同步。

## 10. 第六步：整理 lib.rs

建议代码：

```rust
pub mod crypto;
pub mod envelope;
pub mod error;
pub mod model;
pub mod storage;
pub mod vault;

pub use error::{PwmError, PwmResult};
pub use model::{EntryId, Location, PasswordEntry, Secret};
pub use storage::{
    init_encrypted_vault, load_encrypted_vault, save_encrypted_vault,
};
pub use vault::Vault;

pub const APP_NAME: &str = "pwm";
```

## 11. 第七步：CLI 输入主密码

目标：

- 所有需要读取 vault 的命令都要求输入主密码。
- `init` 初始化新 vault 时要求输入两次，避免手误。
- 普通命令只输入一次。
- 密码显示方式做成可配置：默认明文显示，后续配置文件可以切到星号掩码或完全隐藏。

先给 CLI 增加一个全局参数：

```rust
#[arg(long, value_enum, default_value = "visible")]
password_display: PasswordDisplayMode,
```

建议显示模式：

```rust
#[derive(Debug, Clone, Copy, ValueEnum)]
enum PasswordDisplayMode {
    Visible,
    Masked,
    Hidden,
}
```

含义：

- `visible`：显示真实输入，适合学习和调试。
- `masked`：显示 `*`，不显示真实密码，但会暴露密码长度。
- `hidden`：完全不回显，连长度也不暴露。

建议辅助函数分两层：业务入口区分“是否确认”，底层根据显示模式读取密码。

```rust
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

fn ask_master_password(
    display: PasswordDisplayMode,
) -> Result<String, Box<dyn std::error::Error>> {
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
```

底层读取可以按模式分发：

```rust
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
```

其中 `masked` 不能靠 `rpassword::prompt_password` 实现，因为它是完全不回显。要显示 `*`，需要用 `crossterm` 逐个读取按键：普通字符加入密码并打印 `*`，Backspace 删除一个字符并擦掉一个 `*`，Enter 结束输入。

然后在 `main()` 里先取出显示模式：

```rust
let cli = Cli::parse();
let password_display = cli.password_display;
```

更推荐的边界：

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    run(cli)?;
    Ok(())
}
```

这样 `pwm-core` 仍然保持纯净，CLI 自己处理用户输入相关错误。

接下来把 `main.rs` 里第二周留下的明文 vault 调用替换成加密版本。核心变化是：

- `init_vault` 改成 `init_encrypted_vault`。
- `load_vault` 改成 `load_encrypted_vault`。
- `save_vault` 改成 `save_encrypted_vault`。
- 需要读取或写入 vault 的命令，都先询问主密码。

先确认 import 使用的是加密 storage 函数：

```rust
use pwm_core::{
    init_encrypted_vault, load_encrypted_vault, save_encrypted_vault,
    Location, PasswordEntry, Secret,
};
```

然后把 `match cli.command` 里的旧逻辑改成：

```rust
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
        let master_password = ask_master_password(password_display)?;
        let vault = load_encrypted_vault(&cli.vault, &master_password)?;

        let matches = vault.search(&title);
        if matches.is_empty() {
            println!("No entry found: {title}");
            return Ok(());
        }

        for entry in matches {
            println!("Title: {}", entry.title);
            println!("Secret: {}", entry.secret.expose());
            println!("Tags: {}", entry.tags.join(", "));
        }
    }
}
```

## 12. 第八步：新增 show 命令

第二周可能已有 `list/search/match`，第三周补 `show`。

建议命令：

```rust
Show {
    title: String,
}
```

建议逻辑：

```rust
Command::Show { title } => {
    let master_password = ask_master_password(password_display)?;
    let vault = load_encrypted_vault(&cli.vault, &master_password)?;

    let matches = vault.search(&title);
    if matches.is_empty() {
        println!("No entry found: {title}");
        return Ok(());
    }

    for entry in matches {
        println!("Title: {}", entry.title);
        println!("Secret: {}", entry.secret.expose());
        println!("Tags: {}", entry.tags.join(", "));
    }
}
```

这里我接受 `show` 打印密码，是为了 MVP 学习和调试。但你应该知道真实产品默认更推荐 `copy`，减少明文出现在终端历史、录屏或日志里的机会。

## 13. 第九步：新增 copy 命令

建议命令：

```rust
Copy {
    title: String,

    #[arg(long, default_value_t = 30)]
    clear_after: u64,
}
```

建议辅助函数：

```rust
use std::{thread, time::Duration};

fn copy_secret(secret: &str, clear_after_secs: u64) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(secret.to_string())?;

    println!("Secret copied. Clipboard will be cleared in {clear_after_secs} seconds.");
    thread::sleep(Duration::from_secs(clear_after_secs));

    clipboard.clear()?;
    println!("Clipboard cleared.");

    Ok(())
}
```

建议逻辑：

```rust
Command::Copy { title, clear_after } => {
    let master_password = ask_master_password(password_display)?;
    let vault = load_encrypted_vault(&cli.vault, &master_password)?;

    let matches = vault.search(&title);
    if matches.is_empty() {
        println!("No entry found: {title}");
        return Ok(());
    }

    let entry = matches[0];
    copy_secret(entry.secret.expose(), clear_after)?;
}
```

注意：

- 这会阻塞当前 CLI 进程。
- 对 MVP 可以接受。
- 后续桌面端可以改为后台 timer。
- 如果 `search` 匹配到多个 entry，MVP 先复制第一个；后续可以新增按 `id` 复制，或让 `copy` 使用精确标题匹配。

## 14. 第十步：手动验收

初始化加密 vault：

```bash
cargo run -p pwm-cli -- init
```

如果想测试星号掩码输入：

```bash
cargo run -p pwm-cli -- --password-display masked init
```

如果想测试完全不回显：

```bash
cargo run -p pwm-cli -- --password-display hidden list
```

添加 GitHub 私人账号：

```powershell
cargo run -p pwm-cli -- add `
  --title "GitHub 私人账号" `
  --secret "private-secret" `
  --location-kind domain `
  --location "github.com" `
  --tag "私人"
```

添加 GitHub 公司账号：

```powershell
cargo run -p pwm-cli -- add `
  --title "GitHub 公司账号" `
  --secret "work-secret" `
  --location-kind domain `
  --location "github.com" `
  --tag "工作"
```

匹配：

```bash
cargo run -p pwm-cli -- match github.com
```

查看：

```bash
cargo run -p pwm-cli -- show "GitHub 私人账号"
```

复制：

```bash
cargo run -p pwm-cli -- copy "GitHub 私人账号" --clear-after 10
```

检查 vault 文件不包含明文：

```powershell
Select-String -Path .\pwm.vault.json -Pattern "private-secret","GitHub 私人账号","github.com"
```

预期：不应该搜到这些明文。

## 15. 本周测试建议

第三周至少补这些测试：

- 正确主密码可以解密。
- 错误主密码无法解密。
- 加密后的 ciphertext 不包含明文。
- 加密再解密后 entry 数量一致。
- 不支持的 vault version 会报错。

测试方向示例：

```rust
#[test]
fn can_encrypt_and_decrypt_vault() {
    let mut vault = Vault::new();
    vault.add_entry(sample_entry());

    let encrypted = encrypt_vault(&vault, "master-password").unwrap();
    let decrypted = decrypt_vault(&encrypted, "master-password").unwrap();

    assert_eq!(decrypted.entries().len(), 1);
}

#[test]
fn wrong_password_cannot_decrypt_vault() {
    let encrypted = encrypt_vault(&Vault::new(), "right-password").unwrap();
    let result = decrypt_vault(&encrypted, "wrong-password");

    assert!(result.is_err());
}
```

## 16. 本周完成标准

你完成第三周后，应该能做到：

- 解释 salt、nonce、key、ciphertext 各自是什么。
- 解释为什么主密码不能直接当加密 key。
- 看懂 `Argon2::hash_password_into` 的作用。
- 看懂 `XChaCha20Poly1305::encrypt/decrypt` 的输入输出。
- 能把 vault 文件从明文 JSON 改造成加密 envelope。
- 能让 CLI 通过主密码解锁 vault。

验收命令：

```bash
cargo test --workspace
cargo run -p pwm-cli -- init
cargo run -p pwm-cli -- add
cargo run -p pwm-cli -- show "GitHub 私人账号"
cargo run -p pwm-cli -- copy "GitHub 私人账号" --clear-after 10
```

## 17. 学习记录建议

完成后建议写两篇：

```text
docs/learning/0004-argon2-and-key-derivation.md
docs/learning/0005-xchacha20poly1305-vault-encryption.md
```

每篇只记录三件事：

```text
1. 我今天学到的 Rust 概念是什么？
2. 它在 pwm 项目里解决了什么问题？
3. 我以后容易忘的点是什么？
```
