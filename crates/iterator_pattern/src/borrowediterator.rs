/// 集合
pub struct BorrowedIterator<'a, T> {
    iter: std::slice::Iter<'a, T>,
}

impl<'a, T> BorrowedIterator<'a, T> {
    pub fn new(slice: &'a [T]) -> Self {
        BorrowedIterator { iter: slice.iter() }
    }
}

impl<'a, T> Iterator for BorrowedIterator<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}
