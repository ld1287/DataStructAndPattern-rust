use std::sync::{Arc, Mutex};
use std::thread;

use crate::observer;

#[derive(Clone, Debug)]
enum Notification {
    Critical(String),
    Warning(String),
    Info(String),
}

trait Observer {
    fn update(&self, notification: Notification);
}

struct Subject {
    state: String,
    observers: Vec<Box<dyn Observer>>,
}

impl Subject {
    fn new() -> Self {
        Self {
            state: String::new(),
            observers: Vec::new(),
        }
    }
    fn attach(&mut self, observer: Box<dyn Observer>) {
        self.observers.push(observer)
    }
    fn notify(&self, notification: Notification) {
        for observer in &self.observers {
            observer.update(notification.clone());
        }
    }

    fn set_state(&mut self, state: &str) {
        self.state = state.to_string();
        let notification = match state {
            s if s.contains("Error") => Notification::Critical(state.to_string()),
            s if s.contains("Warning") => Notification::Warning(state.to_string()),
            _ => Notification::Info(state.to_string()),
        };
        self.notify(notification);
    }
}

struct ConcreteObserver {
    id: usize,
}

impl Observer for ConcreteObserver {
    fn update(&self, notification: Notification) {
        match notification {
            Notification::Critical(message) => {
                println!("Observer {}: Critical - {}", self.id, message)
            }
            Notification::Warning(message) => {
                println!("Observer {}: Warning - {}", self.id, message)
            }
            Notification::Info(message) => {
                println!("Observer {}: Info - {}", self.id, message)
            }
        }
    }
}

#[test]
fn test_notification() {
    let mut subject = Subject::new();
    let observer1 = Box::new(ConcreteObserver { id: 1 });
    let observer2 = Box::new(ConcreteObserver { id: 2 });

    subject.attach(observer1);
    subject.attach(observer2);

    subject.set_state("Critical Error in System");
    subject.set_state("Warning: Low Disk Space");
    subject.set_state("Info: System Started");
}
