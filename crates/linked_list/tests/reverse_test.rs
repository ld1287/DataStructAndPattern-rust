use linked_list::singly_list::{SinglyLinkedList, make_node};

#[test]
fn reverse_works() {
    let mut list = SinglyLinkedList::new();
    unsafe {
        list.push_back_node(make_node(1));
        list.push_back_node(make_node(2));
        list.push_back_node(make_node(3));
    }
    assert_eq!(list.len(), 3);
    list.reverse();
    let values: Vec<i32> = list.iter().copied().collect();
    assert_eq!(values, vec![3, 2, 1]);
    assert_eq!(list.len(), 3);
    assert!(list.head.is_some() && list.tail.is_some());
}

#[test]
fn reverse_empty_and_single() {
    let mut empty: SinglyLinkedList<i32> = SinglyLinkedList::new();
    empty.reverse();
    assert!(empty.is_empty());

    let mut single = SinglyLinkedList::new();
    unsafe { single.push_back_node(make_node(42)) };
    single.reverse();
    let values: Vec<i32> = single.iter().copied().collect();
    assert_eq!(values, vec![42]);
    assert_eq!(single.len(), 1);
}
