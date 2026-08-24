# Week 4: MVP Polish, Testing And API Boundaries

## 1. 本周目标

第四周把前三周做出的功能整理成一个可验收、可继续扩展的 MVP。

本周要完成：

- 补齐核心功能测试。
- 整理 `pwm-core` 对外 API。
- 让 `pwm-cli` 尽量只做输入输出和命令分发。
- 增加 CLI 配置文件，支持设置默认 vault 路径。
- 增加 CLI 使用文档。
- 增加格式化、lint、测试的开发流程。
- 完成一次完整 MVP 手动验收。
- 为后续桌面端和手机端预留清晰边界。

本周不做：

- Tauri 桌面端。
- 手机端。
- 浏览器扩展。
- 同步服务。
- 大规模重构。

原因是：第 4 周的核心价值不是继续加功能，而是把 MVP 从“能跑”变成“可维护”。这一步做好，后续多端开发才不会推倒重来。

## 2. 如果是我来实现

我会先停下来观察前三周代码有没有这几个问题：

- CLI 是否直接知道太多 vault 内部细节？
- 加密逻辑是否只在 `pwm-core` 里？
- 文件读写是否只在 `storage.rs` 里？
- 搜索、匹配是否有测试保护？
- 错误信息是否会泄露 secret？
- 默认 vault 路径是否还依赖当前工作目录？
- README 和实际命令是否一致？

然后我会在 `pwm-core` 里增加一个更高层的 API 模块，例如：

```text
crates/pwm-core/src/
  service.rs
```

`service.rs` 的目标不是搞复杂架构，而是给 CLI、未来桌面端、未来手机端一个稳定入口。

推荐方向：

```text
pwm-cli -> pwm-core::service -> storage/crypto/vault/model
```

而不是：

```text
pwm-cli -> storage + crypto + vault + model
```

这样未来 `pwm-desktop` 可以复用：

```text
pwm-desktop -> pwm-core::service
```

## 3. 你可以挑战我的点

你可以重点挑战这些设计：

- 第 4 周是否应该增加 `service.rs`？
- CLI 直接调用 `storage.rs` 是否也可以？
- 是否需要 integration tests？
- 是否要现在引入 `clippy` 严格规则？
- 是否要在 MVP 阶段支持配置文件？
- 是否要把 `show` 默认隐藏？
- 是否要现在写 `docs/USAGE.md`？
- 是否需要把 vault 格式单独写文档？

我的初始答案：

- 建议加 `service.rs`，但只做薄封装，不做复杂抽象。
- CLI 直接调用 `storage.rs` 在 MVP 能跑，但多端扩展会变乱。
- 需要 integration tests，至少覆盖 CLI 外的核心流程。
- `clippy` 先作为检查工具，不急着加一堆 deny 规则。
- 需要支持配置文件；否则用户每次都要传 `--vault`，一旦运行目录变化就容易操作到错误 vault。
- `show` 可以保留，但文档里提示优先使用 `copy`。
- 需要写 `docs/USAGE.md`，否则一个月后你会忘记命令细节。
- vault 格式建议写进 `docs/PRD` 或 `docs/USAGE.md` 的附录，先不用单独开很大文档。

## 4. 本周 Rust 学习点

你会在代码里学到：

- 模块边界和 public API 设计。
- 如何减少 binary crate 对内部模块的依赖。
- unit test 和 integration test 的区别。
- `cargo fmt`、`cargo clippy`、`cargo test` 的使用。
- 如何用测试保护重构。
- 如何阅读和处理 clippy 建议。
- 如何写面向未来调用者的 Rust API。
- 如何读取用户配置目录和 TOML 配置文件。

## 5. 第一步：整理 core API

目标：让 CLI 不再到处拼装底层函数。

建议新增：

```text
crates/pwm-core/src/service.rs
```

建议代码：

```rust
use std::path::Path;

use crate::error::{PwmError, PwmResult};
use crate::model::{Location, PasswordEntry, Secret};
use crate::storage::{
    init_encrypted_vault, load_encrypted_vault, save_encrypted_vault,
};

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

    let entry = PasswordEntry::new(
        title,
        Secret::new(secret),
        locations,
        tags,
        note,
    );

    vault.add_entry(entry);
    save_encrypted_vault(path, &vault, master_password)
}

pub fn list_entries(
    path: impl AsRef<Path>,
    master_password: &str,
) -> PwmResult<Vec<EntrySummary>> {
    let vault = load_encrypted_vault(path, master_password)?;

    Ok(vault
        .entries()
        .iter()
        .map(EntrySummary::from)
        .collect())
}

pub fn search_entries(
    path: impl AsRef<Path>,
    master_password: &str,
    keyword: &str,
) -> PwmResult<Vec<EntrySummary>> {
    let vault = load_encrypted_vault(path, master_password)?;

    Ok(vault
        .search(keyword)
        .into_iter()
        .map(EntrySummary::from)
        .collect())
}

pub fn match_entries(
    path: impl AsRef<Path>,
    master_password: &str,
    location: &str,
) -> PwmResult<Vec<EntrySummary>> {
    let vault = load_encrypted_vault(path, master_password)?;

    Ok(vault
        .match_location(location)
        .into_iter()
        .map(EntrySummary::from)
        .collect())
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntrySummary {
    pub title: String,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevealedEntry {
    pub title: String,
    pub secret: String,
    pub tags: Vec<String>,
    pub locations: Vec<String>,
}
```

需要注意：

- `EntrySummary` 不包含 secret。
- 只有 `reveal_secret` 返回 secret。
- 这能帮助未来 UI 明确区分“列表展示”和“查看敏感信息”。

你可以挑战这里的一个点：

- `reveal_secret` 用 title 搜索可能不唯一。

我的建议是：MVP 先允许 title 查找；如果匹配多个，后续改成返回候选项或使用 `entry_id` 精确选择。第 4 周可以先在文档里标注这个限制。

## 6. 第二步：更新 lib.rs

建议代码：

```rust
pub mod crypto;
pub mod envelope;
pub mod error;
pub mod model;
pub mod service;
pub mod storage;
pub mod vault;

pub use error::{PwmError, PwmResult};
pub use model::{EntryId, Location, PasswordEntry, Secret};
pub use service::{
    add_entry, init, list_entries, match_entries, reveal_secret, search_entries,
    EntrySummary, RevealedEntry,
};
pub use vault::Vault;

pub const APP_NAME: &str = "pwm";
```

这样 CLI 可以主要使用 `pwm_core::service` 暴露出来的 API。

## 7. 第三步：收窄 CLI 职责

目标：CLI 只负责这些事：

- 解析命令。
- 读取主密码。
- 把命令参数转换成 core 类型。
- 打印结果。
- 调用剪贴板。

CLI 不应该：

- 自己读写 vault 文件。
- 自己序列化 JSON。
- 自己派生 key。
- 自己加密或解密。
- 自己遍历 vault 内部 entries。

建议 `match` 命令变成：

```rust
Command::Match { location } => {
    let master_password = ask_master_password()?;
    let entries = pwm_core::match_entries(&cli.vault, &master_password, &location)?;

    for entry in entries {
        println!("- {}", entry.title);
    }
}
```

建议 `copy` 命令变成：

```rust
Command::Copy { title, clear_after } => {
    let master_password = ask_master_password()?;
    let entry = pwm_core::reveal_secret(&cli.vault, &master_password, &title)?;

    copy_secret(&entry.secret, clear_after)?;
}
```

这就是第 4 周最重要的重构：功能不一定变多，但边界更清楚。

## 8. 第四步：增加 CLI 配置文件

目标：让用户不用每次都显式传 `--vault`，也不用每次记住密码输入显示偏好，而是可以先配置一次默认 CLI 行为。

建议行为：

```text
pwm config init
pwm config set-vault D:\private\pwm.vault.json
pwm config set-password-display masked
pwm list
```

vault 路径优先级建议：

```text
1. 命令行显式传入的 --vault
2. 配置文件里的 vault_path
3. 当前目录下的 pwm.vault.json
```

密码显示模式优先级建议：

```text
1. 命令行显式传入的 --password-display
2. 配置文件里的 password_display
3. 默认 visible
```

三种显示模式：

```text
visible: 显示真实输入，适合学习和调试
masked: 显示 *，不显示真实密码，但暴露长度
hidden: 完全不回显，连长度也不暴露
```

建议配置文件位置：

```text
Windows: %APPDATA%\pwm\config.toml
macOS: ~/Library/Application Support/pwm/config.toml
Linux: ~/.config/pwm/config.toml
```

不要自己手写这些平台路径，建议使用 `directories` crate。

根 `Cargo.toml`：

```toml
[workspace.dependencies]
directories = "5"
toml = "0.8"
```

`crates/pwm-cli/Cargo.toml`：

```toml
[dependencies]
directories = { workspace = true }
serde = { workspace = true }
toml = { workspace = true }
```

建议新增一个 CLI 本地模块：

```text
crates/pwm-cli/src/config.rs
```

它只处理 CLI 配置，不放进 `pwm-core`。原因是 vault 文件格式属于核心数据，CLI 配置属于用户入口偏好；未来桌面端可能有自己的设置系统。

实现时有一个小取舍：不要再单独造一个 `PasswordDisplay` enum。密码输入模块里已经有 `PasswordDisplayMode`，它正好代表同一个概念，所以让它同时支持命令行解析和 TOML 序列化即可。

```rust
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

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
```

这样 `pwm config set-password-display masked` 和配置文件里的 `password_display = "masked"` 使用同一个类型，后面不会出现“CLI 一套 enum、配置文件一套 enum”的重复维护。

`config.rs` 的职责可以拆成三类：

```text
1. 定义 CLI 配置数据结构。
2. 找到、读取、保存用户配置文件。
3. 把命令行参数和配置文件合并成最终运行参数。
```

配置结构：

```rust
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::password::PasswordDisplayMode;

pub const DEFAULT_VAULT_PATH: &str = "pwm.vault.json";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CliConfig {
    pub vault_path: Option<PathBuf>,
    pub password_display: Option<PasswordDisplayMode>,
}
```

配置命令也放在 `config.rs`，但它仍然是 CLI 层命令，不属于 `pwm-core`：

```rust
use clap::Subcommand;

use crate::password::PasswordDisplayMode;

Config {
    #[command(subcommand)]
    command: ConfigCommand,
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    Init,
    SetVault {
        path: PathBuf,
    },
    SetPasswordDisplay {
        display: PasswordDisplayMode,
    },
    Show,
}
```

注意上面的 `Config { ... }` 是加到 `main.rs` 的顶层 `Command` enum 里，不是在 `Cli` 结构体里再新增一个 `command` 字段。`Cli` 里已经有一个统一入口：

```rust
#[command(subcommand)]
command: Command,
```

所以命令层级是：

```text
Cli
└── command: Command
    ├── Init
    ├── Add
    ├── List
    ├── Copy
    └── Config
        └── command: ConfigCommand
            ├── Init
            ├── SetVault
            ├── SetPasswordDisplay
            └── Show
```

接着把 `Cli` 里的 `vault` 和 `password_display` 改成可选，并且移除 `default_value`。这是关键点：如果 `--vault` 自带默认值，它永远都是 `Some("pwm.vault.json")`，配置文件里的 `vault_path` 就永远没有机会生效。

```rust
#[arg(long)]
vault: Option<PathBuf>,

#[arg(long, value_enum)]
password_display: Option<PasswordDisplayMode>,
```

配置文件路径用 `directories::BaseDirs` 拼出来：

```rust
use directories::BaseDirs;

pub fn config_file_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let base_dirs = BaseDirs::new().ok_or("could not determine user config directory")?;
    Ok(base_dirs.config_dir().join("pwm").join("config.toml"))
}
```

读取配置文件时，如果文件不存在，就返回默认空配置：

```rust
fn load_config_from_path(path: &Path) -> Result<CliConfig, Box<dyn std::error::Error>> {
    if !path.exists() {
        return Ok(CliConfig::default());
    }

    let contents = fs::read_to_string(path)?;
    Ok(toml::from_str(&contents)?)
}
```

保存配置文件时，先创建父目录，再写入 TOML：

```rust
fn save_config_to_path(
    config: &CliConfig,
    path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let contents = toml::to_string_pretty(config)?;
    fs::write(path, contents)?;
    Ok(())
}
```

如果希望用户可以显式创建一份默认配置文件，可以加 `pwm config init`。这个命令应该是非破坏性的：文件不存在时写入默认配置；文件已经存在时只提示，不覆盖。

```rust
impl CliConfig {
    pub fn with_defaults() -> Self {
        Self {
            vault_path: Some(PathBuf::from(DEFAULT_VAULT_PATH)),
            password_display: Some(PasswordDisplayMode::Visible),
        }
    }
}

pub enum InitConfigResult {
    Created(PathBuf),
    AlreadyExists(PathBuf),
}

fn init_config_at_path(path: &Path) -> Result<InitConfigResult, Box<dyn std::error::Error>> {
    if path.exists() {
        return Ok(InitConfigResult::AlreadyExists(path.to_path_buf()));
    }

    save_config_to_path(&CliConfig::with_defaults(), path)?;
    Ok(InitConfigResult::Created(path.to_path_buf()))
}
```

最终参数解析函数保持很小：

```rust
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
```

然后在 `main.rs` 的命令分发前解析最终 vault 路径和密码显示模式：

```rust
let cli = Cli::parse();
let cli_config = config::load_config()?;
let vault_path = config::resolve_vault_path(cli.vault, &cli_config);
let password_display = config::resolve_password_display(cli.password_display, &cli_config);
```

后面的业务命令统一使用 `vault_path`，不要再直接使用 `cli.vault`：

```rust
Command::List => {
    let master_password = ask_master_password(password_display)?;
    let entries = pwm_core::list_entries(&vault_path, &master_password)?;

    for entry in entries {
        println!("- {}", entry.title);
    }
}
```

`config` 命令本身只修改 CLI 配置文件：

```rust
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
            // 这里再打印 vault_path 和 password_display
        }
    }

    Ok(())
}
```

这个改动的关键不是 TOML 本身，而是建立一个更真实的 CLI 使用体验：工作目录变化时，命令仍然能操作同一个 vault；不同用户也可以选择适合自己的密码输入体验。

这一层的测试不需要碰真实系统配置目录，可以测两个东西：

- `--vault` 优先于配置文件。
- 配置文件存在时能读取 `vault_path`。
- 配置文件不存在时回退到 `pwm.vault.json`。
- `--password-display` 优先于配置文件。
- 配置文件能读取 `password_display = "masked"`。
- 配置文件不存在时回退到默认 `visible`。

实践上可以把真正读写文件的底层函数做成接收 `&Path` 的私有函数：

```rust
fn load_config_from_path(path: &Path) -> Result<CliConfig, Box<dyn std::error::Error>>;
fn save_config_to_path(
    config: &CliConfig,
    path: &Path,
) -> Result<(), Box<dyn std::error::Error>>;
```

这样测试可以写到临时目录，不会污染用户真正的 `%APPDATA%` 或 `~/.config`。

## 9. 第五步：补测试

测试分三层：

```text
model/vault unit tests
  测模型和搜索匹配

crypto/storage unit tests
  测加密解密和文件读写

service tests
  测接近真实用户流程
```

### 9.1 vault 测试

至少保留：

- 可以新增条目。
- 同一个 location 可以匹配多个条目。
- 搜索可以命中 title/tag/location。

### 9.2 crypto 测试

至少保留：

- 正确密码能解密。
- 错误密码不能解密。
- ciphertext 不包含明文 secret。
- 不支持 version 会报错。

### 9.3 service 测试

建议新增 `crates/pwm-core/tests/service_flow.rs`。

建议代码方向：

```rust
use pwm_core::{add_entry, init, list_entries, match_entries, reveal_secret, Location};

#[test]
fn can_complete_basic_password_flow() {
    let path = test_vault_path("basic-flow");
    let master_password = "master-password";

    init(&path, master_password).unwrap();

    add_entry(
        &path,
        master_password,
        "GitHub 私人账号".to_string(),
        "private-secret".to_string(),
        vec![Location::Domain("github.com".to_string())],
        vec!["私人".to_string()],
        None,
    )
    .unwrap();

    add_entry(
        &path,
        master_password,
        "GitHub 公司账号".to_string(),
        "work-secret".to_string(),
        vec![Location::Domain("github.com".to_string())],
        vec!["工作".to_string()],
        None,
    )
    .unwrap();

    let list = list_entries(&path, master_password).unwrap();
    assert_eq!(list.len(), 2);

    let matches = match_entries(&path, master_password, "github.com").unwrap();
    assert_eq!(matches.len(), 2);

    let revealed = reveal_secret(&path, master_password, "GitHub 私人账号").unwrap();
    assert_eq!(revealed.secret, "private-secret");

    let _ = std::fs::remove_file(path);
}

fn test_vault_path(name: &str) -> std::path::PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("pwm-{name}-{}.vault.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}
```

这里可以挑战：

- 是否应该引入 `tempfile` crate？

我的建议：

- 如果你想少学一个库，用 `std::env::temp_dir()` 就够。
- 如果你想更规范，用 `tempfile` 更好。
- 如果引入 `tempfile`，也延续 workspace 管理方式：根 `Cargo.toml` 的 `[workspace.dependencies]` 增加 `tempfile = "3"`，需要测试的 crate 再写到自己的 `[dev-dependencies]`。

例如 `crates/pwm-core/Cargo.toml`：

```toml
[dev-dependencies]
tempfile = { workspace = true }
```

## 10. 第六步：增加 docs/USAGE.md

目标：让 README 继续保持简洁，把具体命令放进 usage 文档。

建议新增：

```text
docs/USAGE.md
```

建议结构：

```markdown
# pwm Usage

## 初始化 vault

## 添加密码

## 配置默认 vault 路径

## 列出密码

## 搜索密码

## 匹配适用位置

## 查看密码

## 复制密码

## 常见问题
```

建议把真实可运行命令写进去，尤其要包含 Windows PowerShell 写法。

示例：

```powershell
cargo run -p pwm-cli -- add `
  --title "GitHub 私人账号" `
  --secret "private-secret" `
  --location-kind domain `
  --location "github.com" `
  --tag "私人"
```

配置默认 vault 路径示例：

```powershell
cargo run -p pwm-cli -- config set-vault "D:\private\pwm.vault.json"
cargo run -p pwm-cli -- config show
```

文档里要写清楚：`--vault` 仍然保留，用来临时覆盖配置文件。

## 11. 第七步：更新 README

README 只保留这些：

- 项目简介。
- 文档链接。
- 当前状态。
- 仓库结构。
- 快速开始。
- 开发命令。

不要把所有 CLI 子命令都复制到 README。否则后续改命令时，README 和 USAGE 很容易不一致。

建议链接：

```markdown
使用说明见：[docs/USAGE.md](docs/USAGE.md)
```

## 12. 第八步：建立开发检查流程

本周固定使用这组命令：

```bash
cargo fmt --check
cargo clippy --workspace
cargo test --workspace
cargo check --workspace
```

如果 `clippy` 提示太多，先按优先级处理：

```text
1. 可能导致 bug 的提示
2. 明显简化代码的提示
3. 风格类提示
```

不要为了通过 clippy 盲目改成你看不懂的写法。学习阶段的目标是理解，而不是写最短代码。

## 13. 第九步：MVP 手动验收脚本

建议用下面流程完整走一遍。

删除旧测试 vault：

```powershell
Remove-Item .\pwm.vault.json -ErrorAction SilentlyContinue
```

配置默认 vault 路径：

```powershell
cargo run -p pwm-cli -- config set-vault ".\pwm.vault.json"
cargo run -p pwm-cli -- config show
```

初始化：

```bash
cargo run -p pwm-cli -- init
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

添加 iPad 锁屏密码：

```powershell
cargo run -p pwm-cli -- add `
  --title "iPad 锁屏密码" `
  --secret "123456" `
  --location-kind device `
  --location "我的 iPad Pro" `
  --tag "设备"
```

列出：

```bash
cargo run -p pwm-cli -- list
```

搜索：

```bash
cargo run -p pwm-cli -- search GitHub
```

匹配：

```bash
cargo run -p pwm-cli -- match github.com
```

查看：

```bash
cargo run -p pwm-cli -- show "iPad 锁屏密码"
```

复制：

```bash
cargo run -p pwm-cli -- copy "GitHub 私人账号" --clear-after 10
```

检查 vault 不含明文：

```powershell
Select-String -Path .\pwm.vault.json -Pattern "private-secret","work-secret","123456","github.com","我的 iPad Pro"
```

预期：

- `match github.com` 返回 GitHub 私人账号和 GitHub 公司账号。
- `show "iPad 锁屏密码"` 能显示对应 secret。
- `copy` 能复制 secret，并在延迟后清理剪贴板。
- `Select-String` 不应该找到明文。
- 不传 `--vault` 时，命令会使用配置文件里的 vault 路径。
- `--password-display masked` 输入主密码时显示 `*`，不显示真实密码。

## 14. 第十步：标注 MVP 已知限制

建议在 `docs/USAGE.md` 或 README 中标注：

- vault 路径优先级是 `--vault`、配置文件、当前目录默认文件。
- 密码显示模式优先级是 `--password-display`、配置文件、默认 `visible`。
- MVP 使用 title 查找条目，title 重复时可能不够精确。
- `copy` 会清空剪贴板，不恢复原内容。
- `masked` 模式会暴露密码长度；更安全但不友好的模式是 `hidden`。
- 当前没有自动同步。
- 当前没有浏览器自动填充。
- 当前没有桌面 UI 和手机端。
- 当前加密的是整个 vault 文件，不是单条 entry。

这些不是失败，是 MVP 的边界。写清楚边界可以避免后续误用。

## 15. 第十一步：为多端预留 API 边界

第 4 周结束时，`pwm-core` 应该提供这些稳定方向的函数：

```text
init
add_entry
list_entries
search_entries
match_entries
reveal_secret
```

未来桌面端可以这样调用：

```text
Tauri command
  -> pwm_core::add_entry
  -> pwm_core::match_entries
  -> pwm_core::reveal_secret
```

未来手机端可以这样调用：

```text
Mobile bridge / FFI
  -> pwm_core service API
```

这就是本周重构的意义：不是为了好看，而是为了后续多端复用。

## 16. 本周完成标准

你完成第四周后，应该能做到：

- 用 `cargo test --workspace` 验证核心流程。
- 用 `cargo clippy --workspace` 检查基础质量。
- 用一套手动验收命令跑完整 MVP。
- 解释 `pwm-core` 和 `pwm-cli` 的边界。
- 解释为什么 `EntrySummary` 不包含 secret。
- 解释为什么 `reveal_secret` 是敏感 API。
- 解释 `--vault`、配置文件、默认路径的优先级。
- 解释 `visible`、`masked`、`hidden` 三种主密码输入模式的取舍。
- 独立修改 README 或 USAGE，而不影响核心代码。

验收命令：

```bash
cargo fmt --check
cargo clippy --workspace
cargo test --workspace
cargo check --workspace
cargo run -p pwm-cli -- --help
```

业务验收：

```text
1. init 创建加密 vault
2. add 创建网站、设备类密码
3. list 显示条目摘要
4. search 能按名称、标签、适用位置搜索
5. match github.com 返回多个候选项
6. show 能查看指定 secret
7. copy 能复制并清理剪贴板
8. 不传 --vault 时自动使用配置文件里的 vault 路径
9. --password-display masked 能显示 * 但不显示真实密码
10. vault 文件不包含明文 secret、title、location
11. 错误主密码无法解锁
```

## 17. 学习记录建议

完成后建议写两篇：

```text
docs/learning/0006-testing-rust-core-logic.md
docs/learning/0007-rust-module-api-boundaries.md
```

每篇只记录三件事：

```text
1. 我今天学到的 Rust 概念是什么？
2. 它在 pwm 项目里解决了什么问题？
3. 我以后容易忘的点是什么？
```

## 18. 一个月结束后的复盘问题

完成 MVP 后，建议你回答这些问题：

- 我现在能不能独立新增一个 CLI 子命令？
- 我能不能解释 `Result`、`?` 和自定义错误如何配合？
- 我能不能解释 vault 文件从明文到密文的转换过程？
- 我能不能解释为什么 core 要和 CLI 分开？
- 我能不能在不看文档的情况下写出一个 `struct + impl + test`？
- 如果要做桌面端，我知道应该调用 core 的哪一层 API 吗？

如果这些问题大多能回答，说明这个月的 Rust 学习目标已经达成了。
