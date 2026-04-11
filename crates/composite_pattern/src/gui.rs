/// 本模块演示了**组合模式（Composite Pattern）**在 GUI 组件树场景中的 Rust 实现。
///
/// 设计思路：
/// - `GuiComponent` trait 是所有 UI 组件的统一抽象接口，
///   叶子组件（`Button`、`TextField`）和容器组件（`Container`）都实现该接口。
/// - `Container` 通过 `Vec<Box<dyn GuiComponent>>` 持有子组件，
///   使用 trait object（`Box<dyn>`）支持在同一集合中存放不同类型的组件。
/// - 调用 `Container::render()` / `Container::resize()` 时，
///   会自动递归地将操作传播给所有子组件，调用方无需关心子组件的具体类型。
///   ─────────────────────────────────────────────
/// * Trait 定义
///   ─────────────────────────────────────────────
///   GUI 组件的统一抽象接口。
///
/// 所有 UI 元素（叶子组件或容器组件）都必须实现该 trait，
/// 从而保证调用方可以用完全相同的方式操作任意组件。
trait GuiComponent {
    /// 渲染（绘制）当前组件到屏幕。
    ///
    /// - 叶子组件：直接输出自身的渲染信息。
    /// - 容器组件：先输出自身信息，再递归渲染所有子组件。
    fn render(&self);

    /// 调整当前组件的尺寸。
    ///
    /// # 参数
    /// - `width`：新的宽度（像素）。
    /// - `height`：新的高度（像素）。
    ///
    /// - 叶子组件：直接更新自身的宽高字段。
    /// - 容器组件：将新尺寸递归应用到所有子组件。
    fn resize(&mut self, width: u32, height: u32);
}

// ─────────────────────────────────────────────
// 叶子组件：Button（按钮）
// ─────────────────────────────────────────────

/// 表示一个**按钮**（叶子组件），没有子组件。
struct Button {
    /// 按钮上显示的文字标签，例如 `"Submit"`。
    label: String,

    /// 按钮的宽度（像素）。
    width: u32,

    /// 按钮的高度（像素）。
    height: u32,
}

impl GuiComponent for Button {
    /// 渲染按钮：打印按钮的标签文字。
    fn render(&self) {
        println!("渲染按钮，按钮的标签文字: {}", self.label);
    }

    /// 调整按钮尺寸：直接更新 `width` 和 `height` 字段。
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
}

// ─────────────────────────────────────────────
// 叶子组件：TextField（文本输入框）
// ─────────────────────────────────────────────

/// 表示一个**文本输入框**（叶子组件），没有子组件。
struct TextField {
    /// 输入框中当前显示的文本内容，例如 `"Enter your name"`。
    text: String,

    /// 输入框的宽度（像素）。
    width: u32,

    /// 输入框的高度（像素）。
    height: u32,
}

impl GuiComponent for TextField {
    /// 渲染文本输入框：打印框内的文本内容。
    fn render(&self) {
        println!("渲染文本输入框,文本内容: {}", self.text);
    }

    /// 调整文本输入框尺寸：直接更新 `width` 和 `height` 字段。
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
}

// ─────────────────────────────────────────────
// 组合组件：Container（容器）
// ─────────────────────────────────────────────

/// 表示一个**容器**（组合组件），可以包含任意数量的子组件。
///
/// 子组件以 `Box<dyn GuiComponent>` 的形式存储在堆上：
/// - `Box`：将组件分配到堆内存，避免栈上的大小不确定问题。
/// - `dyn GuiComponent`：trait object，支持在同一 `Vec` 中存放
///   `Button`、`TextField` 乃至嵌套的 `Container` 等不同具体类型。
struct Container {
    /// 子组件列表，每个元素可以是任意实现了 `GuiComponent` 的类型。
    components: Vec<Box<dyn GuiComponent>>,
}

impl Container {
    /// 向容器追加一个子组件。
    ///
    /// # 参数
    /// - `component`：以 `Box<dyn GuiComponent>` 形式传入的子组件，
    ///   调用方需用 `Box::new(...)` 包装后传入。
    ///
    /// # 注意
    /// 方法名 `add_componenct` 为原始代码中的拼写，保持不变以兼容已有调用。
    fn add_componenct(&mut self, component: Box<dyn GuiComponent>) {
        self.components.push(component)
    }
}

impl GuiComponent for Container {
    /// 渲染容器及其所有子组件。
    ///
    /// 先打印容器自身的标识行，
    /// 再遍历 `components`，对每个子组件调用 `render()`，
    /// 实现**深度优先**的递归渲染。
    fn render(&self) {
        println!("渲染容器及其所有子组件:");
        for component in &self.components {
            component.render(); // 多态调用：运行时分发到具体类型的 render 实现
        }
    }

    /// 将新尺寸递归应用到容器内的**所有**子组件。
    ///
    /// 遍历 `components`，对每个子组件调用 `resize(width, height)`，
    /// 容器自身不持有独立的宽高字段，尺寸语义由子组件自行维护。
    fn resize(&mut self, width: u32, height: u32) {
        for component in &mut self.components {
            component.resize(width, height); // 多态调用：运行时分发到具体类型的 resize 实现
        }
    }
}

// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

#[test]
fn test_gui() {
    // ── 创建容器 ──────────────────────────────────────────────────────
    let mut container = Container {
        components: Vec::new(), // 初始为空容器
    };

    // ── 创建叶子组件 ──────────────────────────────────────────────────
    let buttong = Button {
        label: "提交".to_string(),
        width: 100, // 初始宽度：100 像素
        height: 50, // 初始高度：50 像素
    };

    let text_field = TextField {
        text: "输入你的名字".to_string(), // 原始代码中的拼写，保持不变
        width: 200,                       // 初始宽度：200 像素
        height: 40,                       // 初始高度：40 像素
    };

    // ── 将子组件加入容器 ──────────────────────────────────────────────
    // Box::new(...) 将组件移动到堆上，转为 Box<dyn GuiComponent> trait object。
    container.add_componenct(Box::new(buttong));
    container.add_componenct(Box::new(text_field));

    // ── 第一次渲染（初始尺寸）────────────────────────────────────────
    // 预期输出：
    //   Rendering Container:
    //   Rendering Button: Submit
    //   Rendering TextField with text: Enter yout name
    container.render();

    // ── 调整所有子组件尺寸 ────────────────────────────────────────────
    // 将容器内所有子组件的宽高统一调整为 300×150。
    container.resize(300, 150);

    // ── 第二次渲染（调整尺寸后）──────────────────────────────────────
    // 输出内容与第一次相同（render 不打印尺寸），
    // 但子组件内部的 width/height 字段已更新为 300/150。
    container.render();
}
