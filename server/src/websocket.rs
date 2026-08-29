// For syncronizing server and client
// from https://github.com/tokio-rs/axum/blob/main/examples/websockets/src/main.rs#L79
use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse, http::StatusCode, Json
};
use tokio::sync::Mutex;
use once_cell::sync::Lazy;

use crate::prelude::*;

type SocketList = Lazy<Mutex<Vec<WebSocket>>>;

static TIMESTAMP_SOCKETS: SocketList = Lazy::new(|| Mutex::new(Vec::new()));
static SCORE_SOCKETS: SocketList = Lazy::new(|| Mutex::new(Vec::new()));
static VIEW_SOCKETS: SocketList = Lazy::new(|| Mutex::new(Vec::new()));
static NOTE_SOCKETS: SocketList = Lazy::new(|| Mutex::new(Vec::new()));
static INKOGNITO_SOCKETS: SocketList = Lazy::new(|| Mutex::new(Vec::new()));

static LAST_VIEW: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

pub async fn ws_handler_timestamps(ws: WebSocketUpgrade) -> impl IntoResponse {

    let handle = |socket| handle_socket(&TIMESTAMP_SOCKETS, socket);
    ws.on_upgrade(handle)
}

pub async fn ws_handler_score(ws: WebSocketUpgrade) -> impl IntoResponse {

    let handle = |socket| handle_socket(&SCORE_SOCKETS, socket);
    ws.on_upgrade(handle)
}

pub async fn ws_handler_view(ws: WebSocketUpgrade) -> impl IntoResponse {

    let handle = |socket| handle_socket(&VIEW_SOCKETS, socket);
    ws.on_upgrade(handle)
}

pub async fn ws_handler_note(ws: WebSocketUpgrade) -> impl IntoResponse {

    let handle = |socket| handle_socket(&NOTE_SOCKETS, socket);
    ws.on_upgrade(handle)
}

pub async fn ws_handler_inkognito(ws: WebSocketUpgrade) -> impl IntoResponse {

    let handle = |socket| handle_socket(&INKOGNITO_SOCKETS, socket);
    ws.on_upgrade(handle)
}

/// Actual websocket statemachine (one will be spawned per connection)
async fn handle_socket(sockets: &SocketList, socket: WebSocket) {
    sockets.lock().await.push(socket);
}

pub fn notify_score(message: String) {
    tokio::spawn(notify(&SCORE_SOCKETS, message));
}

pub fn notify_timestamp(message: String) {
    tokio::spawn(notify(&TIMESTAMP_SOCKETS, message));
}

pub async fn notify_view(message: String) -> impl IntoResponse {
    let mut last = LAST_VIEW.lock().await;
    *last = Some(message.clone());

    tokio::spawn(notify(&VIEW_SOCKETS, message));

    StatusCode::OK
}

pub fn notify_note(message: String) {
    tokio::spawn(notify(&NOTE_SOCKETS, message));
}

pub fn notify_inkognito(message: String) {
    tokio::spawn(notify(&INKOGNITO_SOCKETS, message));
}

pub async fn get_view() -> impl IntoResponse {
    let last = LAST_VIEW.lock().await;

    Json(last.clone())
}

async fn notify(sockets: &SocketList, message: String) {
    let mut sockets = sockets.lock().await;

    //alternative: use future::join_all 
    let mut to_remove = Vec::new();
    for (i, socket) in sockets.iter_mut().enumerate() {
        match socket.send(Message::Text(message.clone())).await {
            Ok(_) => {
                // info!("Sent message to client {}",i)
            },
            Err(e) => {
                error!("Client {} disconnected: {}",i,e);
                to_remove.push(i);
            }
        }
    }

    //reverse order to not mess up indices
    to_remove.into_iter().rev().for_each(|i| {
        sockets.remove(i);
    });
}
