#![allow(dead_code)]
// 观察者模式
pub mod notification;
pub mod observer;

trait Observer {
    fn update(&self, state: &str);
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
    fn detach(&mut self, observer: Box<dyn Observer>) {
        self.observers
            .retain(|o| !std::ptr::eq(o.as_ref(), observer.as_ref()));
    }
    fn notify(&self) {
        for observer in &self.observers {
            observer.update(&self.state);
        }
    }
    fn set_state(&mut self, state: &str) {
        self.state = state.to_string();
        self.notify();
    }
}

struct ConcreteObserver {
    id: usize,
}

impl Observer for ConcreteObserver {
    fn update(&self, state: &str) {
        println!("Observer {}: State updated to {}", self.id, state);
    }
}

#[test]
fn test() {
    let mut subject = Subject::new();
    let observer1 = Box::new(ConcreteObserver { id: 1 });
    let observer2 = Box::new(ConcreteObserver { id: 2 });

    subject.attach(observer1);
    subject.attach(observer2);
    subject.set_state("State 1");
    subject.set_state("State 2");
}
