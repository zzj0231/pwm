# Rust Password Manager Plan

## 1. Product Direction

第一版目标是做一个本地优先的密码维护工具，解决浏览器默认密码管理器容易按网站名称合并、覆盖，以及电脑和手机之间难以统一查看的问题。

核心原则：

- 用户可以自定义密码名称。
- 密码不直接绑定到网站名称。
- 一个密码条目可以绑定多个适用位置。
- 一个适用位置也可以对应多个密码条目。
- 真正唯一的是系统内部生成的 `entry_id`，不是名称、账号或网站域名。
- 第一版先完成本地加密密码库和 Rust CLI，后续再扩展桌面端、手机端、浏览器扩展和同步服务。

## 2. First Version Form

第一版建议做成：

```text
Rust core library + CLI + encrypted vault file
```

组成：

- `pwm-core`：负责数据模型、加密、解密、搜索、匹配。
- `pwm-cli`：负责命令行交互。
- `vault` 文件：本地加密密码库，后续可以通过云盘、WebDAV 或自建服务同步。

第一版不优先做：

- 浏览器自动填充。
- 云同步服务。
- 手机 App。
- 多人共享。
- 生物识别。
- 复杂权限模型。

## 3. Core Fields

创建密码时，用户只需要理解四类字段：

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

这四类字段背后的含义：

- `名称`：用户给密码起的名字，可以重复。
- `密码`：真实 secret，可以是登录密码、PIN、Wi-Fi 密码、恢复码等。
- `适用位置`：用于搜索和匹配的索引，例如网站域名、App 名、设备名。
- `标签`：用于分类，例如私人、工作、银行、家庭。

## 4. Uniqueness Rule

不要强制这些字段唯一：

- 名称不唯一。
- 账号不唯一。
- 网站域名不唯一。
- App 名不唯一。
- 设备名不唯一。

真正唯一的是内部 ID：

```text
entry_id
```

原因：

- 同一个网站可能有多个账号，例如 GitHub 私人账号和 GitHub 公司账号。
- 很多密码没有账号，例如 iPad 锁屏密码、Wi-Fi 密码、门锁密码、银行卡 PIN。
- 名称是给人看的，不应该强迫用户为了唯一性写很别扭的名字。

## 5. Data Model

第一版可以先使用下面的模型：

```rust
struct PasswordEntry {
    id: EntryId,
    title: String,
    secret: Secret,
    locations: Vec<Location>,
    tags: Vec<String>,
    note: Option<String>,
    created_at: DateTime,
    updated_at: DateTime,
}

enum Location {
    Domain(String),
    App(String),
    Device(String),
    Wifi(String),
    Other(String),
}
```

后续如果需要更强的匹配能力，可以把 `Location` 升级为 `MatchRule`：

```rust
struct MatchRule {
    id: RuleId,
    entry_id: EntryId,
    kind: MatchRuleKind,
    value: String,
    match_mode: MatchMode,
}

enum MatchRuleKind {
    Domain,
    Url,
    App,
    Device,
    Wifi,
    Keyword,
    Other,
}

enum MatchMode {
    Exact,
    Subdomain,
    Contains,
}
```

第一版不需要一开始暴露 `MatchRule` 这个概念。用户只看到“适用位置”，程序内部负责转换。

## 6. Guided Creation Flow

创建密码时使用引导式流程，而不是直接让用户填复杂表单。

命令：

```bash
pm add
```

交互流程：

```text
这个密码用于哪里？
1. 网站
2. App
3. 设备
4. Wi-Fi
5. 其他
```

如果选择网站：

```text
请输入网站域名
例如：github.com、google.com、taobao.com
```

如果选择 App：

```text
请输入 App 名称
例如：微信、Notion、GitHub Desktop
```

如果选择设备：

```text
请输入设备名称
例如：我的 iPad Pro、公司电脑、家里路由器
```

如果选择 Wi-Fi：

```text
请输入 Wi-Fi 名称
例如：Home-5G、Office-WiFi
```

然后继续询问：

```text
名称：例如 GitHub 私人账号
密码：手动输入 / 自动生成
标签：例如 私人、工作、银行
备注：可选
```

完成后提示：

```text
已创建：GitHub 私人账号
已添加适用位置：网站 github.com
```

## 7. Duplicate Reminder

`适用位置` 不强制唯一，但创建时需要提醒。

例如用户新增 `github.com`，系统发现已有条目：

```text
已存在 2 个适用于 github.com 的密码：
1. GitHub 私人账号
2. GitHub 公司账号

是否继续创建？
```

这样既允许一个网站对应多个账号，又能减少误建重复密码。

## 8. Search And Match

第一版需要支持：

```bash
pm search github
pm match github.com
pm list --tag 私人
pm get "GitHub 私人账号"
pm copy "GitHub 私人账号"
```

匹配行为示例：

```text
输入: github.com

匹配结果:
1. GitHub 私人账号
2. GitHub 公司账号
```

系统不应该自动覆盖或自动替用户选择密码，而是把候选项列出来，让用户选择。

## 9. Encryption And Storage

第一版建议：

- 主密码只用于本地解锁，不上传、不保存明文。
- 使用 `Argon2id` 从主密码派生加密 key。
- 使用 `XChaCha20-Poly1305` 或 `AES-256-GCM` 加密整个 vault。
- vault 文件只保存密文。
- 导出备份仍然是密文。

推荐 Rust crate：

```toml
argon2
chacha20poly1305
rand
serde
serde_json
uuid
chrono
clap
rpassword
arboard
zeroize
```

## 10. Desktop And Mobile Roadmap

后续扩展桌面端和手机端时，不应该重写密码管理逻辑。核心思路是把 Rust 代码沉淀成稳定的 core library，CLI、桌面端、手机端都只调用同一套核心能力。

推荐长期形态：

```text
pwm-core
  数据模型、加密解密、vault 读写、搜索匹配、导入导出、同步合并

pwm-cli
  命令行入口，适合第一版验证核心流程

pwm-desktop
  桌面端 UI，调用 pwm-core

pwm-mobile
  手机端 UI，调用 pwm-core 或通过 FFI 调用核心能力

pwm-sync
  可选同步层，只传输加密后的 vault 数据
```

### 10.1 Desktop App

桌面端建议优先使用 `Tauri + Rust`。

原因：

- Rust core 可以直接复用。
- Tauri 体积比 Electron 小。
- 适合做本地文件、剪贴板、系统托盘、自动锁定等能力。
- UI 可以使用 Web 技术实现，后续和浏览器扩展共享部分页面组件。

桌面端应该负责：

- 图形化创建、编辑、删除密码条目。
- 展示同一适用位置下的多个候选密码。
- 本地解锁和自动锁定。
- 复制密码后定时清空剪贴板。
- vault 文件备份、导入、导出。
- 后续配置同步方式。

桌面端不应该负责：

- 自己实现一套加密逻辑。
- 自己定义一套和 CLI 不兼容的数据模型。
- 把主密码上传到服务器。

桌面端调用关系：

```text
Tauri UI -> Tauri command -> pwm-core -> encrypted vault file
```

### 10.2 Mobile App

手机端的目标不是一开始取代桌面端，而是让用户可以随时查看、复制和使用密码。

手机端可以分阶段实现：

```text
阶段 1：只读查看
阶段 2：新增和编辑密码
阶段 3：系统自动填充
阶段 4：生物识别解锁本地 key
```

手机端应该负责：

- 解锁本地加密 vault。
- 搜索名称、标签、适用位置。
- 查看同一网站、App、设备对应的多个候选密码。
- 复制密码并自动清空剪贴板。
- 后续接入系统级自动填充。

手机端技术路线可以有两种：

```text
路线 A：Flutter / React Native + Rust FFI
路线 B：原生 iOS / Android + Rust FFI
```

第一阶段更推荐路线 A，因为开发速度更快；如果后续要深度接入系统自动填充，再补充原生能力。

手机端调用关系：

```text
Mobile UI -> Rust FFI -> pwm-core -> encrypted local vault
```

### 10.3 Sync Strategy

同步必须遵守一个原则：

```text
云端只保存密文，解密只发生在用户设备上。
```

同步可以分阶段：

```text
阶段 1：手动同步 vault 文件
阶段 2：云盘 / WebDAV 同步密文文件
阶段 3：自建同步服务
阶段 4：多设备增量同步和冲突合并
```

第一版不需要同步服务，但 vault 文件格式需要提前考虑：

- vault 有明确版本号。
- 每个 entry 有稳定 `entry_id`。
- 每个 entry 有 `created_at` 和 `updated_at`。
- 删除操作后续可以使用 tombstone 记录，方便多设备合并。
- 同步冲突时不要静默覆盖，应该保留两个版本并提示用户选择。

同步服务不应该知道：

- 主密码。
- 明文密码。
- 明文标签。
- 明文适用位置。
- 用户搜索记录。

### 10.4 Browser Extension

浏览器扩展可以放在桌面端和手机端之后。

原因：

- 浏览器扩展需要处理网页注入、权限、自动填充和钓鱼网站风险。
- 过早做扩展会让安全边界变复杂。
- 先有稳定的 core、vault 格式和桌面端管理能力，再做扩展更稳。

浏览器扩展应该只做：

- 读取当前域名。
- 向本地桌面端或本地服务请求候选条目。
- 展示候选密码，不自动替用户覆盖选择。
- 在用户确认后填充。

浏览器扩展不应该长期保存明文 vault。

推荐调用关系：

```text
Browser Extension -> local desktop bridge -> pwm-core -> encrypted vault
```

### 10.5 Recommended Evolution Order

建议按下面顺序扩展：

```text
1. Rust CLI
2. Rust core library 拆分
3. Tauri 桌面端
4. 手动 / 云盘密文同步
5. 手机端只读查看
6. 手机端编辑和本地解锁优化
7. 浏览器扩展
8. 自建同步服务和冲突合并
```

这个顺序可以保证每一步都复用前一步的核心能力，而不是为了新端重新设计一套密码模型。

## 11. MVP Definition

第一版完成标准：

- 可以初始化加密密码库。
- 可以用主密码解锁密码库。
- 可以创建密码条目。
- 创建时有适用位置引导。
- 名称、密码、适用位置、标签四类字段可用。
- 一个适用位置可以对应多个密码条目。
- 可以按名称、适用位置、标签搜索。
- 可以复制密码到剪贴板。
- 可以导出加密备份。

一句话定义：

```text
用户只需要回答“这个密码叫什么、密码是什么、在哪里用、怎么分类”，系统负责把它变成可搜索、可匹配、可同步的加密密码条目。
```
