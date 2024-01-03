use std::sync::Arc;

use axum::{response::IntoResponse, Json, extract::State, http::StatusCode};
use nq_logic::db_items::*;
use nq_logic::logic::api_links::GameSetup;
use crate::prelude::*;
use crate::{database::surreal_db::*, websocket::notify_score};

type DbWrapper = State<Arc<Database>>;

async fn get_game(db: &Database) -> Option<ActiveGame> {

    match db.get_games().await {
        Ok(games) => {

            if games.is_empty() {
                error!("No Games");
                return None;
            }

            let games: Vec<ActiveGame> = games.into_iter()
            .filter(|game| game.active)
            .collect();

            if games.is_empty() {
                info!("No active game");
                return None;
            }

            if games.len() > 1 {
                error!("More than one active game {:#?}", games);
                return None;
            }

            let mut game = games.into_iter().next().unwrap();
            game.players.sort();

            Some(game)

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

pub async fn set_active_game(State(db): DbWrapper, Json(game): Json<ActiveGame>) -> impl IntoResponse {

    match db.set_active_game(game).await {
        Ok(_) => notify_score("active game changed".to_string()),
        Err(err) => {
            error!("Set Game Error: {}",err);
        }
    }
    StatusCode::OK
}

pub async fn change_game(State(db): DbWrapper, Json(game): Json<ActiveGame>) -> impl IntoResponse {

    match db.change_game(game).await {
        Ok(_) => notify_score("game changed".to_string()),
        Err(err) => {
            error!("Set Game Error: {}",err);
        }
    }
    StatusCode::OK
}

pub async fn change_player(State(db): DbWrapper, Json(player): Json<ActivePlayer>) -> impl IntoResponse {

    match db.change_player(player).await {
        Ok(_) => notify_score("player changed".to_string()),
        Err(err) => {
            error!("Set Player Error: {}",err);
        }
    }
    StatusCode::OK
}

async fn get_setup(db: &Database) -> Result<GameSetup> {
    let games = db.get_games().await?;
    let players = db.get_players().await?;
    let active_game = get_game(db).await;

    let sounds = std::fs::read_dir("dist/audio")?
    .filter_map(|entry| {
        let file_name = entry.ok()?.file_name().into_string().ok()?;
        Some(file_name)
    }).collect();

    let avatars = std::fs::read_dir("dist/images/avatar")?
    .filter_map(|entry| {
        let file_name = entry.ok()?.file_name().into_string().ok()?;
        Some(file_name)
    }).collect();

    Ok(GameSetup { games, active_game, players, sounds, avatars})
}

pub async fn get_game_setup(State(db): DbWrapper) -> impl IntoResponse {

    match get_setup(&db).await {
        Ok(setup) => Ok(Json(setup)),
        Err(err) => {
            error!("Get Setup Error: {}",err);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn new_player(State(db): DbWrapper) -> impl IntoResponse {
    let new_player = NewPlayer::new("New Player", "#000000", "no sound", "no avatar", 420);
    match db.add_player(new_player).await {
        Ok(_) => notify_score("new player added".to_string()),
        Err(err) => {
            error!("New Player Error: {}",err);
        }
    }
    StatusCode::OK
}

pub async fn new_game(State(db): DbWrapper) -> impl IntoResponse {
    let new_game = NewGame::new("New Game".to_owned(), vec![]);
    match db.create_game(&new_game).await {
        Ok(_) => notify_score("new game added".to_string()),
        Err(err) => {
            error!("New Game Error: {}",err);
        }
    }
    StatusCode::OK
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

