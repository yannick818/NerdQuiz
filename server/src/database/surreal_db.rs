use crate::prelude::*;

use std::time::SystemTime;
use serde::{Deserialize, Serialize};
use surrealdb::engine::local::{RocksDb, Db, Mem};
use surrealdb::Surreal;


//TODO String to slice

const TABLE_PLAYER: &str = "player";
const TABLE_GAME: &str = "game";
const TABLE_SCORE: &str = "score";

#[derive(Debug, Deserialize, Serialize)]
struct Player {
    name: String,
    score: i32,
}

#[derive(Debug, Deserialize, Serialize)]
struct Game {
    name: String,
    date: SystemTime,
    players: Vec<Player>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Score {
    game: Game,
    player: Player,
    score: i32,
}

impl Score {
    fn new(game: Game, player: Player, score: i32) -> Score {
        Score {
            game,
            player,
            score,
        }
    }
}


pub struct Database {
    db: Surreal<Db>,
}

impl Database {
    // pub async fn new() -> Database {
    //     Database {
    //         db: Surreal::new::<Mem>(()).await?
    //     }
    // }

    pub async fn new(path: &str) -> Result<Database> {
        let db = Database {
            // db: Surreal::new::<RocksDb>(path).await?
            db: Surreal::new::<Mem>(()).await?
        };
        db.db.use_ns("nq_ns").use_db("nq_db").await?;
        Ok(db)
    }

    pub async fn add_player(&self, name: String) -> Result<()> {
        // TODO check if player already exists
        let _: Vec<Player> = self.db.create(TABLE_PLAYER).content(Player {
            name,
            score:0 }).await?;
        Ok(())
    }

    pub async fn get_players(&self) -> Result<Vec<Player>> {
        let players: Vec<Player> = self.db.select(TABLE_PLAYER).await?;
        Ok(players)
    }

    pub async fn create_game(&self, name: String, players: Vec<Player>) -> Result<()> {
        let _: Vec<Game> = self.db.create(TABLE_GAME).content(Game {
            name,
            date: SystemTime::now(),
            players,
        }).await?;
        Ok(())
    }

    pub async fn get_games(&self) -> Result<Vec<Game>> {
        let games: Vec<Game> = self.db.select(TABLE_GAME).await?;
        Ok(games)
    }

    pub async fn set_score(&self, score: Score) -> Result<()> {
        let _: Vec<Score> = self.db.create(TABLE_SCORE).content(score).await?;
        Ok(())
    }

    pub async fn get_scores(&self, game: &Game) -> Result<Vec<Player>> {
        todo!()
    }
}
