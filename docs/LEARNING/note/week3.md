# 第三周学到的 Rust 概念是什么？

1. for in 也会消耗所有权；
2. impl from
3. clap 定义的 Command 参数类型： 位置参数 / 可选参数
4. clap 定义的参数默认值类型： default_value、 default_value_t
5. cargo 命令
6. 加密流程
7. Result 的 map_err 方法

## 关于 2

From 是 Rust 标准库里的 trait 定义在 std::convert::From 中

```rust
  pub trait From<T> {
    fn from(value: T) -> Self;
  }

  impl From<argon2::Error> for PwmError {
    fn from(error: argon2::Error) -> Self {
        Self::Argon2(error)
    }
  }

  // 为 PwmError 实现 From 所以这里的 Self 指的是 PwmError
```

实现了 From<T> Rust 会为他自动实现 Into trait

```rust
  let e: PwmError = argon2_error.into();
  let e = PwmError::from(argon2_error);
```

## 关于 3 Command 位置参数 / 可选参数

```rust
#[derive(Debug, Subcommand)]
enum Command {
    Search {
        keyword: String,
    },
}
// 没有 #[arg(long)] 的普通字段，默认是位置参数。
// 使用方式：pwm search github
// github 会被解析到 keyword。

#[derive(Debug, Subcommand)]
enum Command {
    Add {
        #[arg(long)]
        title: String,

        #[arg(long)]
        secret: String,
    },
}
// #[arg(long)] 表示长选项参数。
// 使用方式：pwm add --title "GitHub" --secret "123"
// 如果不写 #[arg(long)]，title 和 secret 默认会变成位置参数。

#[derive(Debug, Subcommand)]
enum Command {
    Copy {
        title: String,

        #[arg(long, default_value_t = 30)]
        clear_after: u64,
    },
}
// 一个命令里可以同时有位置参数和选项参数。
// 使用方式：pwm copy "GitHub 私人账号" --clear-after 10
// title 是位置参数；clear_after 是长选项参数。

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long, default_value = "pwm.vault.json")]
    vault: PathBuf,

    #[command(subcommand)]
    command: Command,
}
// #[command(subcommand)] 表示这里接的是子命令。
// 使用方式：pwm --vault my.vault.json list
// --vault 属于全局参数；list/add/search/copy 属于子命令。

#[arg(long)]
tag: Vec<String>,
// Vec<T> 表示这个参数可以出现多次。
// 使用方式：pwm add --tag private --tag github

#[arg(long)]
note: Option<String>,
// Option<T> 表示这个参数可以不传。
// 不传就是 None，传了就是 Some(value)。

#[arg(long)]
verbose: bool,
// bool 常用作开关参数。
// 使用方式：pwm list --verbose
// 不传是 false，传了是 true。

// 总结：
// 字段没有 #[arg(long)]：默认是位置参数，例如 keyword: String。
// 字段有 #[arg(long)]：是长选项参数，例如 --title、--secret。
// Option<T>：可传可不传。
// Vec<T>：可以重复传多次。
// bool：常用作开关。
// #[command(subcommand)]：表示这里接子命令。

```

## 关于 4 clap 定义的参数默认值类型

```rust
#[arg(long, default_value = "30")]
clear_after: u64,
// default_value 使用字符串默认值。
// clap 先拿到 "30"，再把它解析成字段声明的类型 u64。
// 适合路径、文本，或者本来就想按命令行字符串来写的默认值。

#[arg(long, default_value_t = 30)]
clear_after: u64,
// default_value_t 使用 Rust 表达式默认值。
// 这里的 30 是 Rust 数字，不是字符串；字段类型是 u64，所以最终得到 u64。
// 适合数字、bool、枚举等已经能直接写成 Rust 值的默认值。

const DEFAULT_CLEAR_AFTER: u64 = 30;

#[arg(long, default_value_t = DEFAULT_CLEAR_AFTER)]
clear_after: u64,
// default_value_t 也可以使用常量。

#[arg(long, default_values_t = vec![String::from("private")])]
tags: Vec<String>,
// default_values_t 用于多个默认值，常见于 Vec<T>。

#[arg(long, default_value_if("mode", "dev", Some("debug")))]
level: String,
// default_value_if 表示条件默认值。
// 例子：如果 mode 参数等于 dev，并且用户没有传 level，就让 level 默认为 "debug"。

// 总结：
// default_value    = 字符串默认值，例如 "30"
// default_value_t  = Rust 类型默认值，例如 30
// default_values_t = 多个 Rust 类型默认值，例如 Vec<String>
// default_value_if = 满足某个条件时使用的默认值
```

## 关于 5 cargo 命令

```text
cargo new project_name
// 创建一个新的 Rust 项目。

cargo build
// 编译项目，生成 target/debug/ 下的可执行文件；不会运行程序。
// 在当前 pwm 这种 virtual workspace 根目录执行时，会构建默认 workspace 成员。

cargo run
// 先编译，再运行程序；如果源码没有变化，会复用已有构建结果。
// 只有一个可运行二进制时可以直接用；workspace 有多个包时，最好用 -p 指定包。

cargo run -p crate_name
// 运行 workspace 里的某个包。-p 是 --package 的缩写。
// 例子：cargo run -p pwm-cli

cargo run -p pwm-cli -- add --title "GitHub" --secret "123"
// -- 前面是 cargo 的参数，-- 后面是传给自己程序的参数。

cargo check
// 只做类型检查和编译检查，不生成最终可执行文件；速度通常比 cargo build 快。
// 适合写代码时快速确认有没有编译错误。

cargo test
// 编译并运行测试。

cargo add package_name
// 添加依赖包，会修改 Cargo.toml。
// 在 workspace 里如果 Cargo 不知道要改哪个包，需要用 -p 指定：
// cargo add -p pwm-cli rpassword

cargo build、cargo run、cargo test、cargo check
// 这些命令都需要解析依赖，因此都可能生成或更新 Cargo.lock。
```

关于发布 / 打包命令

```text
cargo test --workspace
// 发布前先跑全部测试，确认 workspace 里的包都没坏。

cargo build --release -p pwm-cli
// 用 release 模式编译 pwm-cli。
// -p pwm-cli 指的是 Cargo package 名，不一定等于用户最终敲的命令名。
// release 产物更适合发给别人，体积和运行性能通常比 debug 更好。

// 如果 crates/pwm-cli/Cargo.toml 没有配置 [[bin]]，默认产物名来自 package name：
// target/release/pwm-cli.exe

// 如果希望产物直接叫 pwm.exe，可以在 crates/pwm-cli/Cargo.toml 里加：
// [[bin]]
// name = "pwm"
// path = "src/main.rs"

target/release/pwm.exe
// 配置 [[bin]] name = "pwm" 后，Windows 下编译出来的可执行文件位置。

#[command(name = "pwm")]
// 这是 clap 的命令显示名，影响 --help 里的名字；
// 它不负责决定 release 产物文件名，产物文件名由 Cargo 的 package/bin 配置决定。

target/debug/
// debug 构建产物目录，适合开发调试，不适合作为正式发布包。

target/release/
// release 构建产物目录，适合作为正式发布包。

pwm.exe --help
// 用户拿到 exe 后，可以先用 --help 验证程序能运行。

.\pwm.exe --help
// Windows PowerShell 在当前目录运行 exe 时，通常要加 .\。

Compress-Archive -Path .\pwm.exe, .\README.md -DestinationPath .\pwm-windows-x86_64.zip
// PowerShell 打 zip 包示例。
// 发给没有 Cargo 的用户时，给 zip + 使用说明即可。

// 如果要让用户在任何目录直接输入 pwm：
// 1. 把 pwm.exe 放到固定目录，例如 C:\Tools\pwm\
// 2. 把 C:\Tools\pwm\ 加到系统 PATH
// 3. 重新打开终端
// 4. 输入 pwm --help
```

## 关于 6 密码 建立流程

对存储密码的 vault 进行加密；加密后按照 EncryptedVault 格式进行保存

```rust
pub struct EncryptedVault {
    pub version: u32,
    pub salt: String,
    pub nonce: String,
    pub kdf: KdfConfig,
    pub cipher: CipherConfig,
    pub ciphertxt: String,
}
```

加密流程：

1. masterpassword + salt 生成加密密匙 (KDF：argon2 算法)
2. 密匙 + nonce (随机数) 生成 mask 遮罩 (xchacha 算法)
3. mask + 明文 -> 密文 （加密原理是 XOR ，解密时用相同 XOR 进行还原）
4. 存储： salt、nonce、密文、kdf(签名算法)、cipher(加密算法)

KDF:KDF 是 Key Derivation Function 的缩写，中文通常叫 密钥派生函数。
它不是某一个固定函数名，而是一类算法的统称：把“人类能记住的密码”转换成“加密算法能用的固定长度密钥”。

## 关于 7：`map_err` 方法

`map_err` 是 `Result<T, E>` 提供的错误转换方法：

```rust
let cipher = XChaCha20Poly1305::new_from_slice(&key)
    .map_err(|_| PwmError::InvalidVaultFormat("invalid key length".to_string()))?;
```

`new_from_slice(&key)` 返回一个 `Result`：

```text
Result<XChaCha20Poly1305, 原始错误>
```

经过 `map_err` 后变成：

```text
Result<XChaCha20Poly1305, PwmError>
```

`map_err` 只转换 `Err` 中的错误，不会改变 `Ok` 中的加密器：

```rust
result.map_err(|原始错误| 新错误)
```

这里的闭包：

```rust
|_| PwmError::InvalidVaultFormat(...)
```

- `|_|`：接收原始错误，但不使用它，因此原始错误信息会被丢弃。
- 闭包后面的表达式：创建并返回一个新的 `PwmError`。
- `?`：如果结果是 `Err`，立即从当前函数返回；如果是 `Ok`，取出其中的加密器。

等价的 `match` 写法：

```rust
let cipher = match XChaCha20Poly1305::new_from_slice(&key) {
    Ok(cipher) => cipher,
    Err(_) => {
        return Err(PwmError::InvalidVaultFormat(
            "invalid key length".to_string(),
        ));
    }
};
```

# 本周 pwm 完成的设计

1. 引入 crypto.rs 声明 vault 文件加解密方法
   1. encrypt_vault 文件加密方法
   2. decrypt_vault 文件解密方法
   3. 加密核心： kdf(mastpassword + salt) = 加密私匙 key
      chacha(key + nonce + 文件内容) = 加密内容
      解密核心： chacha(key + nonce + 加密内容) = 文件内容
2. storage 中 init、load、save 方法改造，引入文件加密和解密功能
3. CLI 交互命令
   1. INIT命令：初始化文件
   2. ADD命令： 添加条目
   3. LIST命令: 展示所有条目
   4. SEARCH命令： 根据关键字搜索 (title、location、tags)
   5. MATCH命令：根据 location 匹配
   6. Copy 命令： 赋值密码函数
      目前问题： 缺少删除、编辑指令； 运行每个命令需要密码，解密文件
4. 与命令行有关的包
   1. clap
   2. io
   3. crossterm

# 我以后容易忘的点是什么？
