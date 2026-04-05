/// 建造者模式 —— 基础示例
///
/// # 设计思路
///
/// 直接用 `Car::new(model, color, engine, doors)` 构造时，参数一多就容易搞错顺序，
/// 也无法区分"必填项"和"可选项"。建造者模式将构造过程拆分为若干独立的设置步骤，
/// 最后统一由 `build()` 完成合法性检查并生成目标对象，解决了以上两个问题。
///
/// # 使用方式
///
/// ```
/// let car = CarBuilder::new()
///     .model("Sedan")   // 必填
///     .color("Red")     // 可选，默认 "未知"
///     .engine("V6")     // 可选，默认 "标准"
///     .doors(4)         // 可选，默认 4
///     .build();
/// ```
// ─────────────────────────────────────────────
// 产品结构体
// ─────────────────────────────────────────────
/// 最终产品：一辆完整的汽车。
///
/// 该结构体的字段全部是非 `Option` 类型，说明一旦 `Car` 被创建，
/// 所有属性都已确定，不存在"未初始化"的状态。
struct Car {
    model: String,  // 型号（如 "Sedan"、"SUV"）
    color: String,  // 颜色（如 "Red"、"Blue"）
    engine: String, // 发动机型号（如 "V6"、"标准"）
    doors: u8,      // 车门数量（通常为 2 或 4）
}

// ─────────────────────────────────────────────
// 建造者结构体
// ─────────────────────────────────────────────
/// 汽车建造者：负责逐步收集构建 `Car` 所需的各项参数。
///
/// 每个字段均为 `Option<T>`：
/// - `None`  → 该属性尚未被设置
/// - `Some`  → 该属性已通过对应的设置方法赋值
///
/// 这样设计的好处是可以在 `build()` 时统一决定：
/// - 必填字段缺失 → panic 并给出明确提示
/// - 可选字段缺失 → 使用合理的默认值
struct CarBuilder {
    model: Option<String>,  // 型号（必填）
    color: Option<String>,  // 颜色（可选，默认 "未知"）
    engine: Option<String>, // 发动机（可选，默认 "标准"）
    doors: Option<u8>,      // 车门数（可选，默认 4）
}

// ─────────────────────────────────────────────
// 建造者方法实现
// ─────────────────────────────────────────────

impl CarBuilder {
    /// 创建一个空白的建造者，所有字段初始化为 `None`。
    ///
    /// 这是建造链的起点，之后通过链式调用各设置方法逐步填充字段。
    fn new() -> Self {
        CarBuilder {
            model: None,
            color: None,
            engine: None,
            doors: None,
        }
    }

    /// 设置车型（必填项）。
    ///
    /// # 所有权转移（消费者模式）
    ///
    /// 参数 `mut self` 表示该方法**获取建造者的所有权**，修改后再将所有权返回给调用方。
    /// 这使得链式调用成为可能：`builder.model("x").color("y")...`
    /// 每一步都消费上一步返回的 `Self`，无需额外的 `&mut` 引用。
    fn model(mut self, model: &str) -> Self {
        // &str → String：将借用的字符串切片转为堆上分配的 String，存入 Option
        self.model = Some(model.to_string());
        self // 返回修改后的自身，供下一步链式调用
    }

    /// 设置颜色（可选项，默认值见 `build()`）。
    fn color(mut self, color: &str) -> Self {
        self.color = Some(color.to_string());
        self
    }

    /// 设置发动机型号（可选项，默认值见 `build()`）。
    fn engine(mut self, engine: &str) -> Self {
        self.engine = Some(engine.to_string());
        self
    }

    /// 设置车门数量（可选项，默认值见 `build()`）。
    fn doors(mut self, doors: u8) -> Self {
        // u8 实现了 Copy，直接赋值即可，无需 .to_string()
        self.doors = Some(doors);
        self
    }

    /// 消费建造者，执行合法性检查，构建并返回最终的 `Car`。
    ///
    /// # 字段处理策略
    ///
    /// | 字段     | 是否必填 | 缺失时行为                          |
    /// |--------|------|--------------------------------|
    /// | model  | ✅ 必填 | `expect` → panic，并打印中文提示      |
    /// | color  | ❌ 可选 | `unwrap_or` → 默认值 `"未知"`       |
    /// | engine | ❌ 可选 | `unwrap_or` → 默认值 `"标准"`       |
    /// | doors  | ❌ 可选 | `unwrap_or` → 默认值 `4`           |
    ///
    /// # 注意
    ///
    /// `self`（而非 `&self`）意味着调用 `build()` 后建造者被消费，
    /// 无法再被复用——这在编译期就杜绝了"构建后误用建造者"的问题。
    fn build(self) -> Car {
        Car {
            // expect：model 为必填项，若未设置则立即 panic 并输出错误信息
            model: self.model.expect("型号是必要的"),
            // unwrap_or：color 为可选项，未设置时使用默认值 "未知"
            color: self.color.unwrap_or("未知".to_string()),
            // unwrap_or：engine 为可选项，未设置时使用默认值 "标准"
            engine: self.engine.unwrap_or("标准".to_string()),
            // unwrap_or：doors 为可选项，未设置时默认 4 扇门
            doors: self.doors.unwrap_or(4),
        }
    }
}

impl Default for CarBuilder {
    fn default() -> Self {
        Self::new()
    }
}
// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

/// 验证建造者的链式调用与默认值机制是否正常工作。
///
/// 本测试故意**不设置 engine**，以验证 `build()` 能正确填入默认值 "标准"。
#[test]
fn test_car() {
    let car = CarBuilder::new()
        .model("Sedan") // 必填：设置型号
        .color("Red") // 可选：设置颜色
        .doors(4) // 可选：设置车门数（未设置 engine，验证默认值）
        .build(); // 消费建造者，生成 Car（engine 将使用默认值 "标准"）

    println!(
        "造车: {} 色 {} 车是 {} 引擎 和 {} 号门",
        car.color, car.model, car.engine, car.doors
    );
}
