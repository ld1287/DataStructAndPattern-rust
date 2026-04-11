#![allow(unused)]
#![allow(clippy::doc_overindented_list_items)]
/// 享元模式（Flyweight Pattern）— 基于 RwLock 的线程安全实现
///
/// 核心思想：
/// 将大量细粒度对象中**可共享的内部状态**（intrinsic state）抽离出来，
/// 由工厂统一管理并复用，从而减少内存开销。
/// 每次"绘制"时传入的坐标 (x, y) 属于**外部状态**（extrinsic state），
/// 不存储在享元对象内部，由调用方在运行时提供。
///
/// 本模块使用 `RwLock<HashMap>` + `Arc` 实现线程安全的享元工厂：
/// - `Arc`  ：允许多线程共享同一享元实例的所有权，无需复制数据。
/// - `RwLock`：允许多个线程同时持有读锁（并发读），写锁独占（创建新享元时才加写锁），
///              比 `Mutex` 在读多写少场景下性能更优。
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

// ─────────────────────────────────────────────
// Trait 定义
// ─────────────────────────────────────────────

/// `Button` trait 定义了按钮的公共行为接口。
///
/// 任何实现该 trait 的类型都需要提供 `draw` 方法，
/// 接受外部状态（坐标）并完成渲染逻辑。
pub trait Button {
    /// 在指定坐标 `(x, y)` 处绘制按钮。
    ///
    /// # 参数
    /// - `x`：按钮在屏幕上的横坐标（外部状态，由调用方传入）
    /// - `y`：按钮在屏幕上的纵坐标（外部状态，由调用方传入）
    fn draw(&self, x: i32, y: i32);
}

// ─────────────────────────────────────────────
// 享元对象
// ─────────────────────────────────────────────

/// `ButtonFlyweight` 是享元对象，存储按钮的**内部状态**（可共享、不变的属性）。
///
/// 内部状态包括：
/// - `color`：按钮的颜色（如 "red"、"blue"）
/// - `font` ：按钮的字体（如 "Arial"、"Times New Roman"）
///
/// 这两个字段一旦创建便不再修改，因此可以在多个线程之间安全共享。
pub struct ButtonFlyweight {
    /// 按钮颜色（内部状态）
    color: String,
    /// 按钮字体（内部状态）
    font: String,
}

/// 为 `ButtonFlyweight` 实现 `Button` trait。
impl Button for ButtonFlyweight {
    /// 结合内部状态（color、font）与外部状态（x、y）完成按钮绘制。
    ///
    /// 注意：此处仅以 `println!` 模拟渲染，实际项目中可替换为真实的 UI 绘制调用。
    fn draw(&self, x: i32, y: i32) {
        println!(
            "Drawing button at ({},{}) with color {} and font {}",
            x, y, self.color, self.font
        )
    }
}

// ─────────────────────────────────────────────
// 享元工厂
// ─────────────────────────────────────────────

/// `ButtonFactory` 是享元工厂，负责管理和复用 `ButtonFlyweight` 实例。
///
/// # 设计要点
/// - 内部使用 `HashMap<String, Arc<ButtonFlyweight>>` 作为享元池（缓存）。
///   - 键（key）：由 `"{color}-{font}"` 拼接而成的唯一标识符。
///   - 值（value）：用 `Arc` 包裹的享元对象，支持多所有者共享。
/// - 用 `RwLock` 保护 `HashMap`，使工厂本身可以被多线程安全访问：
///   - 查询已有享元时申请**读锁**（多线程可并发读）。
///   - 插入新享元时升级为**写锁**（独占访问，防止数据竞争）。
///
/// # 注意
/// 当前实现在 `get_button` 中**直接申请写锁**，简化了逻辑但牺牲了部分并发性。
/// 如需进一步优化，可先用读锁检查，未命中时再升级为写锁（double-checked locking）。
pub struct ButtonFactory {
    /// 享元池：以颜色-字体组合为键，缓存已创建的享元对象。
    /// `RwLock` 保证多线程安全，`Arc` 允许享元被多个调用方共享所有权。
    buttons: RwLock<HashMap<String, Arc<ButtonFlyweight>>>,
}

impl ButtonFactory {
    /// 创建一个空的 `ButtonFactory` 实例。
    ///
    /// # 返回值
    /// 返回一个享元池为空的工厂，后续通过 `get_button` 按需填充。
    pub fn new() -> Self {
        ButtonFactory {
            buttons: RwLock::new(HashMap::new()),
        }
    }

    /// 获取（或创建）与指定颜色和字体对应的享元按钮。
    ///
    /// # 工作流程
    /// 1. 以 `"{color}-{font}"` 为键，在享元池中查找已有实例。
    /// 2. **命中**：直接克隆并返回 `Arc` 指针（仅增加引用计数，无需复制底层数据）。
    /// 3. **未命中**：创建新的 `ButtonFlyweight`，存入享元池后返回。
    ///
    /// # 参数
    /// - `color`：按钮颜色字符串切片（如 `"red"`）
    /// - `font` ：按钮字体字符串切片（如 `"Arial"`）
    ///
    /// # 返回值
    /// 返回 `Arc<ButtonFlyweight>`，调用方可通过它调用 `draw` 方法，
    /// 也可将其继续克隆传递给其他线程，所有克隆共享同一份底层数据。
    ///
    /// # Panics
    /// 若 `RwLock` 因其他线程 panic 而中毒（poisoned），`unwrap()` 会 panic。
    pub fn get_button(&self, color: &str, font: &str) -> Arc<ButtonFlyweight> {
        // 拼接唯一键，用于在 HashMap 中定位享元对象
        let key = format!("{}-{}", color, font);

        // 申请写锁，独占访问享元池
        // （此处直接使用写锁，避免先读后写时的二次加锁复杂度）
        let mut buttons = self.buttons.write().unwrap();

        if let Some(button) = buttons.get(&key) {
            // ── 缓存命中：克隆 Arc，引用计数 +1，不复制底层数据 ──
            button.clone()
        } else {
            // ── 缓存未命中：创建新享元并存入享元池 ──
            let button = Arc::new(ButtonFlyweight {
                color: color.to_string(),
                font: font.to_string(),
            });
            buttons.insert(key, button.clone());
            button
        }
    }
}

impl Default for ButtonFactory {
    fn default() -> Self {
        Self::new()
    }
}
// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

/// 多线程并发测试：验证 `ButtonFactory` 在多线程环境下的正确性与线程安全性。
///
/// # 测试逻辑
/// 1. 将工厂包裹在 `Arc` 中，使其可被多个线程安全共享。
/// 2. 启动 10 个线程，每个线程都向工厂请求相同的按钮（`"red"` + `"Arial"`）。
/// 3. 每个线程获得 `Arc<ButtonFlyweight>` 后，调用 `draw(10, 20)` 模拟渲染。
/// 4. 主线程通过 `join` 等待所有子线程完成，确保无数据竞争或死锁。
///
/// # 预期行为
/// - 工厂只创建**一个** `ButtonFlyweight` 实例（享元复用）。
/// - 10 个线程各自持有指向同一实例的 `Arc` 克隆，并发调用 `draw` 不会产生竞争。
/// - 控制台输出 10 行 "Drawing button at (10,20) with color red and font Arial"。
#[test]
fn test_btrw() {
    // 用 Arc 包裹工厂，使其可在多个线程间共享所有权
    let factory = Arc::new(ButtonFactory::new());

    let mut handles = vec![];

    // 启动 10 个并发线程，每个线程独立请求并绘制按钮
    for _ in 0..10 {
        // 克隆 Arc<ButtonFactory>，引用计数 +1，各线程持有独立的 Arc 句柄
        let factory = factory.clone();

        let handle = thread::spawn(move || {
            // 从工厂获取享元按钮（若已存在则复用，否则新建）
            let button = factory.get_button("red", "Arial");
            // 传入外部状态（坐标），完成绘制
            button.draw(10, 20);
        });

        handles.push(handle);
    }

    // 等待所有子线程执行完毕，若任意线程 panic 则此处会传播错误
    for handle in handles {
        handle.join().unwrap();
    }
}
