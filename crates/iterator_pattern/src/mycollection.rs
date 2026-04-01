use std::vec::Vec;

// 自定义消耗型迭代器 IntoIterator
pub struct MyCollection<T> {
    items: Vec<T>,
}

impl<T> MyCollection<T> {
    pub fn new(items: Vec<T>) -> Self {
        MyCollection { items: items }
    }
}

impl<T> IntoIterator for MyCollection<T> {
    type Item = T;
    type IntoIter = MyCollectionIterator<T>;
    fn into_iter(self) -> Self::IntoIter {
        MyCollectionIterator {
            iter: self.items.into_iter(),
        }
    }
}

pub struct MyCollectionIterator<T> {
    iter: std::vec::IntoIter<T>,
}
impl<T> Iterator for MyCollectionIterator<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}
