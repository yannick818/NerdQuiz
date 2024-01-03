use tokio::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::logic::timestamp::Timestamp;
use crate::websocket::notify_timestamp;
use once_cell::sync::Lazy;

static TIMESTAMPS: Lazy<RwLock<Vec<Timestamp>>> = Lazy::new(|| RwLock::new(Vec::new()));


pub async fn add_timestamp(Json(mut timestamp): Json<Timestamp>) ->  impl IntoResponse {

    // override timestamp bc client timestamp is not reliable. The have delays up to 0.5s
    let now = chrono::Utc::now();
    timestamp.timestamp = now.format("%H:%M:%S:%3f").to_string();

    let mut vec = TIMESTAMPS.write().await;

    let last_vec = vec.clone();

    vec.push(timestamp);
    vec.sort();

    *vec = vec.iter().fold(Vec::new(), |mut acc, ts| {
        match acc.iter().find(|best_ts| {ts.player == best_ts.player}) {
            Some(_) => (),
            None => acc.push(ts.clone())
        }
        acc
    });

    vec.sort();

    if last_vec != vec.clone() {
        notify_timestamp("timestamp added".to_string());
    }

    StatusCode::OK
}

pub async fn del_timestamp(Json(timestamp): Json<Timestamp>) -> impl IntoResponse {
    let mut vec = TIMESTAMPS.write().await;

    if let Some(index) = vec.iter().position(|ts| ts == &timestamp) {
        vec.remove(index);
    }

    vec.sort();

    notify_timestamp("timestamp removed".to_string());
    StatusCode::OK
}

pub async fn del_timestamp_player(name: String) -> impl IntoResponse {
    let mut vec = TIMESTAMPS.write().await;

    *vec = vec.iter()
    .filter(|ts| ts.player.name != name)
    .cloned()
    .collect();

    vec.sort();

    notify_timestamp("player removed timestamp".to_string());
    StatusCode::OK
}

pub async fn clear_timestamp() -> impl IntoResponse {
    let mut vec = TIMESTAMPS.write().await;
    vec.clear();

    notify_timestamp("timestamps cleared".to_string());
    StatusCode::OK
}

pub async fn get_timestamps() -> impl IntoResponse {
    let vec = TIMESTAMPS.read().await;

    Json(vec.clone())
}

