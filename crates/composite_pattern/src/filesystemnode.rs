use std::cell::RefCell;
use std::rc::Rc;

// 构建一个文件系统的表示
trait FileSystemNode {
    fn name(&self) -> &str;
    fn size(&self) -> u64;
}

struct File {
    name: String,
    size: u64,
}

impl FileSystemNode for File {
    fn name(&self) -> &str {
        &self.name
    }
    fn size(&self) -> u64 {
        self.size
    }
}

struct Directory {
    name: String,
    children: Vec<Rc<RefCell<dyn FileSystemNode>>>,
}

impl FileSystemNode for Directory {
    fn name(&self) -> &str {
        &self.name
    }
    fn size(&self) -> u64 {
        self.children
            .iter()
            .map(|child| child.borrow().size())
            .sum()
    }
}

//
impl Directory {
    fn add_child(&mut self, child: Rc<RefCell<dyn FileSystemNode>>) {
        self.children.push(child);
    }
}
