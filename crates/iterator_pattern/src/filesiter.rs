// 遍历目录
use std::fs;

#[allow(dead_code)]
fn list_files_in_directory(path: &str) -> std::io::Result<()> {
    let entries = fs::read_dir(path)?;
    for entry in entries {
        let entry = entry?;
        println!("{}", entry.path().display());
    }
    Ok(())
}

#[test]
fn test_dir() {
    if let Err(e) = list_files_in_directory(".") {
        eprintln!("错误哦:{}", e)
    }
}

// 当使用带有借用数据的迭代器时，确保借用数据的生命周期比迭代器长
#[allow(dead_code)]
fn filter_even_numbers(numbers: &[i32]) -> impl Iterator<Item = &i32> {
    numbers.iter().filter(|&&x| x % 2 == 0)
}
