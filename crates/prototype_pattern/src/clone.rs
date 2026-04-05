use std::fs::File;
// use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};

#[allow(unused)]
struct FileManager {
    file: Arc<Mutex<File>>, // 共享文件句柄
    data: String,
}

impl Clone for FileManager {
    fn clone(&self) -> Self {
        let file_clone = Arc::clone(&self.file);
        let data_clone = self.data.clone();
        FileManager {
            file: file_clone,
            data: data_clone,
        }
    }
}
