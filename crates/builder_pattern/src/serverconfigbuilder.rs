/// # 服务器配置建造者模式（Builder Pattern）示例
///
/// 本模块演示如何使用建造者模式构建一个服务器配置对象 [`ServerConfig`]。
///
/// ## 与 `car001.rs` 的区别
/// - `max_connections` 是**可选字段**：即使不设置也能成功构建，
///   最终以 `Option<u32>` 保留在 [`ServerConfig`] 中。
/// - `ip`、`port`、`use_https` 是**必填字段**：缺少任意一个则构建失败。
/// - `build()` 使用 `if let` 解构元组，同时解包三个必填字段，
///   比逐一 `is_some()` 检查更加简洁、地道（idiomatic）。
///
/// ## 建造者模式核心思想
/// 1. 用一个中间体（Builder）暂存所有参数，字段类型均为 `Option<T>`
/// 2. 通过链式 setter 方法逐步填充参数
/// 3. 最终调用 `build()` 统一校验并生成目标对象

// ============================================================
//  数据结构定义
// ============================================================

/// 代表一份完整的服务器运行配置。
///
/// 该结构体由 [`ServerConfigBuilder`] 构建，构建成功后即可直接用于
/// 启动或配置服务器。
///
/// ## 字段说明
/// - `ip`、`port`、`use_https` 为**必填项**，构建时必须提供。
/// - `max_connections` 为**可选项**，未设置时为 `None`，
///   表示不限制最大连接数（或由上层逻辑决定默认值）。
struct ServerConfig {
    /// 服务器监听的 IP 地址，例如 `"127.0.0.1"`、`"192.168.1.1"`
    ip: String,

    /// 服务器监听的端口号，范围 0~65535，例如 `8080`、`443`
    /// 使用 `u16` 恰好覆盖合法端口范围
    port: u16,

    /// 最大并发连接数，为 `None` 时表示不限制。
    /// 这是一个**可选配置项**，不影响构建的成功与否
    max_connections: Option<u32>,

    /// 是否启用 HTTPS（TLS 加密传输）。
    /// `true` 表示启用，`false` 表示使用普通 HTTP
    use_https: bool,
}

/// 服务器配置建造者，用于逐步收集构建 [`ServerConfig`] 所需的参数。
///
/// 所有字段均为 `Option<T>`，初始值为 `None`，表示"尚未配置"。
/// 调用链式 setter 方法填充参数后，通过 [`ServerConfigBuilder::build`]
/// 完成校验并生成最终的 [`ServerConfig`]。
///
/// ## 必填字段
/// - `ip`
/// - `port`
/// - `use_https`
///
/// ## 可选字段
/// - `max_connections`（不设置时，最终 `ServerConfig` 中为 `None`）
struct ServerConfigBuilder {
    /// 可选的 IP 地址（必填，构建时校验）
    ip: Option<String>,

    /// 可选的端口号（必填，构建时校验）
    port: Option<u16>,

    /// 可选的最大连接数（**真正可选**，不设置也不影响构建）
    max_connections: Option<u32>,

    /// 可选的 HTTPS 开关（必填，构建时校验）
    use_https: Option<bool>,
}

// ============================================================
//  ServerConfigBuilder 方法实现
// ============================================================

impl ServerConfigBuilder {
    /// 创建一个空白的 `ServerConfigBuilder`，所有字段初始化为 `None`。
    ///
    /// 这是建造者的**入口方法**，通常作为链式调用的起点。
    ///
    /// # 示例
    /// ```
    /// let builder = ServerConfigBuilder::new();
    /// ```
    fn new() -> Self {
        ServerConfigBuilder {
            ip: None,
            port: None,
            max_connections: None,
            use_https: None,
        }
    }

    /// 设置服务器监听的 IP 地址（**必填**）。
    ///
    /// 接收 `&str` 切片并在内部转为 `String`，
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `ip`：IP 地址字符串，例如 `"127.0.0.1"`
    fn ip(mut self, ip: &str) -> Self {
        self.ip = Some(ip.to_string());
        self // 返回自身，继续链式调用
    }

    /// 设置服务器监听的端口号（**必填**）。
    ///
    /// 使用 `u16` 类型，天然限制了端口范围在 0~65535 之间。
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `port`：端口号，例如 `8080`
    fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    /// 设置最大并发连接数（**可选**）。
    ///
    /// 此方法不是必须调用的——若不调用，最终 [`ServerConfig`] 的
    /// `max_connections` 字段将为 `None`。
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `max_connections`：最大连接数，例如 `100`
    fn max_connections(mut self, max_connections: u32) -> Self {
        self.max_connections = Some(max_connections);
        self
    }

    /// 设置是否启用 HTTPS（**必填**）。
    ///
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `use_https`：`true` 启用 HTTPS，`false` 使用 HTTP
    fn use_https(mut self, use_https: bool) -> Self {
        self.use_https = Some(use_https);
        self
    }

    /// 消耗建造者，校验必填字段并构建 [`ServerConfig`] 实例。
    ///
    /// ## 校验逻辑
    /// 使用 `if let` 对三个必填字段（`ip`、`port`、`use_https`）进行
    /// **元组解构**，一次性检查并绑定它们的值：
    /// - 三者均为 `Some` → 构建成功，返回 `Ok(ServerConfig)`
    /// - 任意一个为 `None` → 构建失败，返回 `Err("Missing required fields")`
    ///
    /// `max_connections` 作为可选字段，直接透传到 `ServerConfig`，
    /// 无论是 `Some(n)` 还是 `None` 都合法。
    ///
    /// ## 所有权说明
    /// 调用此方法后，`ServerConfigBuilder` 的所有权被转移（consumed），
    /// 不可再次使用该建造者。
    ///
    /// # 返回值
    /// - `Ok(ServerConfig)`：必填字段完整，构建成功
    /// - `Err(&'static str)`：缺少必填字段，返回静态错误字符串
    ///
    /// # 示例
    /// ```
    /// // 成功案例：所有必填字段均已设置
    /// let result = ServerConfigBuilder::new()
    ///     .ip("127.0.0.1")
    ///     .port(8080)
    ///     .use_https(false)
    ///     .build();
    /// assert!(result.is_ok());
    ///
    /// // 失败案例：缺少必填字段 port
    /// let result = ServerConfigBuilder::new()
    ///     .ip("127.0.0.1")
    ///     .use_https(false)
    ///     .build();
    /// assert!(result.is_err());
    /// ```
    fn build(self) -> Result<ServerConfig, &'static str> {
        // 使用 if let 元组解构，同时解包三个必填字段
        // 任意一个为 None 时，整个模式匹配失败，进入 else 分支
        if let (Some(ip), Some(port), Some(use_https)) = (self.ip, self.port, self.use_https) {
            Ok(ServerConfig {
                ip,                                         // 必填：已解构绑定
                port,                                       // 必填：已解构绑定
                max_connections: self.max_connections,      // 可选：直接透传 Option<u32>
                use_https,                                  // 必填：已解构绑定
            })
        } else {
            // 至少一个必填字段为 None，返回错误
            Err("Missing required fields")
        }
    }
}

// ============================================================
//  测试
// ============================================================

/// 验证 [`ServerConfigBuilder`] 的完整构建流程。
///
/// 测试场景：提供所有字段（含可选的 `max_connections`），
/// 期望构建成功并打印配置信息。
#[test]
fn test_serverconfigbuilder() {
    // 链式调用建造者，依次设置所有配置项
    let config = ServerConfigBuilder::new()
        .ip("192.168.1.1")        // 设置 IP 地址
        .port(8080)               // 设置端口
        .max_connections(100)     // 设置最大连接数（可选）
        .use_https(true)          // 启用 HTTPS
        .build();                 // 校验并构建，返回 Result<ServerConfig, &str>

    // 模式匹配处理构建结果
    match config {
        // 构建成功：打印完整的服务器配置信息
        // {:?} 用于打印 Option<u32> 类型的 max_connections
        Ok(cfg) => println!(
            "server running at {}:{} with max connections: {:?} using HTTP:{}",
            cfg.ip, cfg.port, cfg.max_connections, cfg.use_https
        ),
        // 构建失败：打印缺失字段的错误信息
        Err(e) => println!("Failed to configure server: {}", e),
    }
}
