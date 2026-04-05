use async_trait::async_trait;
use std::boxed::Box;

#[async_trait]
trait RemoteClient {
    async fn connect(&self) -> Result<(), &'static str>;
}

struct HTTPClient;
#[async_trait]
impl RemoteClient for HTTPClient {
    async fn connect(&self) -> Result<(), &'static str> {
        println!("Connecting to HTTP service...");
        Ok(())
    }
}

struct WebSocketClient;
#[async_trait]
impl RemoteClient for WebSocketClient {
    async fn connect(&self) -> Result<(), &'static str> {
        println!("Connecting to websocket service...");
        Ok(())
    }
}

enum ClientType {
    HTTP,
    WebSocket,
}

// 返回类型明确指定 Send + 'static，避免后续使用问题
// async fn create_client(client_type: ClientType) -> Box<dyn RemoteClient> {
//     match client_type {
//         ClientType::HTTP => Box::new(HTTPClient),
//         ClientType::WebSocket => Box::new(WebSocketClient),
//     }
// }

// async fn main() {
//     let client = create_client(ClientType::WebSocket);
//     let a = client.await.connect();
// }
