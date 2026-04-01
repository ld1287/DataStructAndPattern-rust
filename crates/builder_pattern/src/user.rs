/// 建造者模式 —— 类型状态 + 必填/可选字段分离示例
///
/// # 设计要点
///
/// 本文件在 `car2.rs` 类型状态（Typestate）模式的基础上，引入了两个新概念：
///
/// ## 1. 用 `UserBuilder<()>` 作为 `new()` 的入口
///
/// `car2.rs` 中 `new()` 定义在 `CarBuilder<ModelStep>` 上，
/// 而本文件将 `new()` 定义在 `UserBuilder<()>` 上（`()` 即 unit 类型，表示"未开始"）。
/// 这样做的好处是：`()` 不对应任何业务步骤，语义上更清晰地表达"初始空状态"，
/// 与后续步骤类型（`UsernameStep`、`EmailStep`、`FinalStep`）完全解耦。
///
/// ## 2. 必填字段 vs 可选字段分离
///
/// | 字段       | 是否必填 | 类型             | 处理方式                          |
/// |----------|------|----------------|-------------------------------|
/// | username | ✅ 必填 | `String`        | 类型状态强制第一步设置，`build()` 中 `unwrap()` |
/// | email    | ✅ 必填 | `String`        | 类型状态强制第二步设置，`build()` 中 `unwrap()` |
/// | age      | ❌ 可选 | `Option<u8>`    | 在 `FinalStep` 随时设置，不设置则为 `None` |
/// | bio      | ❌ 可选 | `Option<String>`| 在 `FinalStep` 随时设置，不设置则为 `None` |
///
/// 必填字段由类型状态在编译期强制保证，可选字段直接保留为 `Option` 传入最终产品。
///
/// # 强制调用顺序
///
/// ```
/// UserBuilder::new()                  // UserBuilder<()>       → 初始状态
///     .username("john_doe")           // UserBuilder<EmailStep>→ 必填：用户名
///     .email("john@example.com")      // UserBuilder<FinalStep>→ 必填：邮箱
///     .age(30)                        // UserBuilder<FinalStep>→ 可选：年龄
///     .bio("Software developer")      // UserBuilder<FinalStep>→ 可选：简介
///     .build();                       // User                  → 构建完成
/// ```
///
/// 跳过 `username()` 或 `email()` 直接调用后续方法，编译器会直接报错。

// ─────────────────────────────────────────────
// 最终产品
// ─────────────────────────────────────────────

/// 最终产品：一个用户信息对象。
///
/// - `username` 和 `email` 是**必填字段**，类型为 `String`（非 Option），
///   表示合法的 `User` 实例中这两个字段必然有值。
/// - `age` 和 `bio` 是**可选字段**，类型为 `Option<T>`，
///   表示用户可以不提供这些信息，值为 `None` 是完全合法的状态。
struct User {
    username: String,      // 用户名（必填，唯一标识用户）
    email: String,         // 电子邮箱（必填，用于通知和登录）
    age: Option<u8>,       // 年龄（可选，u8 范围 0~255，足够表示人类年龄）
    bio: Option<String>,   // 个人简介（可选，自由文本描述）
}

// ─────────────────────────────────────────────
// 步骤标记类型
// ─────────────────────────────────────────────

/// 步骤一标记：表示"需要设置用户名"的状态。
///
/// `UserBuilder<UsernameStep>` 上只有 `username()` 方法，
/// 编译器阻止在此状态下调用 `email()`、`age()` 等方法。
struct UsernameStep {}

/// 步骤二标记：表示"用户名已设置，需要设置邮箱"的状态。
///
/// `UserBuilder<EmailStep>` 上只有 `email()` 方法，
/// 只有完成 `username()` 后才能进入此状态。
struct EmailStep {}

/// 终态标记：表示"必填字段均已设置，可设置可选字段或直接构建"的状态。
///
/// `UserBuilder<FinalStep>` 上暴露了 `age()`、`bio()` 和 `build()` 三个方法：
/// - `age()` 和 `bio()` 可选调用，顺序不限，可重复调用（后者覆盖前者）
/// - `build()` 随时可调用，将当前状态组装为最终的 `User`
struct FinalStep {}

// ─────────────────────────────────────────────
// 泛型建造者结构体
// ─────────────────────────────────────────────

/// 类型状态用户建造者。
///
/// 泛型参数 `T` 记录当前所处的构建阶段，随着每次方法调用推进到下一个类型。
/// 字段存储与 `car2.rs` 相同，全部以 `Option<T>` 保存中间状态。
///
/// # `_marker` 字段的作用
///
/// `PhantomData<T>` 是零大小类型（ZST），运行时不占任何内存。
/// 它的唯一作用是让编译器"感知"泛型参数 `T`，使类型状态检查得以生效。
/// 如果去掉它，编译器会报错：`parameter 'T' is never used`。
struct UserBuilder<T> {
    username: Option<String>,
    email: Option<String>,
    age: Option<u8>,
    bio: Option<String>,
    /// 零大小步骤标记，仅在编译期使用，运行时不占内存
    _marker: std::marker::PhantomData<T>,
}

// ─────────────────────────────────────────────
// 入口：UserBuilder<()> —— 初始空状态
// ─────────────────────────────────────────────

impl UserBuilder<()> {
    /// 创建建造者，初始泛型参数为 `()`（unit 类型），表示"尚未开始任何步骤"。
    ///
    /// # 为什么用 `UserBuilder<()>` 而非 `UserBuilder<UsernameStep>`？
    ///
    /// 将 `new()` 定义在 `UserBuilder<()>` 上，而不是 `UserBuilder<UsernameStep>`，
    /// 是一种更清晰的设计：
    /// - `()` 语义上代表"空/无"，明确表示这是构建前的初始状态
    /// - `UsernameStep` 代表"正在进行用户名步骤"，是业务状态，不适合作为初始值
    /// - 二者分离后，`impl UserBuilder<UsernameStep>` 只需关注 `username()` 方法本身
    ///
    /// 返回类型是 `UserBuilder<UsernameStep>`，调用方拿到的已经是第一步状态。
    fn new() -> UserBuilder<UsernameStep> {
        UserBuilder {
            username: None,
            email: None,
            age: None,
            bio: None,
            _marker: std::marker::PhantomData, // 步骤标记初始化为 UsernameStep
        }
    }
}

// ─────────────────────────────────────────────
// 步骤一：UsernameStep —— 只能调用 username()
// ─────────────────────────────────────────────

impl UserBuilder<UsernameStep> {
    /// 设置用户名（必填），将状态从 `UsernameStep` 推进到 `EmailStep`。
    ///
    /// 使用 `mut self` 获取所有权并修改字段，然后构造新的 `UserBuilder<EmailStep>` 返回。
    /// 此后当前 `UserBuilder<UsernameStep>` 被消费，无法再次使用。
    ///
    /// 注意：返回类型是 `UserBuilder<EmailStep>` 而非 `Self`，
    /// 这是类型状态推进的关键——每一步改变泛型参数，从而改变下一步可用的方法集。
    fn username(mut self, username: &str) -> UserBuilder<EmailStep> {
        self.username = Some(username.to_string()); // 设置用户名
        UserBuilder {
            username: self.username, // 转移已设置的 username
            email: self.email,
            age: self.age,
            bio: self.bio,
            _marker: std::marker::PhantomData, // 步骤标记切换为 EmailStep
        }
    }
}

// ─────────────────────────────────────────────
// 步骤二：EmailStep —— 只能调用 email()
// ─────────────────────────────────────────────

impl UserBuilder<EmailStep> {
    /// 设置邮箱地址（必填），将状态从 `EmailStep` 推进到 `FinalStep`。
    ///
    /// 此方法只在 `UserBuilder<EmailStep>` 上存在，
    /// 保证只有完成 `username()` 之后才能调用 `email()`。
    ///
    /// 进入 `FinalStep` 后，`age()`、`bio()`、`build()` 方法才会解锁。
    fn email(mut self, email: &str) -> UserBuilder<FinalStep> {
        self.email = Some(email.to_string()); // 设置邮箱
        UserBuilder {
            username: self.username,
            email: self.email, // 转移已设置的 email
            age: self.age,
            bio: self.bio,
            _marker: std::marker::PhantomData, // 步骤标记切换为 FinalStep
        }
    }
}

// ─────────────────────────────────────────────
// 终态：FinalStep —— 可选字段设置 + 构建
// ─────────────────────────────────────────────

impl UserBuilder<FinalStep> {
    /// 设置用户年龄（可选）。
    ///
    /// 返回类型是 `Self`（即 `UserBuilder<FinalStep>`），状态不推进，
    /// 因为 `age` 是可选字段，设置后仍可继续设置 `bio` 或直接 `build()`。
    /// 可重复调用，后一次调用会覆盖前一次的值。
    fn age(mut self, age: u8) -> Self {
        self.age = Some(age); // u8 实现了 Copy，直接包装进 Option
        self
    }

    /// 设置个人简介（可选）。
    ///
    /// 与 `age()` 相同，返回 `Self` 保持在 `FinalStep` 状态，
    /// 可在 `age()` 之前或之后调用，顺序不限。
    fn bio(mut self, bio: &str) -> Self {
        self.bio = Some(bio.to_string());
        self
    }

    /// 消费建造者，构建并返回最终的 `User`。
    ///
    /// # 必填字段处理
    ///
    /// `username` 和 `email` 使用 `unwrap()` 而非 `expect()`：
    /// 由于类型状态已在编译期保证这两个字段必然经过设置步骤，
    /// 理论上 `unwrap()` 永远不会 panic（除非绕过类型系统）。
    ///
    /// # 可选字段处理
    ///
    /// `age` 和 `bio` 直接将 `Option` 值传入 `User`，
    /// 因为 `User` 结构体本身就将这两个字段定义为 `Option<T>`，
    /// 无需 `unwrap_or`，`None` 是合法的业务状态。
    fn build(self) -> User {
        User {
            username: self.username.unwrap(), // 必填，类型状态保证不为 None
            email: self.email.unwrap(),       // 必填，类型状态保证不为 None
            age: self.age,                    // 可选，直接透传 Option<u8>
            bio: self.bio,                    // 可选，直接透传 Option<String>
        }
    }
}

// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

/// 验证类型状态建造者的完整调用链及可选字段机制是否正常工作。
///
/// 调用链中每一步的类型变化：
/// - `UserBuilder::new()`      → `UserBuilder<UsernameStep>`
/// - `.username("john_doe")`   → `UserBuilder<EmailStep>`
/// - `.email("john@...")`      → `UserBuilder<FinalStep>`
/// - `.age(30)`                → `UserBuilder<FinalStep>`（状态不变，可选）
/// - `.bio("...")`             → `UserBuilder<FinalStep>`（状态不变，可选）
/// - `.build()`                → `User`
#[test]
fn test_user() {
    let user = UserBuilder::new()
        .username("john_doe")            // 必填步骤一：设置用户名
        .email("john@example.com")       // 必填步骤二：设置邮箱
        .age(30)                         // 可选：设置年龄（FinalStep，顺序任意）
        .bio("Software developer")       // 可选：设置简介（FinalStep，顺序任意）
        .build();                        // 构建 User，age 和 bio 均已设置

    println!("user created: {} ({})", user.username, user.email);
}
