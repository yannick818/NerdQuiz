// For syncronizing server and client
// from https://github.com/tokio-rs/axum/blob/main/examples/websockets/src/main.rs#L79
use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse
};
use tokio::sync::Mutex;
use std::collections::HashSet;
use once_cell::sync::Lazy;

static SOCKETS: Lazy<Mutex<Vec<WebSocket>>> = Lazy::new(|| Mutex::new(Vec::new()));

/// The handler for the HTTP request (this gets called when the HTTP GET lands at the start
/// of websocket negotiation). After this completes, the actual switching from HTTP to
/// websocket protocol will occur.
/// This is the last point where we can extract TCP/IP metadata such as IP address of the client
/// as well as things from HTTP headers such as user-agent of the browser etc.
pub async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {

    // finalize the upgrade process by returning upgrade callback.
    // we can customize the callback by sending additional info such as address.
    ws.on_upgrade(move |socket| handle_socket(socket))
}

/// Actual websocket statemachine (one will be spawned per connection)
async fn handle_socket(socket: WebSocket) {
    SOCKETS.lock().await.push(socket);
}

pub async fn notify(message: &str) {
    let mut sockets = SOCKETS.lock().await;

    let mut to_remove = HashSet::new();
    for (i, socket) in sockets.iter_mut().enumerate() {
        match socket.send(Message::Text(message.to_string())).await {
            Ok(_) => {},
            Err(e) => {
                println!("Error sending message: {}", e);
                to_remove.insert(i);
            }
        }
    }
    for i in to_remove {
        sockets.remove(i);
    }

}