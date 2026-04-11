#![allow(dead_code)]
// 建造者模式

pub mod car;
pub mod car001;
pub mod car2;
pub mod database;
pub mod serverconfigbuilder;
pub mod user;

use std::sync::{Arc, Mutex};
use tokio::time::{Duration, sleep};

/// 最终产品：异步构建完成的汽车
struct AsyncCar {
    model: String,  // 型号
    color: String,  // 颜色
    engine: String, // 发动机
    doors: u8,      // 车门数量
}

/// 异步建造者：持有汽车各字段的中间状态
/// 所有字段均为 Option，表示"尚未设置"，由各异步步骤逐步填充
struct AsyncCarBuilder {
    model: Option<String>,
    color: Option<String>,
    engine: Option<String>,
    doors: Option<u8>,
}

impl AsyncCarBuilder {
    /// 创建一个新的建造者实例
    ///
    /// 返回 `Arc<Mutex<Self>>` 而非 `Self`，原因：
    /// - `Arc`：允许在多个异步任务间共享所有权（引用计数）
    /// - `Mutex`：保证多任务并发修改时的数据安全（互斥锁）
    fn new() -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(AsyncCarBuilder {
            model: None,
            color: None,
            engine: None,
            doors: None,
        }))
    }

    /// 异步设置车型
    ///
    /// 接收共享建造者的引用，设置 model 字段后模拟异步耗时操作，最后返回同一个建造者供链式调用。
    ///
    /// 注意：`MutexGuard` 必须在 `.await` 之前通过块作用域 `{ }` 提前释放，
    /// 否则跨越 `.await` 点持有锁会导致编译错误（`MutexGuard` 不是 `Send`）。
    async fn model(builder: Arc<Mutex<Self>>, model: &str) -> Arc<Mutex<Self>> {
        {
            // 加锁，修改字段，块结束时 MutexGuard 自动释放
            let mut b = builder.lock().unwrap();
            b.model = Some(model.to_string());
        } // ← 锁在此处释放，之后才可以安全 .await
        sleep(Duration::from_secs(1)).await; // 模拟异步 I/O 或耗时操作
        builder.clone() // 返回同一个 Arc，供下一步链式调用
    }

    /// 异步设置颜色（逻辑同 `model`）
    async fn color(builder: Arc<Mutex<Self>>, color: &str) -> Arc<Mutex<Self>> {
        {
            let mut b = builder.lock().unwrap();
            b.color = Some(color.to_string());
        }
        sleep(Duration::from_secs(1)).await;
        builder.clone()
    }

    /// 异步设置发动机型号（逻辑同 `model`）
    async fn engine(builder: Arc<Mutex<Self>>, engine: &str) -> Arc<Mutex<Self>> {
        {
            let mut b = builder.lock().unwrap();
            b.engine = Some(engine.to_string());
        }
        sleep(Duration::from_secs(1)).await;
        builder.clone()
    }

    /// 异步设置车门数量（逻辑同 `model`）
    async fn doors(builder: Arc<Mutex<Self>>, doors: u8) -> Arc<Mutex<Self>> {
        {
            let mut b = builder.lock().unwrap();
            b.doors = Some(doors);
        }
        sleep(Duration::from_secs(1)).await;
        builder.clone()
    }

    /// 消费建造者，构建最终的 `AsyncCar`
    ///
    /// 此处加锁后不再有 `.await`，因此不存在跨 await 持有锁的问题。
    /// 使用 `unwrap()` 直接取值——若某字段未设置则会 panic，
    /// 生产代码中建议改为返回 `Result<AsyncCar, BuildError>`。
    async fn build(builder: Arc<Mutex<Self>>) -> AsyncCar {
        let b = builder.lock().unwrap();
        AsyncCar {
            model: b.model.clone().unwrap(),
            color: b.color.clone().unwrap(),
            engine: b.engine.clone().unwrap(),
            doors: b.doors.unwrap(),
        }
    }
}

/// 程序入口
///
/// 使用 `#[tokio::main]` 宏启动多线程异步运行时（需要 tokio 的 `rt-multi-thread` feature）。
/// 通过嵌套 `.await` 依次调用各建造步骤，实现顺序异步构建：
///   model → color → engine → doors → build
#[tokio::main]
async fn main() {
    // 创建共享建造者
    let builder = AsyncCarBuilder::new();

    // 链式异步调用：每一步都等待上一步完成后再继续
    // 等价于顺序执行：set model → set color → set engine → set doors → build
    let car = AsyncCarBuilder::build(
        AsyncCarBuilder::doors(
            AsyncCarBuilder::engine(
                AsyncCarBuilder::color(
                    AsyncCarBuilder::model(builder.clone(), "Sedan").await, // 第1步：设置型号
                    "Red",
                )
                .await, // 第2步：设置颜色
                "V6",
            )
            .await, // 第3步：设置发动机
            4,
        )
        .await, // 第4步：设置车门数
    )
    .await; // 第5步：构建最终对象

    println!(
        "Async Car built: {} {} with {} engine and {} doors",
        car.color, car.model, car.engine, car.doors
    );
}
