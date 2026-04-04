// use flyweight_pattern::ButtonFactory;
use flyweight_pattern::bt_rw::Button;
use flyweight_pattern::bt_rw::ButtonFactory;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

// 异步享元模式

#[tokio::test]
async fn test() {
    let factory = Arc::new(Mutex::new(ButtonFactory::new()));
    let mut handles = vec![];

    for _ in 0..10 {
        let factory = factory.clone();
        let handle = tokio::spawn(async move {
            let fact = factory.lock().await;
            let button = fact.get_button("ref", "Arial");
            button.draw(10, 20);
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.await.unwrap();
    }
}
