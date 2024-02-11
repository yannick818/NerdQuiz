
use std::collections::HashMap;

use tokio::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::{db_items::{SavedGame, SavedPlayer}, logic::note::Note};
use tracing::info;
use crate::websocket::notify_note;
use once_cell::sync::Lazy;


static NOTES: Lazy<RwLock<HashMap<SavedPlayer, String>>> = Lazy::new(|| RwLock::new(HashMap::new()));
static IS_ENABLED: Lazy<RwLock<bool>> = Lazy::new(|| RwLock::new(true));

pub async fn get_notes() -> impl IntoResponse {
    let notes = NOTES.read().await.clone();
    // Transmitting the HashMap caused some key errors
    let mut notes = notes.into_iter().collect::<Vec<_>>();
    notes.sort_by(|a, b| a.0.cmp(&b.0));
    
    Json(notes)
}

pub async fn reset_notes(active_game: &SavedGame) {
    let mut notes = NOTES.write().await;
    notes.clear();

    for player in &active_game.players {
        notes.insert(player.clone(), "".to_string());
    }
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
    let player = note.player; 
    let name = player.name.clone();

    let old_note = notes.insert(player, note.note);

    info!("{} old note: {:?}", name, old_note);
    //info!("{} new note: {:?}", name, note.note);

    notify_note(format!("{} edited note", name));
    StatusCode::OK
}