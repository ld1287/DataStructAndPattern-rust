#[cfg(test)]
mod tests {
    use crate::LinkedList;
    use crate::Node;
    // use std::boxed;
    use crate::make_node;
    use std::ptr::NonNull;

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
        unsafe {
            list1.append(&mut list2);
        }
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

    #[test]
    fn test_append_empty() {
        let mut list1 = LinkedList::new();
        let mut list2 = LinkedList::new();
        unsafe {
            for i in 0..3 {
                list1.push_front_node(make_node(i));
            }
        }
        let len1 = list1.len();
        unsafe {
            list1.append(&mut list2);
        }
        assert_eq!(list1.len(), len1);
        assert!(list2.is_empty());
        while list1.pop_front_node().is_some() {}
    }
    #[test]
    fn test_unlink_node() {
        let mut list = LinkedList::new();
        let mut nodes = vec![];
        unsafe {
            for i in 0..5 {
                let ptr = make_node(i);
                nodes.push(ptr);
                list.push_front_node(ptr);
            }
        }
        // [4,3,2,1,0]
        assert_eq!(list.len(), 5);
        // 移除中间节点（element:2,即nodes[2]）
        unsafe {
            list.unlink_node(nodes[2]);
            drop(Box::from_raw(nodes[2].as_ptr()));
        }
        assert_eq!(list.len(), 4);
        let expected = vec![4, 3, 1, 0];
        let mut cur = list.head;
        let mut idx = 0;
        while let Some(ptr) = cur {
            unsafe {
                assert_eq!((*ptr.as_ptr()).element, expected[idx]);
                cur = (*ptr.as_ptr()).next;
                idx += 1;
            }
        }
        assert_eq!(idx, expected.len());
        while list.pop_front_node().is_some() {}
    }
    #[test]
    fn test_unlink_head() {
        let mut list = LinkedList::new();
        let mut nodes = vec![];
        unsafe {
            for i in 0..3 {
                let ptr = make_node(i);
                nodes.push(ptr);
                list.push_front_node(ptr);
            }
        }
        // [2,1,0]
        assert_eq!(list.len(), 3);
        // 移除 nodes[2] (element:0)
        unsafe {
            list.unlink_node(nodes[2]);
            drop(Box::from_raw(nodes[2].as_ptr()));
        }
        assert_eq!(list.len(), 2);
        let expected = vec![1, 0];
        let mut cur = list.head;
        let mut idx = 0;
        while let Some(ptr) = cur {
            unsafe {
                assert_eq!((*ptr.as_ptr()).element, expected[idx]);
                cur = (*ptr.as_ptr()).next;
                idx += 1;
            }
        }
        while list.pop_front_node().is_some() {}
    }

    #[test]
    fn test_unlink_tail() {
        let mut list = LinkedList::new();
        let mut nodes = vec![];
        unsafe {
            for i in 0..3 {
                let ptr = make_node(i);
                nodes.push(ptr);
                list.push_front_node(ptr);
            }
        }
        unsafe {
            list.unlink_node(nodes[0]);
            drop(Box::from_raw(nodes[0].as_ptr()));
        }

        assert_eq!(list.len(), 2);
        let expected = vec![2, 1];
        let mut cur = list.head;
        let mut idx = 0;
        while let Some(ptr) = cur {
            unsafe {
                assert_eq!((*ptr.as_ptr()).element, expected[idx]);
                cur = (*ptr.as_ptr()).next;
                idx += 1;
            }
        }
        while list.pop_front_node().is_some() {}
    }
    #[test]
    fn test_pop_all() {
        let mut list = LinkedList::new();
        unsafe {
            for i in 0..5 {
                list.push_front_node(make_node(i));
            }
        }
        assert_eq!(list.pop_front_node().unwrap().element, 4);
        assert_eq!(list.pop_front_node().unwrap().element, 3);
        assert_eq!(list.pop_front_node().unwrap().element, 2);
        assert_eq!(list.pop_front_node().unwrap().element, 1);
        assert_eq!(list.pop_front_node().unwrap().element, 0);
        assert!(list.is_empty());
    }
    #[test]
    fn test_print() {
        let mut list = LinkedList::new();
        unsafe {
            for i in 0..5 {
                list.push_front_node(make_node(i));
            }
        }
        list.print();
    }

    #[test]
    fn test_print_display() {
        let mut list = LinkedList::new();
        unsafe {
            for i in 0..5 {
                list.push_front_node(make_node(i));
            }
        }
        println!("{}", list);
    }

    #[test]
    fn test_get_mut() {
        let mut list = LinkedList::new();
        unsafe {
            for i in 0..5 {
                list.push_front_node(make_node(i));
            }
        }
        if let Some(value) = list.get_mut(2) {
            *value *= 20;
        };
        list.print();
    }
    #[test]
    fn test_set() {
        let mut list = LinkedList::new();
        unsafe {
            for i in 0..5 {
                list.push_front_node(make_node(i));
            }
        }
        list.set(2, 40);
        list.print();
    }
}
