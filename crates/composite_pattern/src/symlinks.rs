use std::cell::RefCell;
use std::rc::Rc;

trait FileSystemNode {
    fn name(&self) -> &str;
    fn size(&self) -> u64;
}

struct File {
    name: String,
    size: u64,
}

struct Directory {
    name: String,
    children: Vec<Rc<RefCell<Node>>>,
}

impl Directory {
    fn add_child(&mut self, child: Rc<RefCell<Node>>) {
        self.children.push(child);
    }
    fn size(&self) -> u64 {
        self.children
            .iter()
            .map(|child| child.borrow().size())
            .sum()
    }
    // 添加自定义迭代器
    // 遍历整个文件系统并打印所有文件和目录的名称
    fn traverse(&self) {
        for child in &self.children {
            match &*child.borrow() {
                Node::File(file) => println!("File: {}", file.name),
                Node::Directory(dir) => {
                    println!("Directory: {}", dir.name);
                    dir.traverse();
                }
                Node::Symlink(link) => {
                    println!("Symlink: {} -> {}", link.name, link.target.borrow().name())
                }
            }
        }
    }
}

// 引入符号链接
struct Symlink {
    name: String,
    target: Rc<RefCell<Node>>,
}

impl Symlink {
    fn new(name: String, target: Rc<RefCell<Node>>) -> Self {
        Symlink { name, target }
    }
}
enum Node {
    File(File),
    Directory(Directory),
    Symlink(Symlink),
}

impl FileSystemNode for Node {
    fn name(&self) -> &str {
        match self {
            Node::File(file) => &file.name,
            Node::Directory(dir) => &dir.name,
            Node::Symlink(link) => &link.name,
        }
    }
    fn size(&self) -> u64 {
        match self {
            Node::File(file) => file.size,
            Node::Directory(dir) => dir.size(),
            Node::Symlink(link) => link.target.borrow().size(),
        }
    }
}
