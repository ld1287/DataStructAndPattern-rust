/// 建造者模式 —— 多阶段构建器（Staged Builder）示例
///
/// # 适用场景
///
/// - 对象需要在**多个阶段**进行构建，每个阶段负责不同的字段集与职责
/// - 构建过程复杂，涉及多个初始化、验证或配置阶段
/// - 需要在编译期强制保证各阶段的**调用顺序**与**字段完整性**
///
/// # 与 car2.rs（Typestate）的异同
///
/// | 对比项 | car2.rs（Typestate） | database.rs（Staged Builder） |
/// |------|--------------------|-----------------------------|
/// | 步骤标记 | 零大小标记类型 + 泛型参数 | 每个阶段是独立的具名结构体 |
/// | 字段存储 | 所有字段集中在一个泛型结构体 | 每个阶段结构体只持有本阶段已收集的字段 |
/// | 适用场景 | 字段较多、步骤较多时更简洁 | 每阶段职责差异大、字段集不同时更清晰 |
///
/// # 强制调用顺序
///
/// ```
/// ConfigBuilder::new()              // 阶段一：网络配置
///     .host_port("localhost", 5432) // → AuthBuilder（阶段二：认证配置）
///     .credentials("admin", "pw")   // → ConnectionBuilder（阶段三：连接配置）
///     .connection_pool_size(10);    // → Database（最终产品）
/// ```
///
/// 每个阶段的方法**只存在于对应的构建器类型上**，
/// 跳步或乱序调用会在编译期直接报错。

// ─────────────────────────────────────────────
// 最终产品
// ─────────────────────────────────────────────

/// 最终产品：一个完整配置的数据库连接描述符。
///
/// 所有字段均为非 `Option` 类型，保证构建完成后配置状态完全确定，
/// 不存在"部分初始化"的中间状态。
struct Database {
    host: String,                // 数据库服务器地址（如 "localhost"、"192.168.1.1"）
    port: u16,                   // 监听端口（如 PostgreSQL 默认 5432，MySQL 默认 3306）
    user: String,                // 登录用户名
    password: String,            // 登录密码
    connection_pool_size: usize, // 连接池大小（同时维持的最大连接数）
}

// ─────────────────────────────────────────────
// 阶段一：ConfigBuilder —— 网络配置阶段
// ─────────────────────────────────────────────

/// 阶段一构建器：负责收集网络连接配置（主机地址与端口）。
///
/// 这是构建链的**起点**，本身不持有任何字段（单元结构体），
/// 调用 `host_port()` 后将收集到的信息传递给下一阶段 `AuthBuilder`。
struct ConfigBuilder;

// ─────────────────────────────────────────────
// 阶段二：AuthBuilder —— 认证配置阶段
// ─────────────────────────────────────────────

/// 阶段二构建器：在网络配置基础上，负责收集认证信息（用户名与密码）。
///
/// 持有从 `ConfigBuilder` 传递过来的 `host` 和 `port`，
/// 调用 `credentials()` 后将所有已收集字段传递给下一阶段 `ConnectionBuilder`。
///
/// 注意：此阶段**不暴露** `connection_pool_size` 相关方法，
/// 体现了"每个阶段只负责自己职责范围内的字段"这一设计原则。
struct AuthBuilder {
    host: String, // 从 ConfigBuilder 阶段继承
    port: u16,    // 从 ConfigBuilder 阶段继承
}

// ─────────────────────────────────────────────
// 阶段三：ConnectionBuilder —— 连接池配置阶段
// ─────────────────────────────────────────────

/// 阶段三构建器：在认证配置基础上，负责收集连接池参数。
///
/// 持有前两个阶段收集到的所有字段（host、port、user、password），
/// 调用 `connection_pool_size()` 后完成最终的 `Database` 构建。
///
/// # 注意：字段名拼写错误
///
/// `pasword` 字段（少了一个 's'）是原代码中的拼写错误，
/// 在 `connection_pool_size()` 方法中会将其映射到 `Database.password`（正确拼写）。
/// 生产代码中应修正为 `password`。
struct ConnectionBuilder {
    host: String,    // 从 ConfigBuilder 阶段继承
    port: u16,       // 从 ConfigBuilder 阶段继承
    user: String,    // 从 AuthBuilder 阶段继承
    pasword: String, // 从 AuthBuilder 阶段继承（注意：原代码拼写有误，少了一个 's'）
}

// ─────────────────────────────────────────────
// 阶段一方法实现
// ─────────────────────────────────────────────

impl ConfigBuilder {
    /// 创建构建链的起点，返回一个空的 `ConfigBuilder`。
    ///
    /// `ConfigBuilder` 是单元结构体（无字段），`new()` 仅作为统一入口，
    /// 使调用方式与其他建造者保持一致：`ConfigBuilder::new().host_port(...)`。
    fn new() -> Self {
        ConfigBuilder
    }

    /// 设置数据库服务器地址和端口，完成网络配置阶段，推进到认证配置阶段。
    ///
    /// 消费 `self`（`ConfigBuilder`），返回携带 host/port 的 `AuthBuilder`。
    /// 此后 `ConfigBuilder` 不再可用，只能通过 `AuthBuilder` 继续构建。
    ///
    /// # 参数
    /// - `host`：数据库服务器地址，如 `"localhost"` 或 `"db.example.com"`
    /// - `port`：监听端口，`u16` 范围 0~65535，数据库常用端口如 5432（PG）、3306（MySQL）
    fn host_port(self, host: &str, port: u16) -> AuthBuilder {
        AuthBuilder {
            host: host.to_string(), // &str → String，转为堆上分配的字符串
            port,                   // u16 实现了 Copy，直接移动
        }
        // self（ConfigBuilder）在此被消费，构建流程推进到 AuthBuilder
    }
}

// ─────────────────────────────────────────────
// 阶段二方法实现
// ─────────────────────────────────────────────

impl AuthBuilder {
    /// 设置登录凭据（用户名和密码），完成认证配置阶段，推进到连接池配置阶段。
    ///
    /// 消费 `self`（`AuthBuilder`），将已有的 host/port 连同新收集的
    /// user/password 一起打包传入 `ConnectionBuilder`。
    ///
    /// # 参数
    /// - `user`：数据库登录用户名，如 `"admin"`、`"readonly"`
    /// - `pasword`：登录密码（注意：参数名与结构体字段名保持一致，均有拼写错误）
    fn credentials(self, user: &str, pasword: &str) -> ConnectionBuilder {
        ConnectionBuilder {
            host: self.host,            // 从当前阶段转移 host
            port: self.port,            // 从当前阶段转移 port
            user: user.to_string(),     // 新收集：用户名
            pasword: pasword.to_string(), // 新收集：密码
        }
        // self（AuthBuilder）在此被消费，构建流程推进到 ConnectionBuilder
    }
}

// ─────────────────────────────────────────────
// 阶段三方法实现
// ─────────────────────────────────────────────

impl ConnectionBuilder {
    /// 设置连接池大小，完成全部配置，直接构建并返回最终的 `Database`。
    ///
    /// 这是整个构建链的**终点**，消费 `self`（`ConnectionBuilder`），
    /// 将所有已收集的字段组装成最终产品 `Database`。
    ///
    /// 注意：此处将拼写错误的 `self.pasword` 映射到正确字段名 `password`，
    /// 外部使用 `Database` 时字段名是正确的。
    ///
    /// # 参数
    /// - `size`：连接池最大连接数，决定并发数据库操作的上限
    ///   - 过小：高并发时请求排队，性能下降
    ///   - 过大：数据库服务器连接资源耗尽
    ///   - 经验值：通常设为 CPU 核心数的 2~4 倍
    fn connection_pool_size(self, size: usize) -> Database {
        Database {
            host: self.host,
            port: self.port,
            user: self.user,
            password: self.pasword, // 字段名修正：pasword（错） → password（正）
            connection_pool_size: size,
        }
        // self（ConnectionBuilder）在此被消费，返回完整的 Database
    }
}

// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

/// 验证多阶段构建器的完整调用链是否正常工作。
///
/// 展示了三阶段顺序构建：
///   ConfigBuilder（网络） → AuthBuilder（认证） → ConnectionBuilder（连接池） → Database
///
/// 每一步返回的类型不同，编译器会阻止任何乱序或跳步调用。
#[test]
fn test_database() {
    let db = ConfigBuilder::new()           // 阶段一起点：ConfigBuilder
        .host_port("localhost", 5432)        // → AuthBuilder（携带 host + port）
        .credentials("admin", "secret")      // → ConnectionBuilder（携带 host + port + user + password）
        .connection_pool_size(10);           // → Database（完整产品，连接池大小为 10）

    println!(
        "Database configured: {}:{} with user {}",
        db.host, db.port, db.user
    );
}
