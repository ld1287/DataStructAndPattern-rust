use async_trait::async_trait;
use observer_pattern::observer;
use std::sync::{Arc, Mutex};
use tokio;
use tokio::sync::Mutex as AsyncMutex;

#[async_trait]
pub trait Observer {
    async fn update(&self, state: String);
}

struct Subject {
    state: String,
    observers: Vec<Arc<dyn Observer + Send + Sync>>,
}

impl Subject {
    fn new() -> Self {
        Self {
            state: String::new(),
            observers: Vec::new(),
        }
    }
    fn attach(&mut self, observer: Arc<dyn Observer + Send + Sync>) {
        self.observers.push(observer);
    }

    async fn notify(&self) {
        let state = self.state.clone();
        for observer in &self.observers {
            observer.update(state.clone()).await;
        }
    }
    async fn set_state(&mut self, state: &str) {
        self.state = state.to_string();
        self.notify().await;
    }
}

struct ConcreteObserver {
    id: usize,
}

#[async_trait]
impl Observer for ConcreteObserver {
    async fn update(&self, state: String) {
        println!("Observer {}: State updated to {}", self.id, state);
    }
}

#[tokio::main]
async fn main() {
    let mut subject = Subject::new();
    let observer1 = Arc::new(ConcreteObserver { id: 1 });
    let observer2 = Arc::new(ConcreteObserver { id: 2 });
    subject.attach(observer1);
    subject.attach(observer2);

    subject.set_state("State 1").await;
    subject.set_state("State 2").await;
}
