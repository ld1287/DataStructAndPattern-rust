use std::sync::{Arc, Mutex};
use std::thread::{self, Thread};

struct SharedResource {
    data: Arc<Mutex<String>>,
}

impl Clone for SharedResource {
    fn clone(&self) -> Self {
        SharedResource {
            data: Arc::clone(&self.data),
        }
    }
}

#[test]
fn test_shared() {
    let original = SharedResource {
        data: Arc::new(Mutex::new("Initial data".to_string())),
    };

    let clone_1 = original.clone();
    let clone_2 = original.clone();

    let handle_1 = thread::spawn(move || {
        let mut data = clone_1.data.lock().unwrap();
        *data = "Data modified by thread 1".to_string()
    });

    let handle_2 = thread::spawn(move || {
        let mut data = clone_2.data.lock().unwrap();
        *data = "Data modified by thread 2".to_string()
    });

    handle_1.join().unwrap();
    handle_2.join().unwrap();

    let final_data = original.data.lock().unwrap();
    println!("Final data: {}", *final_data);
}
