# pwm

`pwm` 是一个使用 Rust 构建的本地优先密码管理器项目。它的目标是让用户可以用自定义名称维护密码，并通过网站域名、App 名、设备名、Wi-Fi 名称等“适用位置”找回密码，避免浏览器默认密码管理器按网站名称合并、覆盖不同账号的问题。

完整产品方案见：[docs/PRD/password-manager-plan.md](docs/PRD/password-manager-plan.md)。
1 个月 MVP + Rust 学习计划见：[docs/PLAN/month-1-mvp-rust-learning-plan.md](docs/PLAN/month-1-mvp-rust-learning-plan.md)。
第一周学习文档见：[docs/LEARNING/week-1-domain-model-and-memory-vault.md](docs/LEARNING/week-1-domain-model-and-memory-vault.md)。
第二周学习文档见：[docs/LEARNING/week-2-vault-file-and-cli.md](docs/LEARNING/week-2-vault-file-and-cli.md)。
第三周学习文档见：[docs/LEARNING/week-3-encryption-secure-input-and-clipboard.md](docs/LEARNING/week-3-encryption-secure-input-and-clipboard.md)。
第四周学习文档见：[docs/LEARNING/week-4-mvp-polish-testing-and-api-boundaries.md](docs/LEARNING/week-4-mvp-polish-testing-and-api-boundaries.md)。

## 项目目标

第一版优先完成一个可靠的本地加密密码库和 CLI 工具，而不是一开始就做完整桌面端、手机端或浏览器扩展。

核心目标：

- 密码条目使用系统内部 `entry_id` 保持唯一。
- 用户可自定义密码名称，名称不强制唯一。
- 密码条目可以绑定多个适用位置，例如网站、App、设备、Wi-Fi。
- 同一个适用位置可以匹配多个密码条目，由用户选择，不自动覆盖。
- 数据本地加密保存，主密码不上传、不保存明文。
- 后续桌面端、手机端、浏览器扩展都复用同一个 Rust 核心库。

## 当前状态

项目目前处于早期规划和骨架阶段：

- 已采用 Rust workspace 组织 monorepo。
- 已拆出 `pwm-core` 和 `pwm-cli` 两个 Rust crate。
- 已为桌面端、手机端、浏览器扩展和同步层建立占位目录。
- 已完成第一版密码模型、引导式创建流程、加密存储和多端扩展路线的 PRD 文档。

## 仓库结构

```text
pwm/
  Cargo.toml
  README.md

  docs/
    PRD/
      password-manager-plan.md

  crates/
    pwm-core/
      src/
        lib.rs
    pwm-cli/
      src/
        main.rs

  apps/
    pwm-desktop/
      README.md
    pwm-mobile/
      README.md
    pwm-extension/
      README.md

  sync/
    README.md
```

主要目录说明：

- `crates/pwm-core`：核心库，未来负责数据模型、加密解密、vault 读写、搜索匹配、导入导出和同步合并。
- `crates/pwm-cli`：命令行入口，第一版用于验证核心密码维护流程。
- `apps/pwm-desktop`：未来桌面端，计划优先使用 Tauri。
- `apps/pwm-mobile`：未来手机端，计划通过 Rust FFI 或共享 native bridge 复用核心能力。
- `apps/pwm-extension`：未来浏览器扩展，用于读取当前域名并展示候选密码。
- `sync`：未来同步层，只负责传输加密后的 vault 数据。
- `docs/PRD`：产品设计和路线规划文档。

## 核心模型

第一版创建密码时，用户只需要理解四类字段：

```text
名称
密码
适用位置
标签
```

示例：

```text
名称: GitHub 私人账号
密码: [输入或自动生成]
适用位置: github.com
标签: 私人
```

其中真正唯一的是内部 `entry_id`。名称、账号、网站域名、App 名和设备名都不强制唯一。

这样可以支持同一个网站对应多个密码条目：

```text
github.com
  - GitHub 私人账号
  - GitHub 公司账号
```

系统应该展示候选项，让用户选择，而不是自动覆盖或替用户选择。

## 第一版计划

MVP 目标：

- 初始化本地加密 vault。
- 使用主密码解锁 vault。
- 通过引导式流程创建密码条目。
- 支持名称、密码、适用位置、标签四类字段。
- 支持一个适用位置匹配多个密码条目。
- 支持按名称、适用位置、标签搜索。
- 支持复制密码到剪贴板，并定时清空。
- 支持导出加密备份。

计划使用的 Rust 能力和 crate：

- `argon2`：从主密码派生 key。
- `chacha20poly1305`：加密 vault。
- `serde` / `serde_json`：序列化 vault 数据。
- `uuid`：生成稳定 `entry_id`。
- `chrono`：记录创建和更新时间。
- `clap`：实现 CLI 命令。
- `rpassword`：隐藏输入主密码。
- `arboard`：剪贴板操作。
- `zeroize`：清理敏感内存。

## 多端路线

长期演进方向：

```text
1. Rust CLI
2. Rust core library
3. Tauri 桌面端
4. 手动 / 云盘密文同步
5. 手机端只读查看
6. 手机端新增和编辑
7. 浏览器扩展
8. 自建同步服务和冲突合并
```

多端扩展原则：

- `pwm-core` 是唯一的密码管理核心。
- CLI、桌面端、手机端和浏览器扩展不重复实现加密逻辑。
- 云端或同步层只保存密文。
- 解密只发生在用户设备上。
- 主密码不上传。

## 开发命令

检查整个 workspace：

```bash
cargo check --workspace
```

运行 CLI：

```bash
cargo run -p pwm-cli
```

运行测试：

```bash
cargo test --workspace
```
