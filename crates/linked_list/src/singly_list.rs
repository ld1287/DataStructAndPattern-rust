use std::boxed::Box;
use std::marker::PhantomData;
use std::mem;
use std::ptr::NonNull;

// 节点
pub struct Node<T> {
    pub next: Option<NonNull<Node<T>>>,
    pub element: T,
}

pub struct SinglyLinkedList<T> {
    pub head: Option<NonNull<Node<T>>>,
    pub tail: Option<NonNull<Node<T>>>,
    pub len: usize,
}

impl<T> Node<T> {
    pub fn new(element: T) -> Self {
        Node { next: None, element }
    }
}
impl<T> SinglyLinkedList<T> {
    pub const fn new() -> Self {
        SinglyLinkedList {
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
            let node = Some(node);
            if self.head.is_none() {
                self.tail = node;
            }
            self.head = node;
            self.len += 1;
        }
    }

    /// 头出链
    pub fn pop_front_node(&mut self) -> Option<Box<Node<T>>> {
        self.head.map(|node| unsafe {
            // SAFETY:
            // node.as_ptr() 是有效的，因为它来自 Box::into_raw ，且尚未释放
            // 有独占访问权，因为没有其他引用存在
            let node = Box::from_raw(node.as_ptr());
            self.head = node.next;
            if self.head.is_none() {
                self.tail = None;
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
            let node = Some(node);
            match self.tail {
                None => self.head = node,
                Some(tail) => (*tail.as_ptr()).next = node,
            }
            self.tail = node;
            self.len += 1;
        }
    }

    /// 移除指定元素所在的节点
    /// # Safety
    /// 调用者必须保证：
    pub unsafe fn unlink_node(&mut self, mut node: NonNull<Node<T>>) -> Option<Box<Node<T>>> {
        let node_ref = unsafe { node.as_mut() };
        let mut prev: Option<NonNull<Node<T>>> = None;
        let mut current = self.head;
        while let Some(cur_ptr) = current {
            if cur_ptr == node {
                match prev {
                    Some(prev_ptr) => unsafe { (*prev_ptr.as_ptr()).next = node_ref.next },
                    None => self.head = node_ref.next,
                }
                if self.head.is_none() {
                    self.tail = None;
                } else if self.tail == Some(node) {
                    self.tail = prev;
                }
                self.len -= 1;
                return Some(unsafe { Box::from_raw(node.as_ptr()) });
            }
            prev = current;
            current = unsafe { (*cur_ptr.as_ptr()).next };
        }
        None
    }

    /// # Safety
    /// 调用者必须保证：
    pub unsafe fn append(&mut self, other: &mut Self) {
        match self.tail {
            None => mem::swap(self, other),
            Some(mut tail) => {
                if let Some(other_head) = other.head.take() {
                    unsafe {
                        tail.as_mut().next = Some(other_head);
                    }
                    self.tail = other.tail.take();
                    self.len += mem::replace(&mut other.len, 0);
                }
            }
        }
    }

    /// 反转链表
    pub fn reverse(&mut self) {
        let mut current = self.head;
        let mut prev = None;
        self.tail = self.head;
        while let Some(node_ptr) = current {
            let next = unsafe { (*node_ptr.as_ptr()).next };
            unsafe { (*node_ptr.as_ptr()).next = prev }
            prev = current;
            current = next;
        }
        self.head = prev;
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }
    pub fn len(&self) -> usize {
        self.len
    }

    /// 获取指定索引的可变引用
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

impl<T: std::fmt::Display> std::fmt::Display for SinglyLinkedList<T> {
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

impl<T> Default for SinglyLinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: std::fmt::Debug> SinglyLinkedList<T> {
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

impl<T> SinglyLinkedList<T> {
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
