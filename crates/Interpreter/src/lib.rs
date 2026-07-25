// 解释器模式

/// 解释器结构体，用于解析简单的中缀表达式
pub struct Interpreter<'a> {
    /// 存储输入字符串的字符迭代器
    it: std::str::Chars<'a>,
}
impl<'a> Interpreter<'a> {
    /// 创建一个新的解释器实例
    ///
    /// # 参数
    /// * `infix` - 需要解析的中缀表达式字符串（例如："1+2-3"）
    pub fn new(infix: &'a str) -> Self {
        Self { it: infix.chars() }
    }

    /// 获取输入字符串的下一个字符
    ///
    /// # 返回值
    /// 如果迭代器中还有字符则返回 `Some(char)`，否则返回 `None`
    fn next_char(&mut self) -> Option<char> {
        self.it.next()
    }

    /// 执行解释操作，将中缀表达式转换为后缀表达式（逆波兰表示法）
    ///
    /// # 参数
    /// * `out` - 用于存储转换后的后缀表达式的字符串缓冲区
    ///
    /// # 逻辑说明
    /// 1. 首先解析一个操作数（项）。
    /// 2. 循环读取后续的操作符（目前仅支持 '+' 或 '-'）。
    /// 3. 每读取到一个操作符，就再解析一个操作数，然后将操作符追加到输出缓冲区。
    ///
    /// # Panics
    /// 如果遇到不支持的操作符，会触发 panic。
    pub fn interpret(&mut self, out: &mut String) {
        self.term(out);
        while let Some(op) = self.next_char() {
            if op == '+' || op == '-' {
                self.term(out);
                out.push(op);
            } else {
                panic!("Unexpected symbol '{op}'");
            }
        }
    }

    /// 解析表达式中的一个项（通常是一个数字）并追加到输出缓冲区
    ///
    /// # 参数
    /// * `out` - 用于存储解析结果的字符串缓冲区
    ///
    /// # 逻辑说明
    /// 目前仅支持解析单个十进制数字字符（0-9）。
    ///
    /// # Panics
    /// - 如果遇到非数字字符，会触发 panic。
    /// - 如果字符串意外结束，会触发 panic。
    fn term(&mut self, out: &mut String) {
        match self.next_char() {
            Some(ch) if ch.is_digit(10) => out.push(ch),
            Some(ch) => panic!("Unexpected symbol '{ch}'"),
            None => panic!("Unexpected end of string"),
        }
    }
}

#[test]
fn test_interpreter() {
    let mut intr = Interpreter::new("2+3");
    let mut postfix = String::new();
    intr.interpret(&mut postfix);
    println!("{:?}", postfix);

    intr = Interpreter::new("1-2+3-4");
    postfix.clear();
    intr.interpret(&mut postfix);
    println!("{:?}", postfix);
}

macro_rules! norm {
    ($($element:expr),*) => {
        {
            let mut n = 0.0;
            $(
                n += ($element as f64)*($element as f64);
            )*
            n.sqrt()
        }
    };
}

#[test]
fn test_norm() {
    let x = -3f64;
    let y = 4f64;
    println!("{:?}", norm!(x));
    println!("{:?}", norm!(x, y));
    println!("{:?}", norm!(0, 0, 0));
    println!("{:?}", norm!(0.5, -0.5, 0.5, -0.5));
}
