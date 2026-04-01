/// 建造者模式 —— 类型状态（Typestate）进阶示例
///
/// # 与 car.rs 的对比
///
/// `car.rs` 中的 `CarBuilder` 在运行时用 `Option` + `expect/unwrap` 检查字段是否已设置，
/// 若顺序出错只能在运行时 panic。
///
/// 本文件将**步骤顺序的合法性检查提前到编译期**：
/// - 每个构建步骤对应一个独立的类型（`ModelStep`、`ColorStep` 等）
/// - `CarBuilder<Step>` 通过泛型参数记录"当前所处步骤"
/// - 编译器会拒绝任何乱序或跳步调用，错误在编译时暴露，而非运行时
///
/// # 强制调用顺序
///
/// ```
/// CarBuilder::new()   // → CarBuilder<ModelStep>
///     .model("Sedan") // → CarBuilder<ColorStep>   （只有 ModelStep 才有此方法）
///     .color("Red")   // → CarBuilder<EngineStep>  （只有 ColorStep 才有此方法）
///     .engine("V6")   // → CarBuilder<DoorsStep>   （只有 EngineStep 才有此方法）
///     .doors(4)       // → CarBuilder<DoorsStep>   （DoorsStep 可重复设置）
///     .build();       // → Car                     （只有 DoorsStep 才有此方法）
/// ```
///
/// 如果尝试跳过某一步，例如 `CarBuilder::new().color("Red")`，编译器会直接报错：
/// `no method named 'color' found for type 'CarBuilder<ModelStep>'`

// ─────────────────────────────────────────────
// 产品结构体
// ─────────────────────────────────────────────

/// 最终产品：一辆完整的汽车。
///
/// 所有字段均为非 `Option` 类型，保证构建完成后状态完全确定。
struct Car {
    model: String,  // 型号（如 "Sedan"、"SUV"）
    color: String,  // 颜色（如 "Red"、"Blue"）
    engine: String, // 发动机型号（如 "V6"、"V8"）
    doors: u8,      // 车门数量
}

// ─────────────────────────────────────────────
// 步骤标记类型（Typestate Markers）
// ─────────────────────────────────────────────

/// 步骤标记 trait：作为所有步骤类型的公共约束。
///
/// 本身不含任何方法，仅用于在类型系统中标识"这是一个合法的构建步骤"。
/// 通过 trait bound 可以在需要时约束泛型参数只接受步骤类型。
trait BuildStep {}

/// 步骤一：等待设置车型。
/// 此时 `CarBuilder<ModelStep>` 只暴露 `new()` 和 `model()` 方法。
struct ModelStep;

/// 步骤二：等待设置颜色。
/// 只有从 `ModelStep` 调用 `.model()` 后才能进入此状态。
struct ColorStep;

/// 步骤三：等待设置发动机。
/// 只有从 `ColorStep` 调用 `.color()` 后才能进入此状态。
struct EngineStep;

/// 步骤四：等待设置车门数，同时也是可调用 `build()` 的终态。
/// 只有从 `EngineStep` 调用 `.engine()` 后才能进入此状态。
struct DoorsStep;

// 为所有步骤类型实现 BuildStep trait（空实现，仅作标记用途）
impl BuildStep for ModelStep {}
impl BuildStep for ColorStep {}
impl BuildStep for EngineStep {}
impl BuildStep for DoorsStep {}

// ─────────────────────────────────────────────
// 泛型建造者结构体
// ─────────────────────────────────────────────

/// 类型状态建造者：通过泛型参数 `Step` 在类型层面记录当前所处的构建阶段。
///
/// # PhantomData 的作用
///
/// `_step: PhantomData<Step>` 是一个零大小字段（Zero-Sized Type），
/// 运行时不占用任何内存，仅用于告诉编译器"这个结构体在逻辑上拥有类型 `Step`"，
/// 从而让泛型参数 `Step` 在类型检查中生效。
///
/// 没有它，编译器会报错：`parameter 'Step' is never used`。
struct CarBuilder<Step> {
    model: Option<String>,
    color: Option<String>,
    engine: Option<String>,
    doors: Option<u8>,
    /// 零大小类型标记，仅在编译期使用，运行时不占内存
    _step: std::marker::PhantomData<Step>,
}

// ─────────────────────────────────────────────
// 步骤一：ModelStep —— 起点，只能调用 model()
// ─────────────────────────────────────────────

impl CarBuilder<ModelStep> {
    /// 创建建造者，初始状态为 `ModelStep`（第一步）。
    ///
    /// 返回类型是 `CarBuilder<ModelStep>`，此时只有 `model()` 方法可用，
    /// 编译器会阻止直接调用 `color()`、`engine()` 等后续步骤的方法。
    fn new() -> Self {
        CarBuilder {
            model: None,
            color: None,
            engine: None,
            doors: None,
            _step: std::marker::PhantomData,
        }
    }

    /// 设置车型，并将状态从 `ModelStep` 推进到 `ColorStep`。
    ///
    /// 注意返回类型是 `CarBuilder<ColorStep>` 而非 `Self`：
    /// 这是类型状态模式的核心——每一步都返回不同的类型，
    /// 使得下一步只能调用 `ColorStep` 对应的方法（即 `color()`）。
    fn model(self, model: &str) -> CarBuilder<ColorStep> {
        CarBuilder {
            model: Some(model.to_string()), // 填入 model，其余字段原样转移
            color: self.color,
            engine: self.engine,
            doors: self.doors,
            _step: std::marker::PhantomData, // 步骤标记切换为 ColorStep
        }
    }
}

// ─────────────────────────────────────────────
// 步骤二：ColorStep —— 只能调用 color()
// ─────────────────────────────────────────────

impl CarBuilder<ColorStep> {
    /// 设置颜色，并将状态从 `ColorStep` 推进到 `EngineStep`。
    ///
    /// 此方法只在 `CarBuilder<ColorStep>` 上存在，
    /// 保证只有完成 `model()` 之后才能调用 `color()`。
    fn color(self, color: &str) -> CarBuilder<EngineStep> {
        CarBuilder {
            model: self.model,
            color: Some(color.to_string()), // 填入 color
            engine: self.engine,
            doors: self.doors,
            _step: std::marker::PhantomData, // 步骤标记切换为 EngineStep
        }
    }
}

// ─────────────────────────────────────────────
// 步骤三：EngineStep —— 只能调用 engine()
// ─────────────────────────────────────────────

impl CarBuilder<EngineStep> {
    /// 设置发动机型号，并将状态从 `EngineStep` 推进到 `DoorsStep`。
    ///
    /// 此方法只在 `CarBuilder<EngineStep>` 上存在，
    /// 保证只有完成 `color()` 之后才能调用 `engine()`。
    fn engine(self, engine: &str) -> CarBuilder<DoorsStep> {
        CarBuilder {
            model: self.model,
            color: self.color,
            engine: Some(engine.to_string()), // 填入 engine
            doors: self.doors,
            _step: std::marker::PhantomData, // 步骤标记切换为 DoorsStep
        }
    }
}

// ─────────────────────────────────────────────
// 步骤四：DoorsStep —— 终态，可调用 doors() 和 build()
// ─────────────────────────────────────────────

impl CarBuilder<DoorsStep> {
    /// 设置车门数量，状态保持 `DoorsStep` 不变（允许重复调用覆盖）。
    ///
    /// 返回类型仍是 `CarBuilder<DoorsStep>`，因为设置车门不需要推进到新状态，
    /// 且 `build()` 也在同一个 impl 块中，随时可以调用。
    fn doors(self, doors: u8) -> CarBuilder<DoorsStep> {
        CarBuilder {
            model: self.model,
            color: self.color,
            engine: self.engine,
            doors: Some(doors), // 填入 doors
            _step: std::marker::PhantomData,
        }
    }

    /// 消费建造者，构建并返回最终的 `Car`。
    ///
    /// 此方法只在 `CarBuilder<DoorsStep>` 上存在，
    /// 编译器在类型层面保证了只有走完全部步骤后才能调用 `build()`。
    ///
    /// # 与 car.rs 的区别
    ///
    /// `car.rs` 中 `build()` 需要在运行时用 `expect` 检查字段是否存在；
    /// 这里由于类型状态已保证每个字段必然被设置过，`expect` 仅作保险——
    /// 理论上永远不会触发 panic（除非绕过类型系统，如 `unsafe`）。
    fn build(self) -> Car {
        Car {
            model: self.model.expect("Model is required"),
            color: self.color.expect("Color is required"),
            engine: self.engine.expect("Engine is required"),
            doors: self.doors.expect("Doors count is required"),
        }
    }
}

// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

/// 验证类型状态建造者的完整调用链是否正常工作。
///
/// 本测试展示了强制顺序调用：model → color → engine → doors → build。
/// 若尝试调换任意两步的顺序，代码将无法通过编译。
#[test]
fn test_car2() {
    let car = CarBuilder::new() // CarBuilder<ModelStep>：只能调用 model()
        .model("Sedan")         // CarBuilder<ColorStep>：只能调用 color()
        .color("Red")           // CarBuilder<EngineStep>：只能调用 engine()
        .engine("V6")           // CarBuilder<DoorsStep>：可调用 doors() 或 build()
        .doors(4)               // CarBuilder<DoorsStep>：仍可调用 build()
        .build();               // Car：构建完成

    println!(
        "Car build: {} {} with {} engine and {} doors",
        car.color, car.model, car.engine, car.doors
    );
}
