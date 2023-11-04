// For syncronizing server and client
// from https://github.com/tokio-rs/axum/blob/main/examples/websockets/src/main.rs#L79
use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse
};
use tokio::sync::Mutex;
use std::collections::HashSet;
use once_cell::sync::Lazy;

type SocketList = Lazy<Mutex<Vec<WebSocket>>>;

static TIMESTAMP_SOCKETS: SocketList = Lazy::new(|| Mutex::new(Vec::new()));
static SCORE_SOCKETS: SocketList = Lazy::new(|| Mutex::new(Vec::new()));

pub async fn ws_handler_timestamps(ws: WebSocketUpgrade) -> impl IntoResponse {

    let handle = |socket| handle_socket(&TIMESTAMP_SOCKETS, socket);
    ws.on_upgrade(handle)
}

pub async fn ws_handler_score(ws: WebSocketUpgrade) -> impl IntoResponse {

    let handle = |socket| handle_socket(&SCORE_SOCKETS, socket);
    ws.on_upgrade(handle)
}

/// Actual websocket statemachine (one will be spawned per connection)
async fn handle_socket(sockets: &SocketList, socket: WebSocket) {
    sockets.lock().await.push(socket);
}

pub async fn notify_score(message: &str) {
    notify(&SCORE_SOCKETS, message).await;
}

pub async fn notify_timestamp(message: &str) {
    notify(&TIMESTAMP_SOCKETS, message).await;
}

async fn notify(sockets: &SocketList, message: &str) {
    let mut sockets = sockets.lock().await;

    let mut to_remove = HashSet::new();
    for (i, socket) in sockets.iter_mut().enumerate() {
        match socket.send(Message::Text(message.to_string())).await {
            Ok(_) => {},
            Err(e) => {
                println!("Error sending message: {e:#?}");
                to_remove.insert(i);
            }
        }
    }
    for i in to_remove {
        sockets.remove(i);
    }
}
