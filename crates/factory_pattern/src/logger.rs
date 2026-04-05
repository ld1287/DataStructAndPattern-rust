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

#[test]
fn test_logger() {
    let log = create_logger(LoggerType::Console);
    log.log("message");
}
