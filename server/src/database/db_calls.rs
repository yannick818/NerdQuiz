use std::sync::Arc;

use axum::{response::IntoResponse, Json, extract::State, http::StatusCode};
use nq_logic::db_items::Game;
use crate::{database::surreal_db::*, websocket::notify_score};

type DbWrapper = State<Arc<Database>>;

async fn get_game(db: &Database) -> Option<Game> {

    match db.get_games().await {
        Ok(mut games) => {

            games.sort();
            let mut game = games.last().cloned();
            if let Some(game) = &mut game {
                game.players.sort();
            }
            game

        },
        Err(err) => {
            dbg!(err);
            None
        }
    }
}

pub async fn get_active_game(State(db): DbWrapper) -> impl IntoResponse {

    let game = get_game(&db).await;

    // dbg!(&game);
    Json(game)
}

pub async fn get_scores(State(db): DbWrapper) -> impl IntoResponse {

    match get_game(&db).await {
        Some(game) => {
            match db.get_scores(&game).await {
                Ok(scores) => Json(scores),
                Err(err) => {
                    dbg!(err);
                    Json(vec![])
                }
            }
        }
        None => Json(vec![])
    }

}

pub async fn add_score(State(db): DbWrapper) -> impl IntoResponse {

    notify_score("new score added".to_string());
    StatusCode::UNPROCESSABLE_ENTITY
}