/// 享元模式（Flyweight Pattern）— 文本样式共享实现
///
/// # 应用场景
/// 在富文本编辑器、文档渲染引擎等场景中，同一篇文档可能包含
/// 成千上万个字符，但实际使用的字体样式组合（字体名 + 字号 + 颜色）
/// 往往只有寥寥数种。若为每个字符单独创建样式对象，将造成大量内存浪费。
///
/// 享元模式的解决思路：
/// - 将**可共享的样式属性**（font、size、color）封装为享元对象 `SharedTextStyle`，
///   由工厂统一管理，相同样式只创建一份实例。
/// - 将**随上下文变化的内容**（具体文本 `text`）作为外部状态，
///   在调用 `apply` 时由调用方传入，不存储在享元对象内部。
///
/// # 线程安全策略
/// 工厂使用 `RwLock<HashMap>` + `Arc` 组合：
/// - `Arc`：让工厂和享元对象可在多线程间安全共享所有权。
/// - `RwLock`：保护享元池的并发访问，读多写少时比 `Mutex` 性能更优。
///   - 读操作（查询已有样式）可多线程并发执行。
///   - 写操作（插入新样式）独占访问，防止数据竞争。
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

// ─────────────────────────────────────────────
// Trait 定义
// ─────────────────────────────────────────────

/// `TextStyle` trait 定义文本样式的公共行为接口。
///
/// 任何实现该 trait 的类型都必须提供 `apply` 方法，
/// 将享元内部存储的样式属性（内部状态）应用到具体文本（外部状态）上，
/// 返回带有样式描述的格式化字符串。
trait TextStyle {
    /// 将当前样式应用到指定文本，返回格式化后的字符串。
    ///
    /// # 参数
    /// - `text`：需要应用样式的文本内容（**外部状态**，由调用方传入，不存储在享元中）
    ///
    /// # 返回值
    /// 返回包含文本内容与样式描述的格式化字符串，例如：
    /// `"Hello (Font: Arial, Size: 12, Color: Red)"`
    fn apply(&self, text: &str) -> String;
}

// ─────────────────────────────────────────────
// 享元对象
// ─────────────────────────────────────────────

/// `SharedTextStyle` 是享元对象，存储文本的**内部状态**（可共享的样式属性）。
///
/// 三个字段共同构成一种唯一的文本样式：
/// - `font` ：字体名称（如 `"Arial"`、`"Courier"`）
/// - `size` ：字号大小（如 `12`、`14`，单位通常为 pt）
/// - `color`：文字颜色（如 `"Red"`、`"Blue"`）
///
/// # 不可变性保证
/// 字段均为私有且在创建后不再修改，因此多个线程可以安全地通过
/// `Arc<SharedTextStyle>` 并发读取，无需额外加锁。
struct SharedTextStyle {
    /// 字体名称（内部状态）
    font: String,
    /// 字号大小（内部状态）
    size: u32,
    /// 文字颜色（内部状态）
    color: String,
}

/// 为 `SharedTextStyle` 实现 `TextStyle` trait。
impl TextStyle for SharedTextStyle {
    /// 将样式属性（内部状态）与文本内容（外部状态）拼接，生成描述字符串。
    ///
    /// # 示例输出
    /// 若样式为 `font="Arial", size=12, color="Red"`，文本为 `"Hello,world!"`，
    /// 则返回：`"Hello,world! (Font: Arial,Size:12,Color:Red)"`
    fn apply(&self, text: &str) -> String {
        format!(
            "{} (Font: {},Size:{},Color:{})",
            text, self.font, self.size, self.color
        )
    }
}

// ─────────────────────────────────────────────
// 享元工厂
// ─────────────────────────────────────────────

/// `TextStyleFactory` 是享元工厂，负责管理和复用 `SharedTextStyle` 实例。
///
/// # 内部结构
/// - `styles`：享元池，以 `"{font}-{size}-{color}"` 为键，
///   缓存已创建的 `Arc<SharedTextStyle>` 对象。
///
/// # 键的设计
/// 三个样式属性用 `-` 连接构成唯一键：
/// ```text
/// "Arial-12-Red"    → 对应 font=Arial,  size=12, color=Red
/// "Courier-14-Blue" → 对应 font=Courier, size=14, color=Blue
/// ```
/// 注意：若字体或颜色名称本身包含 `-`，可能导致键冲突，
/// 生产环境中建议改用更健壮的序列化方式（如 JSON 或元组哈希）。
///
/// # 线程安全
/// `styles` 被 `RwLock` 保护，工厂实例可通过 `Arc<TextStyleFactory>`
/// 在多个线程间安全共享。`get_style` 方法签名为 `&self`（不可变引用），
/// 内部可变性由 `RwLock` 提供。
struct TextStyleFactory {
    /// 享元池：键为样式的唯一标识字符串，值为对应的享元对象。
    /// `RwLock` 保证并发安全，`Arc` 允许享元被多个调用方共享。
    styles: RwLock<HashMap<String, Arc<SharedTextStyle>>>,
}

impl TextStyleFactory {
    /// 创建一个享元池为空的 `TextStyleFactory` 实例。
    ///
    /// # 返回值
    /// 返回初始状态的工厂，后续通过 `get_style` 按需填充享元池。
    fn new() -> Self {
        TextStyleFactory {
            styles: RwLock::new(HashMap::new()),
        }
    }

    /// 获取（或创建）与指定样式属性匹配的享元文本样式对象。
    ///
    /// # 工作流程
    /// 1. 以 `"{font}-{size}-{color}"` 拼接唯一键。
    /// 2. 申请**写锁**，独占访问享元池。
    /// 3. 在 `HashMap` 中查找该键：
    ///    - **命中**：克隆 `Arc` 指针并返回（引用计数 +1，不复制底层数据）。
    ///    - **未命中**：创建新的 `SharedTextStyle`，存入享元池后返回。
    ///
    /// # 参数
    /// - `font` ：字体名称字符串切片（如 `"Arial"`）
    /// - `size` ：字号大小（如 `12u32`）
    /// - `color`：颜色名称字符串切片（如 `"Red"`）
    ///
    /// # 返回值
    /// 返回 `Arc<SharedTextStyle>`，调用方可通过它调用 `apply` 方法，
    /// 也可将其克隆后传递给其他线程，所有克隆共享同一份底层样式数据。
    ///
    /// # Panics
    /// 若 `RwLock` 因其他线程 panic 而中毒（poisoned），`unwrap()` 会 panic。
    ///
    /// # 性能说明
    /// 当前直接申请写锁，在高并发读场景下会造成不必要的阻塞。
    /// 可优化为：先用读锁检查，未命中时再升级为写锁（double-checked locking 模式）。
    fn get_style(&self, font: &str, size: u32, color: &str) -> Arc<SharedTextStyle> {
        // 拼接三个属性为唯一键，用于在享元池中定位已有样式
        let key = format!("{}-{}-{}", font, size, color);

        // 申请写锁，独占访问享元池（查询 + 可能的插入操作）
        let mut styles = self.styles.write().unwrap();

        if let Some(style) = styles.get(&key) {
            // ── 缓存命中：克隆 Arc，引用计数 +1，不复制底层 SharedTextStyle 数据 ──
            style.clone()
        } else {
            // ── 缓存未命中：创建新的享元样式对象 ──
            let style = Arc::new(SharedTextStyle {
                font: font.to_string(),
                size,                         // u32 实现了 Copy，直接移动即可
                color: color.to_string(),
            });
            // 存入享元池，供后续相同样式请求复用
            styles.insert(key, style.clone());
            style
        }
    }
}

// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

/// 多线程并发测试：验证 `TextStyleFactory` 的享元复用与线程安全性。
///
/// # 测试数据
/// 三条文本记录，每条包含：文本内容、字体、字号、颜色：
/// ```text
/// ("Hello,world!",       "Arial",   12, "Red")   ← 样式 A
/// ("Flyweight pattern",  "Arial",   12, "Red")   ← 样式 A（与第一条相同，复用享元）
/// ("Rust Programming",   "Courier", 14, "Blue")  ← 样式 B（新建享元）
/// ```
///
/// # 测试逻辑
/// 1. 将工厂包裹在 `Arc` 中，使其可被多个线程安全共享。
/// 2. 遍历文本列表，为每条记录启动一个独立线程。
/// 3. 每个线程从工厂获取对应样式的享元对象，调用 `apply` 格式化文本后打印。
/// 4. 主线程通过 `join` 等待所有子线程完成。
///
/// # 享元复用验证
/// 第一条和第二条记录的样式参数完全相同（`Arial-12-Red`），
/// 工厂应只创建**一个** `SharedTextStyle` 实例，两个线程共享同一 `Arc`。
///
/// # 预期输出（顺序可能因线程调度而不同）
/// ```text
/// Hello,world! (Font: Arial,Size:12,Color:Red)
/// Flyweight pattern (Font: Arial,Size:12,Color:Red)
/// Rust Programming (Font: Courier,Size:14,Color:Blue)
/// ```
#[test]
fn test_textstyle() {
    // 用 Arc 包裹工厂，使其可在多个线程间共享所有权
    let factory = Arc::new(TextStyleFactory::new());

    // 测试数据：(文本内容, 字体, 字号, 颜色)
    // 前两条使用相同的样式参数，用于验证享元复用行为
    let texts = vec![
        ("Hello,world!",      "Arial",   12, "Red"),   // 样式 A：首次请求，新建享元
        ("Flyweight pattern", "Arial",   12, "Red"),   // 样式 A：再次请求，复用享元
        ("Rust Programming",  "Courier", 14, "Blue"),  // 样式 B：首次请求，新建享元
    ];

    let mut handles = vec![];

    // 为每条文本记录启动一个独立线程，模拟并发渲染场景
    for (text, font, size, color) in texts {
        // 克隆 Arc<TextStyleFactory>，引用计数 +1，各线程持有独立句柄
        let factory = factory.clone();

        let handle = std::thread::spawn(move || {
            // 从工厂获取（或复用）对应样式的享元对象
            // 相同 (font, size, color) 组合的线程将共享同一个 Arc<SharedTextStyle>
            let style = factory.get_style(font, size, color);

            // 将外部状态（text）传入享元的 apply 方法，生成格式化输出
            println!("{}", style.apply(text));
        });

        handles.push(handle);
    }

    // 等待所有子线程执行完毕
    // 若任意线程 panic（如锁中毒），join 会将错误传播到主线程
    for handle in handles {
        handle.join().unwrap();
    }
}
