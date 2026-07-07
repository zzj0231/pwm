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

# 第二周学到的 Rust 概念是什么？

# 本周 pwm 完成的设计

# 我以后容易忘的点是什么？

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
