// 日志系统

// 记录消息
trait LogStrategy {
    fn log(&self, message: &str);
}
// 终端日志
struct ConsoleLog;
impl LogStrategy for ConsoleLog {
    fn log(&self, message: &str) {
        println!("console log: {}", message);
    }
}
// 文件日志
struct FileLog {
    filename: String,
}

impl LogStrategy for FileLog {
    fn log(&self, message: &str) {
        use std::fs::OpenOptions;
        use std::io::Write;
        let mut file = OpenOptions::new()
            .append(true)
            .open(&self.filename)
            .expect("Unable to open file");
        writeln!(file, "File Log: {}", message).expect("Unable to write to file");
    }
}

// 管理记录消息的上下文结构体
struct Logger {
    strategy: Box<dyn LogStrategy>,
}

impl Logger {
    fn new(strategy: Box<dyn LogStrategy>) -> Self {
        Self { strategy }
    }
    fn set_strategy(&mut self, strategy: Box<dyn LogStrategy>) {
        self.strategy = strategy
    }
    fn log_message(&self, message: &str) {
        self.strategy.log(message);
    }
}
