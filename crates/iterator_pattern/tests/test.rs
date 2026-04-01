#[cfg(test)]
mod tests {
    use iterator_pattern::BorrowedIterator;
    use iterator_pattern::Fibonacci;
    use iterator_pattern::MyCollection;
    use iterator_pattern::RangeIterator;
    #[test]
    fn test_iter() {
        let iter = RangeIterator::new(1, 5);
        println!("{}", iter);
    }
    #[test]
    fn test_iter2() {
        let iter = RangeIterator::new(5, 20);
        println!("{}", iter);
    }

    #[test]
    fn test_mycollect() {
        let collection = MyCollection::new(vec![1, 2, 3, 4, 5, 6]);
        for item in collection {
            println!("{}", item);
        }
    }

    #[test]
    fn test_borrowed() {
        let data = [1, 2, 3, 4, 5, 6, 7];
        let mut iter = BorrowedIterator::new(&data);
        while let Some(value) = iter.next() {
            println!("{}", value);
        }
    }

    #[test]
    fn test_fib() {
        let mut fib = Fibonacci::new();
        for _ in 0..10 {
            println!("{}", fib.next().unwrap());
        }
    }

    #[test]
    fn test_fib2() {
        let fibs = Fibonacci::new().take(10).filter(|&x| x % 2 == 0);
        let even_fibs: Vec<u64> = fibs.collect();
        println!("{:?}", even_fibs);
    }
}
