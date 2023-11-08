use std::sync::Arc;

use axum::{response::IntoResponse, Json, extract::State, http::StatusCode};
use nq_logic::db_items::*;
use crate::prelude::*;
use crate::{database::surreal_db::*, websocket::notify_score};

type DbWrapper = State<Arc<Database>>;

async fn get_game(db: &Database) -> Option<ActiveGame> {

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
            error!("Get Game Error: {}",err);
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
                    error!("Get Scores Error: {}",err);
                    Json(vec![])
                }
            }
        }
        None => Json(vec![])
    }

}

pub async fn add_scores(State(db): DbWrapper, Json(scores): Json<Vec<NewScore>>) -> impl IntoResponse {

    for score in scores {
        match db.add_score(score).await {
            Ok(_) => (),
            Err(err) => {
                error!("Save Score Error: {}", err);
            }
        }
    }

    notify_score("new score added".to_string());

    StatusCode::OK
}

pub async fn del_score(State(db): DbWrapper, Json(score): Json<ActiveScore>) -> impl IntoResponse {

    match db.del_score(score).await {
        Ok(_) => (),
        Err(err) => {
            error!("Delete Score Error: {}", err);
        }
    }

    notify_score("score deleted".to_string());

    StatusCode::OK
}