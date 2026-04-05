// 原型
fn fix<T, U>(f: impl Fn(&dyn Fn(T) -> U, T) -> U + Copy) -> impl Fn(T) -> U {
    move |n| f(&|x| fix(f)(x), n)
}

#[test]
fn test_fix() {
    let fact = |re: &dyn Fn(i32) -> i32, n| {
        if n == 0 { 1 } else { n * re(n - 1) }
    };
    let fact_rec = fix(fact);
    println!("{}", fact_rec(5))
}

#[allow(unused_imports)]
use std::rc::Rc;
// 使用策略模式
/// 递归策略：给定递归调用接口和输入，返回计算结果
trait Strategy<T, U> {
    fn apply(&self, rec: &dyn Fn(T) -> U, n: T) -> U;
}
/// 接受一个策略，返回一个递归函数
fn recursive<T, U, S>(s: S) -> impl Fn(T) -> U
where
    S: Strategy<T, U> + Copy, // 策略必须可复制，以便在递归中传递
{
    // 内部不动点组合子
    fn fix<T, U, S: Strategy<T, U> + Copy>(s: S) -> impl Fn(T) -> U {
        move |n| s.apply(&|x| fix(s)(x), n)
    }
    fix(s)
}
// // 处理非Copy
// fn recursive_shared<T, U, S>(s: Rc<S>) -> impl Fn(T) -> U
// where
//     S: Strategy<T, U> + ?Sized,
// {
//     fn fix<T, U>(s: Rc<dyn Strategy<T, U>>) -> impl Fn(T) -> U {
//         move |n| s.apply(&|x| fix(s.clone())(x), n)
//     }
//     fix(s)
// }

// 阶乘
#[derive(Copy, Clone)]
struct Factorial;
impl Strategy<i32, i32> for Factorial {
    fn apply(&self, rec: &dyn Fn(i32) -> i32, n: i32) -> i32 {
        if n == 0 { 1 } else { n * rec(n - 1) }
    }
}

// 斐波那契
#[derive(Copy, Clone)]
struct Fibonacci;
impl Strategy<i32, i32> for Fibonacci {
    fn apply(&self, rec: &dyn Fn(i32) -> i32, n: i32) -> i32 {
        if n <= 1 { n } else { rec(n - 1) + rec(n - 2) }
    }
}
#[test]
fn test() {
    let fact = recursive(Factorial);
    println!("{}", fact(5));

    let fib = recursive(Fibonacci);
    println!("{}", fib(10));
}
