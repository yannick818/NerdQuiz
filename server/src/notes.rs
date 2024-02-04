
use std::collections::HashMap;

use tokio::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::logic::note::Note;
use tracing::info;
use crate::websocket::notify_note;
use once_cell::sync::Lazy;


static NOTES: Lazy<RwLock<HashMap<String, String>>> = Lazy::new(|| RwLock::new(HashMap::new()));

pub async fn get_notes() -> impl IntoResponse {
    let notes = NOTES.read().await;

    Json(notes.clone())
}

pub async fn edit_note(Json(note): Json<Note>) -> impl IntoResponse {
    let mut notes = NOTES.write().await;
    let name = &note.player.name; 

    let old_note = notes.insert(name.clone(), note.note.clone());

    info!("{} old note: {:?}", name, old_note);
    info!("{} new note: {:?}", name, note.note);

    notify_note(format!("{} edited note", name));
    StatusCode::OK
}