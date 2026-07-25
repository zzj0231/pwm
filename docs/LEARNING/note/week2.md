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
