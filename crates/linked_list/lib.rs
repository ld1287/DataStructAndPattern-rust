#[path = "test/test_linked_list.rs"]
mod test_linked_list;

use std::boxed::Box;
// use std::marker::PhantomData;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::mem;
use std::ptr::NonNull;

// 节点
pub struct Node<T> {
    next: Option<NonNull<Node<T>>>,
    prev: Option<NonNull<Node<T>>>,
    element: T,
}
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

impl<T> Node<T> {
    pub fn new(element: T) -> Self {
        Node {
            next: None,
            prev: None,
            element,
        }
    }
}
impl<T> LinkedList<T> {
    pub const fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
        }
    }
    /// 头插入
    /// # Safety
    /// 调用者必须保证：
    /// - `node` 指向一个有效的、已正确初始化的 `Node<T>`。
    /// - 该节点当前未链接到任何其他链表中。
    /// - 调用期间不能有其他可变引用访问该节点
    pub unsafe fn push_front_node(&mut self, node: NonNull<Node<T>>) {
        unsafe {
            (*node.as_ptr()).next = self.head;
            (*node.as_ptr()).prev = None;
            let node = Some(node);
            match self.head {
                None => self.tail = node,
                Some(head) => (*head.as_ptr()).prev = node,
            }
            self.head = node;
            self.len += 1;
        }
    }

    /// 头出链
    /// # Safety
    /// 调用者必须保证：
    pub fn pop_front_node(&mut self) -> Option<Box<Node<T>>> {
        self.head.map(|node| unsafe {
            // SAFETY:
            // node.as_ptr() 是有效的，因为它来自 Box::into_raw ，且尚未释放
            // 有独占访问权，因为没有其他引用存在
            let node = Box::from_raw(node.as_ptr());
            self.head = node.next;
            match self.head {
                None => self.tail = None,
                Some(head) => (*head.as_ptr()).prev = None,
            }
            self.len -= 1;
            node
        })
    }
    /// 尾入链
    /// # Safety
    /// 调用者必须保证：
    pub unsafe fn push_back_node(&mut self, node: NonNull<Node<T>>) {
        unsafe {
            (*node.as_ptr()).next = None;
            (*node.as_ptr()).prev = self.tail;
            let node = Some(node);
            match self.tail {
                None => self.head = node,
                Some(tail) => (*tail.as_ptr()).next = node,
            }
            self.tail = node;
            self.len += 1;
        }
    }
    // 尾出链
    pub fn pop_back_node(&mut self) -> Option<Box<Node<T>>> {
        self.tail.map(|node| unsafe {
            let node = Box::from_raw(node.as_ptr());
            self.tail = node.prev;
            match self.tail {
                None => self.tail = None,
                Some(tail) => (*tail.as_ptr()).next = None,
            }
            self.len -= 1;
            node
        })
    }
    /// 移除中间元素
    /// # Safety
    /// 调用者必须保证：
    pub unsafe fn unlink_node(&mut self, mut node: NonNull<Node<T>>) {
        let node = unsafe { node.as_mut() };
        match node.prev {
            Some(prev) => unsafe { (*prev.as_ptr()).next = node.next },
            None => self.head = node.next,
        };
        match node.next {
            Some(next) => unsafe { (*next.as_ptr()).prev = node.prev },
            None => self.tail = node.prev,
        };
        self.len -= 1;
    }

    /// # Safety
    /// 调用者必须保证：
    pub unsafe fn append(&mut self, other: &mut Self) {
        match self.tail {
            None => mem::swap(self, other),
            Some(mut tail) => {
                if let Some(mut other_head) = other.head.take() {
                    unsafe {
                        tail.as_mut().next = Some(other_head);
                        other_head.as_mut().prev = Some(tail);
                    }
                    self.tail = other.tail.take();
                    self.len += mem::replace(&mut other.len, 0);
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }
    pub fn len(&self) -> usize {
        self.len
    }

    /// 获取指定索引的可变引用
    /// # Safety
    /// 调用者必须保证：
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }
        let mut current = self.head;
        let mut i = 0;
        while let Some(node_ptr) = current {
            if i == index {
                unsafe { return Some(&mut (*node_ptr.as_ptr()).element) }
            }
            unsafe {
                current = (*node_ptr.as_ptr()).next;
                i += 1;
            }
        }
        None
    }

    /// 替换指定索引的元素
    /// # Safety
    /// 调用者必须保证：
    pub fn set(&mut self, index: usize, value: T) -> Option<T> {
        if index >= self.len {
            return None;
        }
        let mut current = self.head;
        let mut i = 0;
        while let Some(node_ptr) = current {
            if i == index {
                unsafe {
                    let node = &mut (*node_ptr.as_ptr());
                    let old = mem::replace(&mut node.element, value);
                    return Some(old);
                }
            }
            unsafe { current = (*node_ptr.as_ptr()).next }
            i += 1;
        }
        None
    }
}

// 创建一个包含指定元素的节点，并返回其NonNull指针
/// # Safety
/// 调用者必须保证：
pub unsafe fn make_node<T>(elem: T) -> NonNull<Node<T>> {
    let boxed = Box::new(Node::new(elem));
    unsafe { NonNull::new_unchecked(Box::into_raw(boxed)) }
}

impl<T: std::fmt::Display> std::fmt::Display for LinkedList<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        let mut current = self.head;
        while let Some(node_ptr) = current {
            unsafe {
                let node = node_ptr.as_ref();
                node.element.fmt(f)?;
                current = node.next;
                if current.is_some() {
                    write!(f, ", ")?;
                }
            }
        }
        write!(f, "]")
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: std::fmt::Debug> LinkedList<T> {
    pub fn print(&self) {
        print!("[");
        let mut current = self.head;
        while let Some(node_ptr) = current {
            unsafe {
                let node = node_ptr.as_ref();
                print!("{:?}", node.element);
                current = node.next;
                if current.is_some() {
                    print!(", ");
                }
            }
        }
        println!("]");
    }
}

// 迭代器打印
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a Node<T>>,
}

impl<T> LinkedList<T> {
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }
}
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node_ptr| unsafe {
            let node = node_ptr.as_ref();
            self.next = node.next;
            &node.element
        })
    }
}
