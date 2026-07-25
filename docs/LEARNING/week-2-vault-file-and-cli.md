# Week 2: Vault File And CLI

## 1. 本周目标

第二周目标是把第一周的内存模型变成一个真正可用的 CLI 小工具。

本周要完成：

- 使用 JSON 保存 vault 文件。
- 用 `serde` 序列化和反序列化模型。
- 用 `uuid` 生成真实 `entry_id`。
- 用 `chrono` 记录创建和更新时间。
- 用 `clap` 建立 CLI 子命令。
- 实现 `init`、`add`、`list`、`search`、`match`。

本周仍然不做：

- vault 加密。
- 主密码。
- 剪贴板。
- 自动清理敏感内存。

原因是：先让完整数据流跑通，再加密。否则你会同时调试 CLI、文件 IO、serde、加密和主密码，问题定位会很痛苦。

## 2. 如果是我来实现

我会在第二周把项目拆成下面几个核心文件：

```text
crates/pwm-core/src/
  lib.rs
  error.rs
  model.rs
  storage.rs
  vault.rs

crates/pwm-cli/src/
  main.rs
```

职责：

- `error.rs`：统一 core 错误。
- `model.rs`：领域模型，补上 serde、uuid、chrono。
- `vault.rs`：内存操作，继续负责新增、搜索、匹配。
- `storage.rs`：文件读写，只负责把 vault 保存到磁盘或从磁盘加载。
- `main.rs`：CLI 参数解析和命令分发。

我不会让 CLI 直接读写 JSON，因为这会让未来桌面端和手机端没法复用。

正确方向：

```text
pwm-cli -> pwm-core::storage -> pwm-core::vault/model
```

避免方向：

```text
pwm-cli -> serde_json -> vault file
```

## 3. 你可以挑战我的点

你可以重点挑战这些设计：

- 第二周是否应该直接做加密？
- vault 文件默认放在哪里？
- `add` 是否应该做完整交互式引导？
- `PasswordEntry` 是否需要 `created_at` 和 `updated_at`？
- 错误处理是否需要 `thiserror`，还是先用 `Box<dyn Error>`？
- JSON 是否适合长期 vault 格式？

我的初始答案：

- 第二周不做加密，第三周再做。
- 默认先用当前目录下的 `pwm.vault.json`，方便学习和调试；第 4 周再补配置文件，让 CLI 可以自动读取固定 vault 路径。
- `add` 第二周可以先用命令参数，交互式引导可以随后增强。
- `created_at` 和 `updated_at` 第二周就应该加，为未来同步做准备。
- 推荐使用 `thiserror`，能更早建立清晰错误边界。
- JSON 适合 MVP 学习和调试，后续加密后外层是密文 envelope。

## 4. 本周 Rust 学习点

你会在代码里学到：

- `serde` 的 `Serialize` 和 `Deserialize`。
- `uuid` 生成唯一 ID。
- `chrono` 处理时间。
- `clap` 建立子命令。
- `std::fs` 读写文件。
- `Path` 和 `PathBuf`。
- `Result<T, E>` 和 `?`。
- 自定义错误类型。
- library crate 和 binary crate 的职责边界。

## 5. 第一步：添加依赖

根 workspace 不只管理成员，也可以统一管理公共依赖版本。

但要注意：`[workspace.dependencies]` 只是把版本和 feature 放到根部统一维护，不会自动把依赖注入到每个 crate。每个 crate 仍然需要在自己的 `[dependencies]` 里声明“我实际使用了哪些依赖”。

`Cargo.toml`：

```toml
[workspace]
members = [
    "crates/pwm-core",
    "crates/pwm-cli",
]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
authors = ["zhijiang.zhao"]

[workspace.dependencies]
chrono = { version = "0.4", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
uuid = { version = "1", features = ["v4", "serde"] }
clap = { version = "4", features = ["derive"] }
```

`crates/pwm-core/Cargo.toml`：

```toml
[package]
name = "pwm-core"
version = { workspace = true }
edition = { workspace = true }
authors = { workspace = true }

[dependencies]
chrono = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
uuid = { workspace = true }
```

`crates/pwm-cli/Cargo.toml`：

```toml
[package]
name = "pwm-cli"
version = { workspace = true }
edition = { workspace = true }
authors = { workspace = true }

[dependencies]
clap = { workspace = true }
pwm-core = { path = "../pwm-core" }
```

说明：

- 版本号不用死记，实际开发时可以用 `cargo add` 添加，再整理到 `[workspace.dependencies]`。
- 根 workspace 统一版本，具体 crate 只声明自己实际使用的依赖。
- `chrono` 开启 `serde` 是为了时间字段能进 JSON。
- `uuid` 开启 `v4` 是为了生成随机 ID，开启 `serde` 是为了序列化。

## 6. 第二步：实现 error.rs

目标：让 core 有统一错误类型。

建议代码：

```rust
use std::io;

#[derive(Debug, thiserror::Error)]
pub enum PwmError {
    #[error("vault already exists: {0}")]
    VaultAlreadyExists(String),

    #[error("vault not found: {0}")]
    VaultNotFound(String),

    #[error("entry not found: {0}")]
    EntryNotFound(String),

    #[error("invalid vault format: {0}")]
    InvalidVaultFormat(String),

    #[error("io error")]
    Io(#[from] io::Error),

    #[error("json error")]
    Json(#[from] serde_json::Error),


}

pub type PwmResult<T> = Result<T, PwmError>;
```

为什么不用 `Box<dyn Error>`：

- 自定义错误更容易测试。
- CLI 可以根据错误类型给出不同提示。
- 后续加密错误、主密码错误可以继续扩展。

## 7. 第三步：升级 model.rs

目标：让模型可以序列化，并补上真实 ID 和时间。

建议代码：

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryId(Uuid);

impl EntryId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for EntryId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Location {
    Domain(String),
    App(String),
    Device(String),
    Wifi(String),
    Other(String),
}

impl Location {
    pub fn value(&self) -> &str {
        match self {
            Location::Domain(value)
            | Location::App(value)
            | Location::Device(value)
            | Location::Wifi(value)
            | Location::Other(value) => value,
        }
    }

    pub fn matches(&self, keyword: &str) -> bool {
        contains_ignore_case(self.value(), keyword)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordEntry {
    pub id: EntryId,
    pub title: String,
    pub secret: Secret,
    pub locations: Vec<Location>,
    pub tags: Vec<String>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PasswordEntry {
    pub fn new(
        title: impl Into<String>,
        secret: Secret,
        locations: Vec<Location>,
        tags: Vec<String>,
        note: Option<String>,
    ) -> Self {
        let now = Utc::now();

        Self {
            id: EntryId::new(),
            title: title.into(),
            secret,
            locations,
            tags,
            note,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn matches_keyword(&self, keyword: &str) -> bool {
        contains_ignore_case(&self.title, keyword)
            || self.tags.iter().any(|tag| contains_ignore_case(tag, keyword))
            || self.locations.iter().any(|location| location.matches(keyword))
    }

    pub fn matches_location(&self, keyword: &str) -> bool {
        self.locations
            .iter()
            .any(|location| location.matches(keyword))
    }
}

fn contains_ignore_case(value: &str, keyword: &str) -> bool {
    value.to_lowercase().contains(&keyword.to_lowercase())
}
```

和第一周相比的变化：

- `EntryId` 从 `String` 改成 `Uuid`。
- `PasswordEntry::new` 不再由外部传 ID。
- 增加 `created_at` 和 `updated_at`。
- 所有需要保存的类型都 derive `Serialize` / `Deserialize`。

## 8. 第四步：调整 vault.rs

目标：让 vault 自身也能序列化。

建议代码：

```rust
use serde::{Deserialize, Serialize};

use crate::model::{EntryId, PasswordEntry};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Vault {
    entries: Vec<PasswordEntry>,
}

impl Vault {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entry(&mut self, entry: PasswordEntry) {
        self.entries.push(entry);
    }

    pub fn entries(&self) -> &[PasswordEntry] {
        &self.entries
    }

    pub fn find_by_id(&self, id: &EntryId) -> Option<&PasswordEntry> {
        self.entries.iter().find(|entry| &entry.id == id)
    }

    pub fn search(&self, keyword: &str) -> Vec<&PasswordEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.matches_keyword(keyword))
            .collect()
    }

    pub fn match_location(&self, keyword: &str) -> Vec<&PasswordEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.matches_location(keyword))
            .collect()
    }
}
```

这里保持了第一周的接口，说明我们的演进没有破坏核心业务思路。

## 9. 第五步：实现 storage.rs

目标：把 vault 存成 JSON 文件。

建议代码：

```rust
use std::fs;
use std::path::Path;

use crate::error::{PwmError, PwmResult};
use crate::vault::Vault;

pub fn init_vault(path: impl AsRef<Path>) -> PwmResult<()> {
    let path = path.as_ref();

    if path.exists() {
        return Err(PwmError::VaultAlreadyExists(
            path.display().to_string(),
        ));
    }

    save_vault(path, &Vault::new())
}

pub fn load_vault(path: impl AsRef<Path>) -> PwmResult<Vault> {
    let path = path.as_ref();

    if !path.exists() {
        return Err(PwmError::VaultNotFound(path.display().to_string()));
    }

    let content = fs::read_to_string(path)?;
    let vault = serde_json::from_str(&content)?;

    Ok(vault)
}

pub fn save_vault(path: impl AsRef<Path>, vault: &Vault) -> PwmResult<()> {
    let content = serde_json::to_string_pretty(vault)?;
    fs::write(path, content)?;
    Ok(())
}
```

设计重点：

- `storage.rs` 不知道 CLI 参数。
- `storage.rs` 不关心用户想添加什么密码。
- 它只负责 init/load/save。
- 第三周加密时，主要改这里和新增 crypto 模块。

## 10. 第六步：整理 lib.rs

建议代码：

```rust
pub mod error;
pub mod model;
pub mod storage;
pub mod vault;

pub use error::{PwmError, PwmResult};
pub use model::{EntryId, Location, PasswordEntry, Secret};
pub use storage::{init_vault, load_vault, save_vault};
pub use vault::Vault;

pub const APP_NAME: &str = "pwm";
```

## 11. 第七步：实现 CLI

第二周先用参数式 CLI，后续再做交互式引导。

建议代码：

```rust
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use pwm_core::{
    init_vault, load_vault, save_vault, Location, PasswordEntry, PwmResult, Secret,
};

const DEFAULT_VAULT_PATH: &str = "pwm.vault.json";

#[derive(Debug, Parser)]
#[command(name = "pwm")]
#[command(about = "A local-first password manager")]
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
            println!("Initialized vault: {}", cli.vault.display());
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
```

为什么第二周先不用交互式：

- 参数式 CLI 更容易测试。
- 更容易在 README 里给出可复制命令。
- 第三周加入主密码后，再统一设计交互输入。

## 12. 第八步：手动验收

初始化 vault：

```bash
cargo run -p pwm-cli -- init
```

添加 GitHub 私人账号：

```bash
cargo run -p pwm-cli -- add \
  --title "GitHub 私人账号" \
  --secret "private-secret" \
  --location-kind domain \
  --location "github.com" \
  --tag "私人"
```

Windows PowerShell 可以写成：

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

列出条目：

```bash
cargo run -p pwm-cli -- list
```

搜索：

```bash
cargo run -p pwm-cli -- search github
```

匹配位置：

```bash
cargo run -p pwm-cli -- match github.com
```

预期 `match github.com` 返回：

```text
- GitHub 私人账号
- GitHub 公司账号
```

## 13. 本周测试建议

第二周测试重点：

- 空 vault 可以序列化和反序列化。
- 添加条目后保存，再加载，数据仍然存在。
- `init_vault` 遇到已有文件会报错。
- `load_vault` 遇到不存在文件会报错。

可以先在 `storage.rs` 写测试。

测试方向示例：

```rust
#[test]
fn can_save_and_load_vault() {
    // 1. 创建临时文件路径
    // 2. 创建 vault 并添加 entry
    // 3. save_vault
    // 4. load_vault
    // 5. assert entry count
}
```

这里可以使用 `tempfile` crate，但如果你想减少依赖，也可以先用 `std::env::temp_dir()` 拼一个测试文件路径。

## 14. 本周完成标准

你完成第二周后，应该能做到：

- 解释什么是序列化和反序列化。
- 看懂 `Serialize` / `Deserialize` derive。
- 能用 `clap` 建一个有子命令的 CLI。
- 能用 `Result` 和 `?` 组织错误传播。
- 能把业务逻辑留在 `pwm-core`，让 `pwm-cli` 只做入口。

验收命令：

```bash
cargo check --workspace
cargo test --workspace
cargo run -p pwm-cli -- --help
```

业务验收：

```text
1. init 能创建 vault 文件
2. add 能写入密码条目
3. list 能列出条目
4. search 能按名称、标签、适用位置搜索
5. match github.com 能返回多个候选密码
```

## 15. 学习记录建议

完成后建议写两篇：

```text
docs/learning/0002-serde-and-vault-format.md
docs/learning/0003-clap-and-cli-design.md
```

每篇只记录三件事：

```text
1. 我今天学到的 Rust 概念是什么？
2. 它在 pwm 项目里解决了什么问题？
3. 我以后容易忘的点是什么？
```

## 16. 进入第三周前的确认点

第三周会做加密，所以进入第三周前请确认：

- JSON vault 的结构你能看懂。
- `pwm-core` 和 `pwm-cli` 的职责边界你认可。
- `storage.rs` 是唯一读写 vault 文件的地方。
- CLI 命令已经能完成完整的明文 MVP 流程。

如果这些没有达成，不建议直接进入加密。加密会放大已有设计问题。
