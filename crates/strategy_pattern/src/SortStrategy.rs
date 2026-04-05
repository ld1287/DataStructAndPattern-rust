// 策略模式

pub trait SortStrategy {
    fn sort(&self, data: &mut [i32]);
}

// 冒泡排序
pub struct BubbleSort;
impl SortStrategy for BubbleSort {
    fn sort(&self, data: &mut [i32]) {
        let len = data.len();
        for i in 0..len {
            for j in 0..len - 1 - i {
                if data[j] > data[j + 1] {
                    data.swap(j, j + 1);
                }
            }
        }
    }
}

// 快速排序
pub struct QuickSort;
impl SortStrategy for QuickSort {
    fn sort(&self, data: &mut [i32]) {
        if data.len() <= 1 {
            return;
        }
        let pivot_index = data.len() / 2;
        let pivot = data[pivot_index];
        let (left, right): (Vec<i32>, Vec<i32>) = data.iter().cloned().partition(|&x| x < pivot);
        let mut sorted_left = left;
        let mut sorted_right = right;
        self.sort(&mut sorted_left);
        self.sort(&mut sorted_right);
        data.copy_from_slice(&[sorted_left, vec![pivot], sorted_right].concat());
    }
}

// 管理排序的上下文结构体
pub struct Context {
    strategy: Box<dyn SortStrategy>,
}
impl Context {
    pub fn new(strategy: Box<dyn SortStrategy>) -> Self {
        Self { strategy }
    }
    pub fn set_strategy(&mut self, strategy: Box<dyn SortStrategy>) {
        self.strategy = strategy
    }
    pub fn sort_data(&self, data: &mut [i32]) {
        self.strategy.sort(data);
    }
}

#[allow(unused)]
enum SortAlgorithm {
    BubbleSort,
    QuickSort,
}

#[allow(unused)]
impl SortAlgorithm {
    fn sort(&self, data: &mut [i32]) {
        match self {
            SortAlgorithm::BubbleSort => {
                let mut sorted = data.to_vec();
                let len = sorted.len();
                for i in 0..len {
                    for j in 0..len - 1 - i {
                        if sorted[j] > sorted[j + 1] {
                            sorted.swap(j, j + 1);
                        }
                    }
                }
                data.copy_from_slice(&sorted);
            }
            SortAlgorithm::QuickSort => {
                if data.len() <= 1 {
                    return;
                }
                let pivot_index = data.len() / 2;
                let pivot = data[pivot_index];
                let (left, right): (Vec<i32>, Vec<i32>) =
                    data.iter().cloned().partition(|&x| x < pivot);
                let mut sorted_left = left;
                let mut sorted_right = right;
                self.sort(&mut sorted_left);
                self.sort(&mut sorted_right);
                data.copy_from_slice(&[sorted_left, vec![pivot], sorted_right].concat());
            }
        }
    }
}
