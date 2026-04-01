// 工厂模式

// 日志记录器
trait Logger {
    fn log(&self, message: &str);
    // fn as_any() {}
}

struct ConsoleLogger;
impl Logger for ConsoleLogger {
    fn log(&self, message: &str) {
        println!("ConsoleLogger: {}", message);
    }
}

struct FileLogger;
impl Logger for FileLogger {
    fn log(&self, message: &str) {
        println!("FileLogger: {}", message);
    }
}

enum LoggerType {
    Console,
    File,
}

// 工厂函数，使用枚举返回适当的日志记录器
fn create_logger(logger_type: LoggerType) -> Box<dyn Logger> {
    match logger_type {
        LoggerType::Console => Box::new(ConsoleLogger),
        LoggerType::File => Box::new(FileLogger),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_console_logger() {
    //     let logger = create_logger(LoggerType::Console);
    //     assert!(logger.as_any().is::<ConsoleLogger>());
    // }

    // #[test]
    // fn test_file_logger() {
    //     let logger = create_logger(LoggerType::File);
    //     assert!(logger.as_any().is::<FileLogger>());
    // }
}
