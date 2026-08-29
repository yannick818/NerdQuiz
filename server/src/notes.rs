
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
//         notes.insert(player.clone(), "
// 1 One punch man
// 2 One piece
// 3 Demon slayer
// 4 Dragon ball
// 5 Doraemon
// 6 Rayman 1/2
// 7 Mein Nachbar totoro
// 8 Prinzessin mononoke
// 9 Chihiros Reise ins Zauberland
// 10 Pokemon
// 11 Digimon
// 12 Detective conan
// 13 Highschool dxd
// 14 death note
// 15 perfect blue
// 16 attack on titan
// 17 berserk
// 18 full Alchemist Brother Hood
// 19 ghost in the Shell
// 20 akira
// 21 frieren
// 22 shinchan
// 24 Naruto
// 25 boruto
// 26 Robin Hood
// 27 zoro
// 28 millenium actress
// 29 tokio godfathers
// 30 paprika".to_string());
//    }
}

pub async fn set_enable(Json(enable): Json<bool>) -> impl IntoResponse {
    let mut is_enabled = IS_ENABLED.write().await;
    *is_enabled = enable;

    notify_note(format!("Notes are now {}", if enable { "enabled" } else { "disabled" }));
    StatusCode::OK
}

// shared with incognito.rs so both features are gated by the same toggle
pub async fn is_enabled() -> bool {
    *IS_ENABLED.read().await
}

pub async fn clear_all() {
    let mut notes = NOTES.write().await;
    for value in notes.values_mut() {
        *value = "".to_string();
    }

    notify_note("Notes cleared".to_string());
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