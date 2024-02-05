
use std::collections::HashMap;

use tokio::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::logic::note::Note;
use tracing::info;
use crate::websocket::notify_note;
use once_cell::sync::Lazy;


static NOTES: Lazy<RwLock<HashMap<String, String>>> = Lazy::new(|| RwLock::new(HashMap::new()));
static IS_ENABLED: Lazy<RwLock<bool>> = Lazy::new(|| RwLock::new(true));

pub async fn get_notes() -> impl IntoResponse {
    let notes = NOTES.read().await;

    Json(notes.clone())
}

pub async fn set_enable(Json(enable): Json<bool>) -> impl IntoResponse {
    let mut is_enabled = IS_ENABLED.write().await;
    *is_enabled = enable;

    notify_note(format!("Notes are now {}", if enable { "enabled" } else { "disabled" }));
    StatusCode::OK
}

pub async fn edit_note(Json(note): Json<Note>) -> impl IntoResponse {
    let is_enabled = IS_ENABLED.read().await;
    if !*is_enabled {
        return StatusCode::FORBIDDEN;
    }

    let mut notes = NOTES.write().await;
    let name = &note.player.name; 

    let old_note = notes.insert(name.clone(), note.note.clone());

    info!("{} old note: {:?}", name, old_note);
    //info!("{} new note: {:?}", name, note.note);

    notify_note(format!("{} edited note", name));
    StatusCode::OK
}