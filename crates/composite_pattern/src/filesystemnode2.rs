/// 本模块演示了**组合模式（Composite Pattern）**在文件系统场景中的 Rust 实现。
///
/// 设计思路：
/// - 使用 `enum Node` 统一表示"文件"与"目录"两种节点，避免 trait object 的动态分发开销。
/// - 目录的子节点通过 `Vec<Rc<RefCell<Node>>>` 存储，支持多所有者（`Rc`）与内部可变性（`RefCell`）。
/// - `FileSystemNode` trait 抽象出所有节点共有的行为（获取名称、计算大小），
///   让调用方可以用统一的接口操作文件或目录，无需关心具体类型。

use std::cell::RefCell; // 提供运行时内部可变性，允许在不可变引用下修改内部数据
use std::rc::Rc; // 提供引用计数智能指针，允许同一节点被多个父节点共享所有权

// ─────────────────────────────────────────────
// Trait 定义
// ─────────────────────────────────────────────

/// 文件系统节点的统一抽象接口。
///
/// 无论是普通文件还是目录，都必须实现该 trait，
/// 从而保证调用方可以用相同的方式访问任意节点。
trait FileSystemNode {
    /// 返回节点的名称（文件名或目录名）。
    fn name(&self) -> &str;

    /// 返回节点占用的字节数。
    /// - 对于文件：返回文件自身的大小。
    /// - 对于目录：递归累加所有子节点的大小之和。
    fn size(&self) -> u64;
}

// ─────────────────────────────────────────────
// 叶子节点：File（文件）
// ─────────────────────────────────────────────

/// 表示文件系统中的一个**普通文件**（叶子节点）。
///
/// 文件没有子节点，是组合树的末端。
struct File {
    /// 文件名，例如 `"readme.txt"`。
    name: String,

    /// 文件大小，单位为字节。
    size: u64,
}

// ─────────────────────────────────────────────
// 组合节点：Directory（目录）
// ─────────────────────────────────────────────

/// 表示文件系统中的一个**目录**（组合节点）。
///
/// 目录可以包含任意数量的子节点（文件或子目录），
/// 通过 `children` 字段以 `Rc<RefCell<Node>>` 的形式持有它们：
/// - `Rc`：允许同一子节点被多个地方引用（共享所有权）。
/// - `RefCell`：允许在运行时对子节点进行可变借用（内部可变性）。
struct Directory {
    /// 目录名，例如 `"documents"`。
    name: String,

    /// 子节点列表，每个子节点可以是文件或子目录。
    children: Vec<Rc<RefCell<Node>>>,
}

impl Directory {
    /// 向当前目录追加一个子节点。
    ///
    /// # 参数
    /// - `child`：待添加的子节点，以 `Rc<RefCell<Node>>` 形式传入，
    ///   可与外部代码共享所有权。
    fn add_child(&mut self, child: Rc<RefCell<Node>>) {
        self.children.push(child);
    }

    /// 递归计算目录的总大小。
    ///
    /// 遍历 `children`，对每个子节点调用 `.borrow().size()`：
    /// - `.borrow()` 在运行时获取 `RefCell` 的不可变借用。
    /// - `.size()` 根据子节点类型递归计算（文件返回自身大小，子目录继续递归）。
    /// - `.sum()` 将所有子节点的大小累加为目录总大小。
    fn size(&self) -> u64 {
        self.children
            .iter()
            .map(|child| child.borrow().size()) // 运行时借用并递归求大小
            .sum()
    }
}

// ─────────────────────────────────────────────
// 统一枚举：Node（节点）
// ─────────────────────────────────────────────

/// 文件系统节点的统一枚举类型，可以是文件或目录。
///
/// 使用 `enum` 而非 trait object（`Box<dyn FileSystemNode>`）的优势：
/// - 无堆分配开销（节点内联存储在枚举中）。
/// - 编译期静态分发，性能更好。
/// - 模式匹配更直观，代码可读性高。
enum Node {
    /// 叶子节点：普通文件。
    File(File),

    /// 组合节点：目录（可包含子节点）。
    Directory(Directory),
}

// ─────────────────────────────────────────────
// 为 Node 实现 FileSystemNode trait
// ─────────────────────────────────────────────

impl FileSystemNode for Node {
    /// 通过模式匹配，将调用分发到对应变体，返回节点名称。
    fn name(&self) -> &str {
        match self {
            Node::File(file) => &file.name,           // 文件：返回文件名
            Node::Directory(dir) => &dir.name,        // 目录：返回目录名
        }
    }

    /// 通过模式匹配，将调用分发到对应变体，返回节点大小。
    fn size(&self) -> u64 {
        match self {
            Node::File(file) => file.size,            // 文件：直接返回文件大小
            Node::Directory(dir) => dir.size(),       // 目录：递归累加子节点大小
        }
    }
}

// ─────────────────────────────────────────────
// 单元测试
// ─────────────────────────────────────────────

#[test]
fn test_file() {
    // ── 创建两个叶子文件节点 ──────────────────────────────────────────
    // 使用 Rc<RefCell<Node>> 包装，使得文件可以被多个目录共享（本例中各属一个目录）。

    let file1 = Rc::new(RefCell::new(Node::File(File {
        name: String::from("file1.txt"),
        size: 1200, // 文件大小：1200 字节
    })));

    let file2 = Rc::new(RefCell::new(Node::File(File {
        name: String::from("file2.txt"),
        size: 3400, // 文件大小：3400 字节
    })));

    // ── 创建目录并添加子节点 ──────────────────────────────────────────
    let mut directory = Directory {
        name: String::from("documents"),
        children: vec![], // 初始为空目录
    };
    directory.add_child(file1); // 将 file1 加入目录
    directory.add_child(file2); // 将 file2 加入目录

    // ── 将目录包装为根节点 ────────────────────────────────────────────
    // 用 Rc<RefCell<Node>> 包装根目录，统一节点类型，方便后续扩展（如再嵌套到上层目录）。
    let root = Rc::new(RefCell::new(Node::Directory(directory)));

    // ── 验证输出 ──────────────────────────────────────────────────────
    // root.borrow() 获取 RefCell 的不可变借用，然后调用 trait 方法。
    // 预期输出：Total size of 'documents':4600
    println!(
        "Total size of '{}':{}",
        root.borrow().name(), // 获取根目录名称 → "documents"
        root.borrow().size()  // 递归计算总大小 → 1200 + 3400 = 4600
    );
}
