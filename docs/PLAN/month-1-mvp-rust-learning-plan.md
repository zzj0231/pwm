# Month 1 MVP And Rust Learning Plan

## 1. Goals

这个计划有两个并行目标：

```text
目标 1：完成 pwm 的 MVP 版本
目标 2：从 Rust 小白成长到熟悉 Rust 核心语法、开发过程和项目相关库
```

学习方式：

- 不单独刷语法，而是围绕 `pwm` 的真实功能学习 Rust。
- 每周都有一个可运行、可测试的交付物。
- 每个功能都配套一个 Rust 学习主题。
- 优先掌握能支撑项目继续开发的核心能力，不追求一次性学完整个 Rust 生态。

说明：

- 当前没有找到名为 `tech` 的 skill。
- 项目中存在 `teach` skill，本计划采用它的思路：围绕真实任务学习、把知识拆成小课题、通过反复实践形成长期记忆。

## 2. MVP Scope

1 个月内的 MVP 聚焦 CLI 和本地加密 vault。

MVP 必须完成：

- `pwm init`：初始化本地 vault。
- `pwm add`：引导式创建密码条目。
- `pwm list`：列出条目摘要。
- `pwm search <keyword>`：按名称、标签、适用位置搜索。
- `pwm match <location>`：根据网站/App/设备/Wi-Fi 查候选密码。
- `pwm show <entry>`：查看条目详情，需要解锁 vault。
- `pwm copy <entry>`：复制密码到剪贴板，并定时清理。
- `pwm export`：导出加密 vault 备份。

MVP 暂不做：

- 桌面 UI。
- 手机 App。
- 浏览器自动填充。
- 云同步服务。
- 多人共享。
- 生物识别。

## 3. Weekly Roadmap

### Week 1: Rust 基础和领域模型

目标：

- 搭好 `pwm-core` 的基础数据模型。
- 让 `pwm-cli` 能调用 core。
- 熟悉 Rust 项目结构、类型系统、所有权和错误处理基础。

开发任务：

- 定义 `PasswordEntry`、`Location`、`Vault`。
- 定义 `EntryId`、`Secret` 等领域类型。
- 实现内存中的新增、列表、搜索、匹配。
- 给 core 写第一批单元测试。
- CLI 暂时只做简单命令输出，不接真实文件。

Rust 学习主题：

- `cargo`、workspace、crate、module。
- `struct`、`enum`、`impl`、`derive`。
- 所有权、借用、引用、生命周期的基本直觉。
- `Option` 和 `Result`。
- `Vec`、`String`、`HashMap`。
- 单元测试和 `cargo test`。

本周验收：

```bash
cargo test --workspace
cargo run -p pwm-cli
```

能在测试中验证：

- 可以创建密码条目。
- 名称不唯一。
- 同一个 `Location` 可以匹配多个条目。
- 搜索可以命中名称、标签和适用位置。

### Week 2: Vault 文件和 CLI 命令

目标：

- 实现未加密 vault 文件读写。
- 建立 CLI 的真实命令结构。
- 熟悉序列化、文件 IO 和 Rust 错误组织方式。

开发任务：

- 引入 `serde`、`serde_json`、`uuid`、`chrono`、`clap`。
- 实现 vault JSON 序列化和反序列化。
- 实现 `pwm init`、`pwm add`、`pwm list`、`pwm search`、`pwm match`。
- 建立统一错误类型，例如 `PwmError`。
- 增加 integration tests 或核心行为测试。

Rust 学习主题：

- trait 和 derive 宏。
- `serde` 的 `Serialize` / `Deserialize`。
- `clap` 的子命令建模。
- `std::fs`、`Path`、`PathBuf`。
- 错误传播 `?`。
- `thiserror` 或手写错误枚举。

本周验收：

```bash
cargo run -p pwm-cli -- init
cargo run -p pwm-cli -- add
cargo run -p pwm-cli -- list
cargo run -p pwm-cli -- search github
cargo run -p pwm-cli -- match github.com
```

能完成：

- 在本地生成 vault 文件。
- 添加至少 3 条密码记录。
- `github.com` 能匹配出多个候选条目。

### Week 3: 加密、安全输入和剪贴板

目标：

- 把 vault 从明文文件升级为加密文件。
- 主密码只用于本地解锁。
- 支持隐藏输入密码和复制到剪贴板。

开发任务：

- 引入 `argon2`、`chacha20poly1305`、`rand`、`rpassword`、`arboard`、`zeroize`。
- 设计 vault 文件 envelope：

```text
version
kdf
salt
nonce
ciphertext
```

- 实现 `encrypt_vault` 和 `decrypt_vault`。
- `pwm init` 设置主密码。
- `pwm add/list/search/match/show/copy` 都需要解锁 vault。
- `pwm copy` 复制密码后等待一段时间并清空剪贴板。

Rust 学习主题：

- crate 文档阅读方式。
- 泛型和 trait bound 的基本读法。
- byte array、slice、`Vec<u8>`。
- 敏感数据生命周期。
- `zeroize` 的使用边界。
- 安全错误处理：不要把密码写进日志和 panic。

本周验收：

```bash
cargo run -p pwm-cli -- init
cargo run -p pwm-cli -- add
cargo run -p pwm-cli -- show "GitHub 私人账号"
cargo run -p pwm-cli -- copy "GitHub 私人账号"
```

能验证：

- vault 文件里看不到明文密码。
- 错误主密码无法解锁。
- 正确主密码可以读取数据。
- 复制密码后剪贴板会被清理。

### Week 4: 打磨 MVP、测试和开发流程

目标：

- 把 MVP 从“能跑”打磨到“可持续开发”。
- 补齐测试、文档和使用流程。
- 建立后续桌面端和手机端复用 core 的边界。

开发任务：

- 完善 `README.md` 的快速开始。
- 增加 `docs/USAGE.md` 或 CLI 使用文档。
- 给核心搜索、匹配、加密、vault 读写补测试。
- 增加基础 lint/format 流程。
- 整理 core 对外 API，避免 CLI 直接操作底层细节。
- 标记后续 Tauri 桌面端需要调用的 core 函数。

Rust 学习主题：

- 模块边界和 public API 设计。
- 测试分层：unit test、integration test。
- `cargo fmt`、`cargo clippy`、`cargo test`。
- release build 和 debug build。
- 如何阅读编译器报错。
- 如何逐步重构 Rust 代码。

本周验收：

```bash
cargo fmt --check
cargo clippy --workspace
cargo test --workspace
cargo run -p pwm-cli -- --help
```

MVP 验收场景：

```text
1. 初始化 vault
2. 添加 GitHub 私人账号，适用位置 github.com
3. 添加 GitHub 公司账号，适用位置 github.com
4. match github.com 返回两个候选项
5. show 指定条目可以查看详情
6. copy 指定条目可以复制密码
7. vault 文件不包含明文密码
8. 错误主密码无法解锁
```

## 4. Daily Rhythm

建议每周 5 天，每天 1.5 到 2.5 小时。

每天节奏：

```text
20 分钟：学习今天需要的 Rust 概念
60-90 分钟：实现一个很小的功能
20 分钟：写测试或手动验收
10 分钟：记录今天卡住的点
```

每两天做一次复盘：

- 今天新学了哪个 Rust 概念？
- 它在 `pwm` 的哪段代码里用到了？
- 有没有编译器报错反复出现？
- 有没有需要沉淀成文档或测试的坑？

## 5. Learning Milestones

第 1 周结束时，你应该能做到：

- 看懂基本 Rust struct/enum/module。
- 能写简单函数和单元测试。
- 能理解为什么 Rust 会提示所有权或借用错误。

第 2 周结束时，你应该能做到：

- 能用 `serde` 保存和读取结构化数据。
- 能用 `clap` 建 CLI 子命令。
- 能用 `Result` 和 `?` 串起错误处理。

第 3 周结束时，你应该能做到：

- 能读懂常见 Rust crate 文档示例。
- 能区分字符串、字节数组和二进制密文。
- 能理解主密码、KDF、nonce、ciphertext 的关系。

第 4 周结束时，你应该能做到：

- 能独立维护一个小型 Rust workspace。
- 能把核心逻辑放在 library crate，让 CLI 只做入口。
- 能通过测试和命令行验收一个完整 MVP。

## 6. Suggested Learning Records

建议在开发过程中持续记录学习笔记，可以放在：

```text
docs/learning/
```

建议记录主题：

- `0001-rust-ownership.md`
- `0002-result-and-error-handling.md`
- `0003-serde-and-vault-format.md`
- `0004-clap-cli-design.md`
- `0005-argon2-and-vault-encryption.md`
- `0006-testing-rust-core-logic.md`

每篇只记录三件事：

```text
我今天学到的概念是什么？
它在 pwm 项目里解决了什么问题？
我以后容易忘的点是什么？
```

## 7. Risk Control

主要风险：

- 一开始就做桌面端或手机端，导致 Rust core 还没稳定就被 UI 复杂度拖住。
- 过早追求完美加密抽象，导致 CLI 功能迟迟不能跑通。
- 只看 Rust 教程不写项目，学完后仍然不会组织真实代码。
- 忽略测试，后续改 vault 或加密逻辑时很难判断有没有破坏数据。

控制方式：

- 每周必须有可运行命令。
- 第一版只做 CLI 和本地 vault。
- 加密逻辑集中在 `pwm-core`，不要散落到 CLI。
- 每个 core 功能至少有一个测试。
- 桌面端、手机端、浏览器扩展只保留规划，不进入本月 MVP。
