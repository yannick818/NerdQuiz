use tokio::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::logic::timestamp::Timestamp;
use crate::websocket::notify_timestamp;
use once_cell::sync::Lazy;

static TIMESTAMPS: Lazy<RwLock<Vec<Timestamp>>> = Lazy::new(|| RwLock::new(Vec::new()));


pub async fn add_timestamp(Json(timestamp): Json<Timestamp>) ->  impl IntoResponse {

    let mut vec = TIMESTAMPS.write().await;

    let last_vec = vec.clone();

    vec.push(timestamp);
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

    //HACK you could use a Arc to create a new vec maybe

    let mut to_delete = Vec::new();
    for (index, ts) in vec.iter().enumerate() {
        if ts.player.name == name {
            to_delete.push(index);
        }
    }

    //reverse order to not mess up indices
    for index in to_delete.into_iter().rev() {
        vec.remove(index);
    }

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

