use async_trait::async_trait;
use observer_pattern::observer;
use std::sync::{Arc, Mutex};
use tokio;

#[async_trait]
trait Observer {
    async fn update(&self, state: String) -> Result<(), String>;
}

struct Subject {
    state: String,
    obervers: Vec<Arc<Mutex<dyn Observer + Send>>>,
}

impl Subject {
    fn new() -> Self {
        Self {
            state: String::new(),
            obervers: Vec::new(),
        }
    }
    fn attach(&mut self, observer: Arc<Mutex<dyn Observer + Send>>) {
        self.obervers.push(observer);
    }
    async fn notify(&self) {
        for observer in &self.obervers {
            let observer = observer.lock().unwrap();
            // if let Err(e) = observer.update(self.state.clone()).await {
            //     eprintln!("Failed to update observer: {}", e);
            // }
            let _ = observer.update(self.state.clone()).await.map_err(|e| {
                eprintln!("Failed to update observer: {}", e);
            });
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
    async fn update(&self, state: String) -> Result<(), String> {
        println!("Observer {}: State updated to {}", self.id, state);
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let mut subject = Subject::new();
    let observer1 = Arc::new(Mutex::new(ConcreteObserver { id: 1 }));
    let observer2 = Arc::new(Mutex::new(ConcreteObserver { id: 2 }));

    subject.attach(observer1);
    subject.attach(observer2);

    subject.set_state("State 1").await;
    subject.set_state("State 2").await;
}
