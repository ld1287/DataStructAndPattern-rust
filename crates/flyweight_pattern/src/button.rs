/// 享元模式（Flyweight Pattern）— 单线程基础实现
///
/// # 模式概述
/// 享元模式通过共享技术有效支持大量细粒度对象的复用，核心在于将对象状态拆分为：
///
/// - **内部状态**（Intrinsic State）：存储在享元对象内部，可被多个上下文共享，
///   不随外部环境变化而改变。本例中为按钮的 `color`（颜色）和 `font`（字体）。
///
/// - **外部状态**（Extrinsic State）：不存储在享元对象内部，由调用方在使用时传入，
///   随上下文变化而不同。本例中为按钮的绘制坐标 `(x, y)`。
///
/// # 与 bt_rw.rs 的对比
/// | 特性         | button.rs（本文件）         | bt_rw.rs                        |
/// |--------------|-----------------------------|---------------------------------|
/// | 线程安全     | ❌ 单线程，无锁              | ✅ 多线程，`RwLock` 保护         |
/// | 工厂可变性   | `&mut self`（需要可变引用）  | `&self`（内部可变性）            |
/// | 适用场景     | 单线程、简单场景             | 多线程并发场景                   |
///
/// 本文件是享元模式的**单线程版本**，结构更简洁，适合理解模式的基本原理。
use std::collections::HashMap;
use std::sync::Arc;

// ─────────────────────────────────────────────
// Trait 定义
// ─────────────────────────────────────────────

/// `Button` trait 定义按钮的公共行为接口。
///
/// 所有按钮类型都必须实现 `draw` 方法，将**外部状态**（坐标）
/// 与享元对象中存储的**内部状态**（颜色、字体）结合，完成渲染。
trait Button {
    /// 在指定坐标处绘制按钮。
    ///
    /// # 参数
    /// - `x`：绘制位置的横坐标（外部状态，由调用方传入）
    /// - `y`：绘制位置的纵坐标（外部状态，由调用方传入）
    fn draw(&self, x: i32, y: i32);
}

// ─────────────────────────────────────────────
// 享元对象
// ─────────────────────────────────────────────

/// `ButtonFlyWeight` 是享元对象，封装按钮的**内部状态**（可共享、不变的视觉属性）。
///
/// 同一组 `(color, font)` 组合在整个程序生命周期内只会创建**一个**实例，
/// 通过 `Arc` 智能指针在多个调用方之间共享，避免重复分配内存。
///
/// # 字段说明
/// - `color`：按钮背景色或前景色（如 `"red"`、`"blue"`）
/// - `font` ：按钮文字字体（如 `"Arial"`、`"Times New Roman"`）
struct ButtonFlyWeight {
    /// 按钮颜色（内部状态，创建后不可变）
    color: String,
    /// 按钮字体（内部状态，创建后不可变）
    font: String,
}

/// 为 `ButtonFlyWeight` 实现 `Button` trait，提供具体的绘制逻辑。
impl Button for ButtonFlyWeight {
    /// 将内部状态（color、font）与外部状态（x、y）组合，输出绘制信息。
    ///
    /// 实际项目中此处可替换为真实的 UI 渲染调用；
    /// 当前以 `println!` 模拟，便于演示和测试。
    fn draw(&self, x: i32, y: i32) {
        println!(
            "Drawing button at ({},{}) with color {} and font {}",
            x, y, self.color, self.font
        );
    }
}

// ─────────────────────────────────────────────
// 享元工厂
// ─────────────────────────────────────────────

/// `ButtonFactory` 是享元工厂，负责创建、缓存和分发 `ButtonFlyWeight` 实例。
///
/// # 内部结构
/// - `buttons`：享元池，以 `"{color}-{font}"` 为键存储已创建的享元对象。
///   值使用 `Arc<ButtonFlyWeight>` 包裹，使得工厂与调用方可以安全地共享
///   同一份数据，而无需复制。
///
/// # 与 bt_rw.rs 的差异
/// 本版本的 `buttons` 字段是普通 `HashMap`（无锁），因此：
/// - `get_button` 需要 `&mut self`（需要独占可变引用）。
/// - 工厂本身**不能**在多线程间共享（未实现 `Sync`）。
/// - 适合单线程场景，代码更简洁直观。
struct ButtonFactory {
    /// 享元池：键为 `"{color}-{font}"` 组合字符串，值为对应的享元对象。
    buttons: HashMap<String, Arc<ButtonFlyWeight>>,
}

impl ButtonFactory {
    /// 创建一个享元池为空的 `ButtonFactory` 实例。
    ///
    /// # 返回值
    /// 返回初始状态的工厂，后续通过 `get_button` 按需填充享元池。
    fn new() -> Self {
        ButtonFactory {
            buttons: HashMap::new(),
        }
    }

    /// 获取（或创建）与指定颜色和字体匹配的享元按钮。
    ///
    /// # 工作流程
    /// 1. 以 `"{color}-{font}"` 拼接唯一键。
    /// 2. 在享元池（`HashMap`）中查找该键：
    ///    - **命中**：克隆 `Arc` 指针并返回（引用计数 +1，底层数据不复制）。
    ///    - **未命中**：创建新的 `ButtonFlyWeight`，插入享元池后返回。
    ///
    /// # 参数
    /// - `color`：按钮颜色字符串切片（如 `"red"`）
    /// - `font` ：按钮字体字符串切片（如 `"Arial"`）
    ///
    /// # 返回值
    /// 返回 `Arc<ButtonFlyWeight>`，调用方通过它调用 `draw` 等方法。
    /// 多次请求相同 `(color, font)` 组合时，返回的 `Arc` 均指向同一底层对象。
    ///
    /// # 注意
    /// 此方法需要 `&mut self`，因为可能向 `HashMap` 插入新条目（修改工厂状态）。
    fn get_button(&mut self, color: &str, font: &str) -> Arc<ButtonFlyWeight> {
        // 拼接唯一键：以 "-" 分隔颜色和字体，作为 HashMap 的查找依据
        let key = format!("{}-{}", color, font);

        if let Some(button) = self.buttons.get(&key) {
            // ── 缓存命中：克隆 Arc，引用计数 +1，不复制底层 ButtonFlyWeight 数据 ──
            button.clone()
        } else {
            // ── 缓存未命中：新建享元对象并存入享元池 ──
            let button = Arc::new(ButtonFlyWeight {
                color: color.to_string(),
                font: font.to_string(),
            });
            // 将新建的享元存入池中，供后续相同请求复用
            self.buttons.insert(key, button.clone());
            button
        }
    }
}

// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

/// 基础功能测试：验证享元工厂的缓存复用逻辑是否正确。
///
/// # 测试场景
/// 依次请求三个按钮：
/// 1. `button1`：颜色 `"red"`，字体 `"Arial"`      → 首次请求，**新建**享元。
/// 2. `button2`：颜色 `"blue"`，字体 `"Times New Roman"` → 首次请求，**新建**享元。
/// 3. `button3`：颜色 `"red"`，字体 `"Arial"`      → 与 `button1` 相同，**复用**享元。
///
/// # 验证要点
/// - `button1` 与 `button3` 的 `Arc` 指针指向**同一个** `ButtonFlyWeight` 实例
///   （可通过 `Arc::ptr_eq(&button1, &button3)` 验证，此处以输出观察为主）。
/// - 每次 `draw` 调用传入不同坐标（外部状态），但共享相同的颜色和字体（内部状态）。
///
/// # 预期输出
/// ```text
/// Drawing button at (10,20) with color red and font Arial
/// Drawing button at (30,40) with color blue and font Times New Roman
/// Drawing button at (50,60) with color red and font Arial
/// ```
#[test]
fn bt_test() {
    // 创建享元工厂（单线程使用，无需 Arc 包裹）
    let mut factory = ButtonFactory::new();

    // 请求 red/Arial 按钮：享元池为空，工厂新建并缓存该享元
    let button1 = factory.get_button("red", "Arial");
    // 传入外部状态 (10, 20)，结合内部状态完成绘制
    button1.draw(10, 20);

    // 请求 blue/Times New Roman 按钮：键不同，工厂再次新建并缓存
    let button2 = factory.get_button("blue", "Times New Roman");
    // 传入外部状态 (30, 40)，结合内部状态完成绘制
    button2.draw(30, 40);

    // 再次请求 red/Arial 按钮：键与 button1 相同，直接从享元池复用
    // button3 与 button1 共享同一个底层 ButtonFlyWeight 实例
    let button3 = factory.get_button("red", "Arial");
    // 传入不同的外部状态 (50, 60)，体现外部状态的独立性
    button3.draw(50, 60);

    // 可选断言：验证 button1 与 button3 确实指向同一享元对象
    assert!(Arc::ptr_eq(&button1, &button3), "button1 和 button3 应共享同一享元实例");

    // button2 与 button1/button3 是不同的享元对象
    assert!(!Arc::ptr_eq(&button1, &button2), "button1 和 button2 应是不同的享元实例");
}
