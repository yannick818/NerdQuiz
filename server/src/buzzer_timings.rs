use tokio::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::logic::timestamp::Timestamp;
use crate::websocket::notify_timestamp;
use once_cell::sync::Lazy;

static TIMESTAMPS: Lazy<RwLock<Vec<Timestamp>>> = Lazy::new(|| RwLock::new(Vec::new()));


pub async fn add_timestamp(Json(payload): Json<Timestamp>) ->  impl IntoResponse {
    println!("{payload:?}");

    let mut vec = TIMESTAMPS.write().await;

    vec.push(payload);
    let mut best_vec: Vec<Timestamp> = vec![];

    vec.sort();
    for ts in vec.iter() {
        match best_vec.iter().find(|best_ts| {ts.player == best_ts.player}) {
            Some(_) => (),
            None => best_vec.push(ts.clone())
        }
    }
    vec.clear();
    vec.append(&mut best_vec);
    vec.sort();

    //TODO only notify if something changed
    tokio::spawn(notify_timestamp("timestamp added"));
    StatusCode::OK
}

pub async fn del_timestamp(Json(timestamp): Json<Timestamp>) -> impl IntoResponse {
    let mut vec = TIMESTAMPS.write().await;

    if let Some(index) = vec.iter().position(|ts| ts == &timestamp) {
        vec.remove(index);
    }

    vec.sort();

    tokio::spawn(notify_timestamp("timestamp removed"));
    StatusCode::OK
}

pub async fn clear_timestamp() -> impl IntoResponse {
    let mut vec = TIMESTAMPS.write().await;
    vec.clear();

    tokio::spawn(notify_timestamp("timestamps cleared"));
    StatusCode::OK
}

pub async fn get_timestamps() -> impl IntoResponse {
    let vec = TIMESTAMPS.read().await;

    Json(vec.clone())
}

