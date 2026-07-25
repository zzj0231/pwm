# 第一周学到的 Rust 概念是什么？

熟悉几个概念：

1.  编辑器注入 #[derive()]
2.  引用、借用
3.  普通结构体、元组结构体、
4.  枚举
5.  解构枚举值
6.  声明模块、模块引入

## 关于引入的 trait

由于密码ID是单独的元组Struct 引入 Clone、Debug、PartialEq、Eq 可以方便的完成
xxx.id === 'xxx' 这种对比
xxx.id.clone() 这种克隆
println() 打印

在实现 Vault(保险库) 时 引入了 Default 帮助我们快速初始化

```rust
String::default()      // ""
Vec::<T>::default()    // []
Option::<T>::default() // None
bool::default()        // false
i32::default()         // 0
HashMap::default()     // 空 map
```

```rust
    pub fn new() -> Self {
        Self::default()
    }
```

## 关于模块的概念

在 rust 中模块的引入需要分为两步：
声明

```rust
  pub mod model
  pub mod vault
```

使用： 直接通过路径或者use来引入，使用use的好处不用重复路径书写

```rust
  pub use mode::{EntryId, Secert}
```

> > 声明 pub use 相当于将使用的模块 API 从当前文件中导出

```rust
  // 在 pwm-cli
  use pwm_ccore::{EntryId, Secert}
```

同一模块树下使用 use 引入模块时，有三种写法 use crate(绝对路径) 、use self(相对，代表当前模块)、use 模块名(当前文件声明的)

rust 中的模块命名都是以文件的形式来约定的，模块内部默认都是私有访问不到，只有声明 pub 才是公有的； rustc 会将 src/lib.rs、src/main.rc 分别视作单元包的根节点(crate)。编译时会分别创建以 lib
和 main 为 crate 的模块树；通常我们以 lib 管理核心逻辑，将库模块都声明在 lib 下；而 main 通过包名来使用库导出的 api。相同模块不要即在 lib 又在 main下声明，编译时会将这个模块同时放在lib下和main下

```rust
// lib.rs
pub mod model;
pub mod vault;

// main.rs
use pwm_core::Vault;

```

**Rust 模块树设计哲学**
Rust 更强调显式模块树：

1. 哪些文件属于 crate，要由 mod 明确声明
2. 哪些东西对外可见，要由 pub 明确声明
3. 哪些 API 暴露给外部，通常由 lib.rs 统一组织

# 本周 pwm 完成的设计

1. 初始化核心的数据模型

1) ID类型 EntryId (struct(string))
2) 密码类型 Secert (struct(string))
3) 位置类型 Location (enum) 目前有 domain、app、wifi、device、other
4) Password 结构体: id(EnrtyId)、secert(Secert)、locations(Location)、title(string)、node、tag

2. 存储容器 Vault 动态数组存放 Password

1) 初始化空数组的方法
2) add_enrty 方法
3) entries 返回所有条目方法
4) find_by_id
5) search 根据 keyword 匹配 title | locations | tags

# 我以后容易忘的点是什么？

1. 我觉得的 Rust 语言真的和JS有很大差别；即使对于最基本的字符串，你需要记着方法返回的是 &str 还是 String，入参是 &str 还是 String

```rust
&str     // 借来的字符串视图
String   // 拥有所有权、可增长的字符串
```

String 如果转化成 &str：

1. 可以使用 String::from("xxx").as_str()
2. 可以直接使用 &String::from("xxx")

&str 转化成 String

1. "xxx".to_string()
2. "xxx".into()

into() 是 Rust 的通用转换方法，让函数可以接收更宽的输入类型，然后在内部统一转成自己真正需要的类型。如果需要拥有一个 String，通常会把参数写成 impl Into<String> 这样既可接受 String 也可以接收 &str

访问元组结构的元素： 变量.0、变量.1

pub fn value(&self) 中的 &self 是 self: &Self 的简写 Self 是当前结构类型的简写

对于字符串变量来说，都是 &str 类型。因为他们是对原始字符串的借用； "xxx".to_lowercase() 都会转化为新的 String ，因为小写后的结果不会存在于原来的字符串里

这个函数只是“看一下”字符串吗？用 &str
这个函数要“保存起来”吗？用 String
这个方法会不会生成新内容？如果会，通常返回 String
这个方法只是借出内部内容？通常返回 &str

2. &&PassWordEnrty 是 &PassWordEnrty 的引用，而不是解引用

```rust
  self.entries.iter().find(|entry| &entry.id == id)

  iter 会把返回元素的引用；
  find 方法由于需要最终返回一个元素，所以会把入参自动改成引用
  因此入参类型是 &&PassWordEnrty 即 PassWordEntry 引用的引用，当你访问元素 id 时
  Rust 会自动解引用，返回一个 String 所以在作比较时，要写 &entry.id == id
```

3. 数组想要遍历需要先转化为 iter 器类型，最后再通过 collect 方法转化过来

Rust 非常在意所有权，同一个 Vec<T> 有三种常见遍历方式：

```rust
vec.iter()       // 借用遍历，得到 &T
vec.iter_mut()   // 可变借用遍历，得到 &mut T
vec.into_iter()  // 消耗 vec，得到 T, 之后不能用 vec
```

为什么调用 any、filter 都不会产生数组？
因为 rust 设计是最小中间成果，不想JS没执行完都会产生数组，而在 Rust 中执行 any 和 filter 只会在内存中产生一个规则的描述：

```rust
Filter {
  inner: entries.iter(),
  predicate: |e| e.matches_keyword(keyword)
}
```

按规则执行是在执行 .collect() 时才会消费迭代器，完成新的数组生成

Rust 是一门需要实践才能建立直觉的语言。通过 Vec、切片和迭代器的链式调用，我能看到 Rust 如何把遍历、筛选和最终收集拆开，让惰性计算、内存分配和所有权流动更加显式；通过区分 &str 和 String，我开始理解“借用视图”和“拥有数据”的差别，以及函数签名如何表达是否分配、是否保存数据；通过定义 EntryId(String) 这样的 newtype，我能感受到 Rust 在领域建模上的优势：即使底层都是 String，也可以用类型把不同业务概念区分开，减少误用。

Rust 没有前端那种以资源打包为核心的 webpack/Vite；Rust 用 Cargo + rustc 在编译期解析依赖和 feature，通过 feature 控制 crate 的可选代码是否参与编译。

那比如像 js 压缩代码，ugly 之类的操作都是 rustc 再做吗？
前端 JS 的压缩通常做这些：
删除空格、注释
缩短变量名
合并表达式
tree shaking
输出更小的 JS 文本
因为 JS 最终还是文本代码，要发给浏览器执行，所以要“压缩文本”。

JS minify 是把文本代码变小；Rust release build 是把源码编译成更优的机器码。

Rust 最终通常不是发源码，而是编译成机器码二进制；
所以 Rust 不需要把源码“uglify”。它做的是编译优化，比如：
函数内联
删除无用代码
常量折叠
循环优化
去掉没用的泛型实例
优化内存布局/调用

Deserialize 和 Serialize 不是 struct，它们是 trait
Serialize / Deserialize 是 serde 提供的 trait，表示一个类型具备“可序列化/可反序列化”的能力；#[derive(...)] 是让 Rust 自动帮你的 struct 实现这些 trait。

# 第二周学到的 Rust 概念是什么？

1. 错误处理
2. 宏的概念: 在编译期帮你生成代码的代码。
3. 返回类型 Result<T, E>
4. 为枚举实现特征
5. struct ： 数据 + 行为 (定义方法) rust 将数据和方法的定义分开，方法在 impl 块中实现然后绑定在这个类型上
6. 类型插口 AsRef，意义这个类型可以被借用成另一种引用类型: impl AsRef<Path>
7. ？ 错误提前返回运算符； unwrape() 只要不ok提前报错
8. thiserror:Error thiserror 提供的宏
9. clap 命令行解析库

什么是宏？
宏是在编译时展开。比如：
println!("hello {}", name);
println! 不是普通函数，后面有个 !，说明它是宏。编译器会先把它展开成更底层的打印代码，然后再编译。
为什么需要宏: 它可以接受不固定数量的参数。普通函数参数数量通常是固定的，但宏可以处理这种“语法级别”的模式。

#[derive(Debug, thiserror::Error)]
这是 derive 宏。它会根据你的 enum/struct 自动生成实现代码。

```js
   #[derive(thiserror::Error)]
   enum PwmError {
    #[error("vault not found: {0}")]
    VaultNotFound(String),
   }

   impl std::fmt::Display for PwmError {
    // 根据 #[error(...)] 输出错误文本
   }
   impl std::error::Error for PwmError {}
```

前端类比的话，宏有点像 Babel 插件、TS transformer、Vue SFC 编译、React JSX 编译：你写的是一种更方便的语法，编译阶段把它变成普通代码。

Rust 为什么将数据和方法分开设计
主要是因为 Rust 不想走传统 OOP 的“class + 继承”路线，而是选择了更组合式、更明确的模型。

```js
 struct / enum  定义数据是什么
 impl           给某个具体类型添加方法
 trait          定义某种能力/接口

 第一，数据本身更纯粹。
 第二，Rust 不需要继承,Rust 更倾向于组合
 第三 普通方法、默认构造能力、序列化能力，都可以分别实现。这样库作者、宏、标准库 trait、第三方生态都能围绕同一个类型扩展能力。
```

什么是路径引用？

````js
init_vault("pwm.vault.json");
init_vault(String::from("pwm.vault.json"));
init_vault(std::path::Path::new "pwm.vault.json"());
init_vault(std::path::PathBuf::from("pwm.vault.json"));

as_ref() 的作用是：把一个值安全、低成本地借用成另一种引用形式。
```rust
 1. 不复制数据
 2. 不转移所有权
 3. 只产生一个引用
 4. 转换规则必须由类型提前实现
````

impl AsRef<Path>: 必须能提供 fn as_ref(&self) -> &Path 的类

&str
String
Path
PathBuf
&Path
&PathBuf

````

? 是 try catch 的简写

```js
let vault: Vault = serde_json::from_str(&content)?;


let vault: Vault = match serde_json::from_str(&content) {
    Ok(vault) => vault,
    Err(error) => return Err(error.into()),
};
````

clap 命令行解析库

1. 对于一个命令行来说，包括两部分： 全局参数、子命令、子命令采参数

```rust
#[derive(Debug, Parser)]
#[command(name = "pwm")]
#[command(about = "A local password manager")]
 struct Cli {
   #[arg(long, default_value = DEFAULT_VAULT_PATH)]   // long 表示是 --args 这是 cli 的全局参数
   vault: PathBuf

   #[command(subcommand)]
    command: Command,           // 声明 cli 的子命令 用 struct
 }

```

thiserror:: Error 会自动帮你实现:
std::fmt::Display — 人类可读的错误信息（来自每个 variant 上的 #[error("...")]）
std::error::Error — Rust 的“正式错误类型”接口
所以 thiserror::Error 最终让 PwmError 成为标准错误类型，能配合 ?、Result、main -> PwmResult<()> 使用。

pwm [全局参数] <子命令> [子命令参数]
全局参数影响整个程序运行
子命令决定这次要做什么
子命令参数只服务于这个子命令

# 本周 pwm 完成的设计

1. 设计 PWM 的业务 Error 枚举：
   1. 初始文件已经存在
   2. 文件路径不存在
   3. IO模块错误归纳成枚举
   4. JSON序列化/反序列化失败归纳成枚举
   5. 未查找到 Entry

2. 存储操作相关的模块 stroage
   1. 初始化密码文件(init_vault)
   2. 加载密码文件(load_vault)
   3. 保存密码文件(save_vault)

# 我以后容易忘的点是什么？

1. 在 rust 中 struct 和 enum 好像是业务的基本组成单元，基本所有库 mod 下面都是用 struct 来组织

2. rust 为什么需要宏

```rust
rust 有几个特点
1) 静态类型 → 需要编译期生成代码
2) 没有函数重载
3) 没有传统可变参数函数
4) 强调零成本抽象
5) 希望编译期检查尽可能多的问题

Rust 使用宏是补足 Rust 这套设计选择带来的表达压力。
关于1）不支持函数传任意数量参数，否则只有运行时才能知道所有参数类型。宏可以在编译期支持任意参数的传递，帮你检查所有参数的正确性；
关于4) 宏允许你定义特殊语法，在编译期间他帮你展开成普通代码，类似 JSX 语法糖；这个是零成本抽象，意思是运行时没有额外的存储
关于2) rust 的函数签名是唯一的，不存在一个函数可以支持多种参数形式
print(int x);
print(string s);
print(int x, string s);
宏可以补足这种不足
vec![1, 2, 3]  //  放入三个元素
vec![0; 10]   //  创建十个 0
Rust 更愿意把多态交给 trait 和泛型，而不是交给同名函数重载。

总结：rust 希望
像 JS 一样写起来方便
像静态语言一样编译期检查
像 C/C++ 一样低运行时开销
又不想引入太复杂的函数重载规则



宏主要的作用：
1. 生成重复代码
2. 支持特殊调用语法
3. 在编译期拿到调用位置、表达式文本
4. 在零运行时成本的前提下抽象代码
5. 弥补语言本身表达能力不够方便的地方

普通函数：处理固定形状的值计算
泛型：让同一段代码适配不同类型
trait：表达“某个类型具备某种能力”
enum / Result：表达状态和失败
宏：在编译期处理代码形状，生成代码

宏不是 Rust 的“日常替代函数工具”，而是当函数、泛型、trait 都表达不了某种调用形式时，Rust 提供的编译期扩展机制。
```

3.  rust 设计哲学

1) 不要让同一个名字靠一堆隐含规则变出很多含义；
2) 如果多个类型共享能力，就把这个能力显式建模成 trait。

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

1. 引入 crypto.rs 声明文件加密方法
2. storage 中 init、load、save 方法改造，引入文件加密和解密功能
3. CLI 交互支持密码显示和隐藏
4. CLI 交互支持复制密码到剪贴板

# 我以后容易忘的点是什么？
