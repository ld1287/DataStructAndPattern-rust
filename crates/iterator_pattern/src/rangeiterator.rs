/// 范围迭代器
pub struct RangeIterator {
    current: usize,
    end: usize,
}

impl RangeIterator {
    pub fn new(start: usize, end: usize) -> Self {
        RangeIterator {
            current: start,
            end,
        }
    }
}

impl Iterator for RangeIterator {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.end {
            let value = self.current;
            self.current += 1;
            Some(value)
        } else {
            None
        }
    }
}
impl std::fmt::Display for RangeIterator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        // let mut cur = self.current;
        for i in self.current..self.end {
            i.fmt(f)?;
            write!(f, " ")?;
        }
        writeln!(f, "]")
    }
}
