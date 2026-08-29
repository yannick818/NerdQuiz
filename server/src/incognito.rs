use std::collections::HashMap;

use tokio::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::{db_items::{SavedGame, SavedPlayer}, logic::incognito::{Incognito, IncognitoData, GuestIncognito, VisibilityUpdate}};
use rand::seq::SliceRandom;
use once_cell::sync::Lazy;
use crate::{notes, prelude::*, websocket::notify_incognito};

// key None = the single admin-authored decoy entry
static ENTRIES: Lazy<RwLock<HashMap<Option<SavedPlayer>, IncognitoData>>> = Lazy::new(|| RwLock::new(HashMap::new()));

pub async fn reset_incognito(active_game: &SavedGame) {
    let mut entries = ENTRIES.write().await;
    entries.clear();

    for (number, player) in active_game.players.iter().enumerate() {
        entries.insert(Some(player.clone()), IncognitoData { text: "".to_string(), visible: false, number });
    }
    entries.insert(None, IncognitoData { text: "".to_string(), visible: false, number: active_game.players.len() });
}

pub async fn get_incognito() -> impl IntoResponse {
    let entries = ENTRIES.read().await.clone();
    let mut entries = entries.into_iter().collect::<Vec<_>>();
    entries.sort_by_key(|(_, data)| data.number);

    Json(entries)
}

pub async fn get_incognito_guest() -> impl IntoResponse {
    let entries = ENTRIES.read().await.clone();
    let mut entries: Vec<GuestIncognito> = entries.into_values()
        .filter(|data| data.visible)
        .map(|data| GuestIncognito { number: data.number, text: data.text })
        .collect();
    entries.sort_by_key(|entry| entry.number);

    Json(entries)
}

pub async fn edit_incognito(Json(incognito): Json<Incognito>) -> impl IntoResponse {
    if !notes::is_enabled().await {
        return StatusCode::FORBIDDEN;
    }

    let mut entries = ENTRIES.write().await;
    let player = incognito.player;
    let name = player.name.clone();

    match entries.get_mut(&Some(player)) {
        Some(entry) => entry.text = incognito.text,
        None => {
            error!("No incognito entry found for player {}", name);
            return StatusCode::NOT_FOUND;
        }
    }

    notify_incognito(format!("{} edited incognito text", name));
    StatusCode::OK
}

pub async fn edit_admin_incognito(text: String) -> impl IntoResponse {
    let mut entries = ENTRIES.write().await;

    match entries.get_mut(&None) {
        Some(entry) => entry.text = text,
        None => {
            error!("No admin incognito entry found");
            return StatusCode::NOT_FOUND;
        }
    }

    notify_incognito("Admin edited incognito text".to_string());
    StatusCode::OK
}

pub async fn set_visible(Json(update): Json<VisibilityUpdate>) -> impl IntoResponse {
    let mut entries = ENTRIES.write().await;

    match entries.get_mut(&update.author) {
        Some(entry) => entry.visible = update.visible,
        None => {
            error!("No incognito entry found for visibility update");
            return StatusCode::NOT_FOUND;
        }
    }

    notify_incognito("incognito visibility changed".to_string());
    StatusCode::OK
}

pub async fn shuffle() -> impl IntoResponse {
    let mut entries = ENTRIES.write().await;

    let mut numbers: Vec<usize> = entries.values().map(|data| data.number).collect();
    numbers.shuffle(&mut rand::thread_rng());

    for (data, number) in entries.values_mut().zip(numbers) {
        data.number = number;
    }

    notify_incognito("incognito numbers shuffled".to_string());
    StatusCode::OK
}

pub async fn clear_all() {
    let mut entries = ENTRIES.write().await;
    for data in entries.values_mut() {
        data.text = "".to_string();
        data.visible = false;
    }

    notify_incognito("incognito texts cleared".to_string());
}
