use std::sync::Arc;

use axum::{response::IntoResponse, Json, extract::State};
use nq_logic::db_items::Game;
use crate::database::surreal_db::*;



pub async fn get_active_game(State(db): State<Arc<Database>>) -> impl IntoResponse {

    let game: Option<Game> = match db.get_games().await {
        Ok(mut games) => {

            games.sort();
            games.last().cloned()

        },
        Err(err) => {
            dbg!(err);
            None
        }
    };

    // dbg!(&game);
    Json(game)
}