/// # 建造者模式（Builder Pattern）示例
///
/// 本模块演示了如何使用 Rust 实现建造者模式。
/// 建造者模式将一个复杂对象的**构建过程**与其**表示**分离，
/// 使得同样的构建过程可以创建不同的表示。
///
/// ## 适用场景
/// - 对象的创建需要多个步骤或参数
/// - 部分参数是可选的，需要灵活组合
/// - 希望通过链式调用（Method Chaining）提升代码可读性
//   ============================================================
//    数据结构定义
//   ============================================================
///   代表一辆已完成构建的汽车。
///
/// 该结构体的所有字段均为必填项，不能直接实例化——
/// 应通过 [`CarBuilder`] 来构造，以保证字段完整性。
struct Car {
    /// 车型名称，例如 "Sedan"（轿车）、"SUV"
    model: String,
    /// 车身颜色，例如 "Red"、"Blue"
    color: String,
    /// 发动机型号，例如 "V6"、"V8"、"Electric"
    engine: String,
    /// 车门数量，例如 2、4
    doors: u8,
}

/// 汽车建造者，负责收集构建 [`Car`] 所需的所有参数。
///
/// 每个字段均为 `Option<T>`，表示"尚未设置"的初始状态。
/// 通过链式调用各 setter 方法逐步填充字段，
/// 最终调用 [`CarBuilder::build`] 完成构建并做合法性校验。
struct CarBuilder {
    /// 可选的车型名称
    model: Option<String>,
    /// 可选的车身颜色
    color: Option<String>,
    /// 可选的发动机型号
    engine: Option<String>,
    /// 可选的车门数量
    doors: Option<u8>,
}

#[derive(Debug)]
enum BuildError {
    MissingModel,
    MissingColor,
    MissingEngine,
    MissingDoors,
}

// ============================================================
//  CarBuilder 方法实现
// ============================================================

impl CarBuilder {
    /// 创建一个空白的 `CarBuilder`，所有字段初始化为 `None`。
    ///
    /// # 示例
    /// ```
    /// let builder = CarBuilder::new();
    /// ```
    fn new() -> Self {
        CarBuilder {
            model: None,
            color: None,
            engine: None,
            doors: None,
        }
    }

    /// 设置车型名称。
    ///
    /// 接收 `&str` 并在内部转换为 `String`，避免调用方传入带所有权的字符串。
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `model`：车型名称字符串切片
    fn model(mut self, model: &str) -> Self {
        self.model = Some(model.to_string());
        self // 返回自身，支持链式调用
    }

    /// 设置车身颜色。
    ///
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `color`：颜色字符串切片
    fn color(mut self, color: &str) -> Self {
        self.color = Some(color.to_string());
        self
    }

    /// 设置发动机型号。
    ///
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `engine`：发动机型号字符串切片
    fn engine(mut self, engine: &str) -> Self {
        self.engine = Some(engine.to_string());
        self
    }

    /// 设置车门数量。
    ///
    /// 使用 `u8` 类型，足以表示 0~255 扇门，满足实际需求。
    /// 返回 `Self` 以支持**链式调用**。
    ///
    /// # 参数
    /// - `doors`：车门数量
    fn doors(mut self, doors: u8) -> Self {
        self.doors = Some(doors);
        self
    }

    /// 消耗建造者，校验所有字段并构建 [`Car`] 实例。
    ///
    /// # 返回值
    /// - `Ok(Car)`：所有字段均已设置，构建成功
    /// - `Err(&'static str)`：存在未设置的字段，返回错误描述
    ///
    /// # 注意
    /// 调用此方法后，`CarBuilder` 的所有权被转移（consumed），
    /// 不可再次使用该建造者。
    ///
    /// # 示例
    /// ```
    /// let result = CarBuilder::new()
    ///     .model("Sedan")
    ///     .color("Red")
    ///     .engine("V6")
    ///     .doors(4)
    ///     .build();
    ///
    /// assert!(result.is_ok());
    /// ```
    fn build(self) -> Result<Car, BuildError> {
        // unnecessary_unwrap
        // // 校验：所有必填字段必须已设置
        // if self.model.is_some()
        //     && self.color.is_some()
        //     && self.engine.is_some()
        //     && self.doors.is_some()
        // {
        //     // 所有字段均有值，安全地 unwrap 并构造 Car
        //     Ok(Car {
        //         model: self.model.unwrap(),
        //         color: self.color.unwrap(),
        //         engine: self.engine.unwrap(),
        //         doors: self.doors.unwrap(),
        //     })
        // } else {
        //     // 存在缺失字段，返回错误信息
        //     Err("Missing fields")
        // }

        // rust 1.65 version
        // let CarBuilder {
        //     model,
        //     color,
        //     engine,
        //     doors,
        // } = self;

        // let Some(model) = model else {
        //     return Err("Missing model");
        // };
        // let Some(color) = color else {
        //     return Err("Missing color");
        // };
        // let Some(engine) = engine else {
        //     return Err("Missing engine");
        // };
        // let Some(doors) = doors else {
        //     return Err("Missing doors");
        // };

        // Ok(Car {
        //     model,
        //     color,
        //     engine,
        //     doors,
        // })
        Ok(Car {
            model: self.model.ok_or(BuildError::MissingModel)?,
            color: self.color.ok_or(BuildError::MissingColor)?,
            engine: self.engine.ok_or(BuildError::MissingEngine)?,
            doors: self.doors.ok_or(BuildError::MissingDoors)?,
        })
    }
}

// ============================================================
//  程序入口
// ============================================================

/// 程序入口，演示建造者模式的完整使用流程。
///
/// 通过 `CarBuilder` 链式调用依次设置各属性，
/// 最后调用 `build()` 完成构建并通过模式匹配处理成功/失败两种情况。
#[test]
fn test_car1() {
    // 使用建造者模式链式构建一辆汽车：
    //   1. CarBuilder::new()  —— 创建空白建造者
    //   2. .model("Sedan")    —— 设置车型
    //   3. .color("Red")      —— 设置颜色
    //   4. .engine("V6")      —— 设置发动机
    //   5. .doors(4)          —— 设置车门数量
    //   6. .build()           —— 校验并生成 Car，返回 Result<Car, &str>
    let car = CarBuilder::new()
        .model("Sedan")
        .color("Red")
        .engine("V6")
        .doors(4)
        .build();

    // 模式匹配处理构建结果
    match car {
        // 构建成功：打印汽车详细信息
        Ok(c) => println!(
            "Car built: {} {} with {} engine and {} doors",
            c.color, c.model, c.engine, c.doors
        ),
        // 构建失败：打印错误原因（例如缺少必填字段）
        Err(e) => {
            println!("构建失败:{:?}", e);
        }
    }
}
