// 场景: 需要分页浏览大量记录

pub struct Paginator<'a> {
    data: &'a [i32],     // 存储数据的引用
    page_size: usize,    // 页面大小
    current_page: usize, // 当页索引
}
impl<'a> Paginator<'a> {
    pub fn new(data: &'a [i32], page_size: usize) -> Self {
        Paginator {
            data,
            page_size,
            current_page: 0,
        }
    }
}

impl<'a> Iterator for Paginator<'a> {
    type Item = &'a [i32];
    fn next(&mut self) -> Option<Self::Item> {
        let start = self.current_page * self.page_size;
        if start >= self.data.len() {
            None
        } else {
            let end = (start + self.page_size).min(self.data.len());
            self.current_page += 1;
            Some(&self.data[start..end])
        }
    }
}

#[test]
fn test_pag() {
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let paginator = Paginator::new(&data, 3);
    for page in paginator {
        println!("{:?}", page);
    }
}
