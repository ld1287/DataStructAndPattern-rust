// 函数式迭代器
// 自定义迭代器与标准库迭代器
// 斐波那契函数迭代器实现
pub struct Fibonacci {
    current: u64,
    next: u64,
}

impl Fibonacci {
    pub fn new() -> Self {
        Fibonacci {
            current: 0,
            next: 1,
        }
    }
}
impl Default for Fibonacci {
    fn default() -> Self {
        Fibonacci::new()
    }
}
impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<Self::Item> {
        let new_value = self.current;
        self.current = self.next;
        // self.next = new_value + self.next;
        self.next += new_value;
        Some(new_value)
    }
}
