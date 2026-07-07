# Week 1: Domain Model And Memory Vault

## 1. 本周目标

第一周只做一件事：把 `pwm` 的核心领域模型写清楚，并在内存里跑通新增、列表、搜索和匹配。

本周不做：

- 文件读写。
- CLI 复杂交互。
- 加密。
- 剪贴板。
- 桌面端或手机端。

原因是：Rust 小白第一周最容易被所有权、模块、类型、错误处理和第三方库同时压垮。我的建议是先用标准库和少量自定义类型把业务模型跑通。

## 2. 如果是我来实现

我会先把 `pwm-core` 当作唯一可信的业务核心。

`pwm-cli` 第一周只负责调用 core，不承载业务规则。这样后续做桌面端、手机端时，UI 只需要复用 `pwm-core`。

第一周我会拆成 3 个模块：

```text
crates/pwm-core/src/
  lib.rs
  model.rs
  vault.rs
```

职责：

- `model.rs`：定义密码条目、适用位置、标签、ID 等领域对象。
- `vault.rs`：定义内存密码库，负责新增、列表、搜索、匹配。
- `lib.rs`：导出公共 API。

我暂时不会拆 `search.rs`，因为第一周搜索逻辑很简单，先放在 `vault.rs` 里更容易理解。等搜索规则变复杂，再拆模块。

## 3. 你可以挑战我的点

你可以重点挑战这些设计：

- `EntryId` 是否第一周就应该使用 `uuid`？
- `Secret` 是否应该只是 `String`，还是需要单独封装？
- `Location` 是不是应该一开始就设计成 `MatchRule`？
- 搜索函数应该返回 owned `PasswordEntry`，还是返回引用 `&PasswordEntry`？
- `Vault::add_entry` 应该接收完整 `PasswordEntry`，还是接收创建参数？

我的初始答案：

- 第一周先不用 `uuid`，用自定义 `EntryId(String)`，第二周接入 `uuid`。
- `Secret` 应该从第一周就单独封装，避免到处传裸 `String`。
- 第一周先用 `Location`，不要直接上 `MatchRule`。
- 搜索返回 `Vec<&PasswordEntry>`，练习 Rust 借用，也避免无意义 clone。
- `Vault::add_entry` 接收完整 `PasswordEntry`，保持 vault 职责简单。

## 4. 本周 Rust 学习点

你会在代码里学到：

- `struct`：如何定义带字段的数据。
- `enum`：如何表达“网站 / App / 设备 / Wi-Fi / 其他”。
- `impl`：如何给类型加方法。
- `Vec<T>`：如何保存多个密码条目。
- `Option<T>`：如何表达备注可选。
- `&self` 和 `&mut self`：读操作和写操作的区别。
- `&PasswordEntry`：为什么搜索结果可以返回引用。
- `#[derive(...)]`：如何自动获得调试、比较和克隆能力。
- 单元测试：如何用测试确认模型行为。

## 5. 第一步：整理 lib.rs

目标：让 `pwm-core` 暴露稳定入口。

建议代码：

```rust
pub mod model;
pub mod vault;

pub use model::{EntryId, Location, PasswordEntry, Secret};
pub use vault::Vault;

pub const APP_NAME: &str = "pwm";
```

为什么这样写：

- `pub mod model` 表示外部可以访问 `pwm_core::model`。
- `pub use ...` 表示外部也可以直接写 `pwm_core::PasswordEntry`。
- `APP_NAME` 暂时保留，让 CLI 可以验证 core 调用。

## 6. 第二步：实现 model.rs

目标：先把“密码条目是什么”定义清楚。

建议代码：

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntryId(String);

impl EntryId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordEntry {
    pub id: EntryId,
    pub title: String,
    pub secret: Secret,
    pub locations: Vec<Location>,
    pub tags: Vec<String>,
    pub note: Option<String>,
}

impl PasswordEntry {
    pub fn new(
        id: EntryId,
        title: impl Into<String>,
        secret: Secret,
        locations: Vec<Location>,
        tags: Vec<String>,
        note: Option<String>,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            secret,
            locations,
            tags,
            note,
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

几个关键解释：

- `EntryId(String)` 是 newtype 模式，避免把普通字符串误当成 ID。
- `Secret(String)` 也是 newtype，为后续 `zeroize` 和隐藏显示留下空间。
- `Location::value()` 用 `match` 把不同 location 统一转成字符串。
- `matches_keyword` 同时搜索名称、标签和适用位置。
- `matches_location` 专门服务 `pwm match <location>`。

## 7. 第三步：实现 vault.rs

目标：先实现内存密码库。

建议代码：

```rust
use crate::model::{EntryId, PasswordEntry};

#[derive(Debug, Default)]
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

为什么 `entries()` 返回 `&[PasswordEntry]`：

- 不让外部直接修改内部 `Vec`。
- 外部可以读取列表。
- 这是 Rust 里常见的封装方式。

为什么 `search()` 返回 `Vec<&PasswordEntry>`：

- 结果集合是新的，所以需要 `Vec`。
- 条目本身不需要复制，所以里面放引用。
- 这能练习 Rust 借用模型。

## 8. 第四步：给 core 写测试

建议先把测试放在 `vault.rs` 底部。

建议代码：

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Location, Secret};

    fn github_private_entry() -> PasswordEntry {
        PasswordEntry::new(
            EntryId::new("entry-1"),
            "GitHub 私人账号",
            Secret::new("private-secret"),
            vec![Location::Domain("github.com".to_string())],
            vec!["私人".to_string()],
            None,
        )
    }

    fn github_work_entry() -> PasswordEntry {
        PasswordEntry::new(
            EntryId::new("entry-2"),
            "GitHub 公司账号",
            Secret::new("work-secret"),
            vec![Location::Domain("github.com".to_string())],
            vec!["工作".to_string()],
            None,
        )
    }

    #[test]
    fn can_add_entries() {
        let mut vault = Vault::new();

        vault.add_entry(github_private_entry());
        vault.add_entry(github_work_entry());

        assert_eq!(vault.entries().len(), 2);
    }

    #[test]
    fn same_location_can_match_multiple_entries() {
        let mut vault = Vault::new();

        vault.add_entry(github_private_entry());
        vault.add_entry(github_work_entry());

        let matches = vault.match_location("github.com");

        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn can_search_by_title_tag_and_location() {
        let mut vault = Vault::new();
        vault.add_entry(github_private_entry());

        assert_eq!(vault.search("GitHub").len(), 1);
        assert_eq!(vault.search("私人").len(), 1);
        assert_eq!(vault.search("github.com").len(), 1);
    }

    #[test]
    fn can_find_by_id() {
        let mut vault = Vault::new();
        vault.add_entry(github_private_entry());

        let entry = vault.find_by_id(&EntryId::new("entry-1"));

        assert!(entry.is_some());
    }
}
```

本周先不要测试密码显示和隐藏，因为 `Secret::expose()` 还很简单。第三周做加密和敏感数据时再重新审视。

## 9. 第五步：让 CLI 调用 core

第一周 CLI 不需要完整子命令，只需要证明 `pwm-cli` 能调用 `pwm-core`。

建议代码：

```rust
use pwm_core::{EntryId, Location, PasswordEntry, Secret, Vault};

fn main() {
    let mut vault = Vault::new();

    vault.add_entry(PasswordEntry::new(
        EntryId::new("entry-1"),
        "GitHub 私人账号",
        Secret::new("secret"),
        vec![Location::Domain("github.com".to_string())],
        vec!["私人".to_string()],
        None,
    ));

    for entry in vault.match_location("github.com") {
        println!("{} -> {}", entry.title, entry.locations[0].value());
    }
}
```

运行：

```bash
cargo run -p pwm-cli
```

预期输出类似：

```text
GitHub 私人账号 -> github.com
```

## 10. 本周完成标准

你完成第一周后，应该能做到：

- 看懂 `struct` 和 `enum` 在项目里的真实用途。
- 能解释为什么 `EntryId` 和 `Secret` 要单独封装。
- 能解释 `&self` 和 `&mut self` 的区别。
- 能写出一个返回引用的搜索函数。
- 能用测试证明同一个适用位置可以匹配多个密码。

验收命令：

```bash
cargo test --workspace
cargo run -p pwm-cli
```

## 11. 学习记录建议

完成后建议写一篇：

```text
docs/learning/0001-rust-domain-model.md
```

只记录三件事：

```text
1. 我今天学到的 Rust 概念是什么？
2. 它在 pwm 项目里解决了什么问题？
3. 我以后容易忘的点是什么？
```
