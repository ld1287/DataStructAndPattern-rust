#[cfg(test)]
mod tests {
    use crate::LinkedList;
    use crate::Node;
    // use std::boxed;
    use std::ptr::NonNull;

    // 创建一个包含指定元素的节点，并返回其NonNull指针
    unsafe fn make_node<T>(elem: T) -> NonNull<Node<T>> {
        let boxed = Box::new(Node::new(elem));
        unsafe { NonNull::new_unchecked(Box::into_raw(boxed)) }
    }

    #[test]
    fn test_new() {
        let list: LinkedList<i32> = LinkedList::new();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_default() {
        let list: LinkedList<i32> = Default::default();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_push_front_pop_front() {
        let mut list = LinkedList::new();
        unsafe {
            for i in 0..3 {
                list.push_front_node(make_node(i));
            }
        }
        assert_eq!(list.len(), 3);
        for i in (0..3).rev() {
            let node = list.pop_front_node().unwrap();
            assert_eq!(node.element, i);
        }
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_pop_front_single_element() {
        let mut list = LinkedList::new();
        unsafe {
            list.push_front_node(make_node(42));
        }
        assert_eq!(list.len(), 1);
        let node = list.pop_back_node().unwrap();
        assert_eq!(node.element, 42);
        assert_eq!(list.len(), 0);
        unsafe {
            list.push_back_node(make_node(123));
            list.push_back_node(make_node(456));
        }
        let node = list.pop_back_node().unwrap();
        assert_eq!(node.element, 456);
    }
    #[test]
    fn test_pop_back_single_element() {
        let mut list = LinkedList::new();
        unsafe {
            list.push_back_node(make_node(42));
        }
        assert_eq!(list.len(), 1);
        let node = list.pop_front_node().unwrap();
        assert_eq!(node.element, 42);
        assert_eq!(list.len(), 0);
        unsafe {
            list.push_front_node(make_node(123));
            list.push_front_node(make_node(456));
        }
        let node = list.pop_front_node().unwrap();
        assert_eq!(node.element, 456);
    }

    #[test]
    fn test_append() {
        let mut list1 = LinkedList::new();
        let mut list2 = LinkedList::new();
        unsafe {
            for i in 0..3 {
                list1.push_front_node(make_node(i));
            }
        }
        unsafe {
            for i in 3..6 {
                list2.push_front_node(make_node(i));
            }
        }
        list1.append(&mut list2);
        assert_eq!(list1.len(), 6);
        assert!(list2.is_empty());
        assert_eq!(list2.len(), 0);

        let expected = vec![2, 1, 0, 5, 4, 3];
        let mut cur = list1.head;
        let mut idx = 0;
        while let Some(ptr) = cur {
            unsafe {
                assert_eq!((*ptr.as_ptr()).element, expected[idx]);
                cur = (*ptr.as_ptr()).next;
                idx += 1;
            }
        }
        assert_eq!(idx, expected.len());
        // 清理剩余节点
        while list1.pop_front_node().is_some() {}
    }
}
