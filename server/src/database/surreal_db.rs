use crate::prelude::*;

use std::time::SystemTime;
use serde::{Deserialize, Serialize};
use surrealdb::engine::local::{RocksDb, Db, Mem};
use surrealdb::Surreal;
use surrealdb::sql::Thing;


//TODO use consts in queries
const TABLE_PLAYER: &str = "player";
const TABLE_GAME: &str = "game";
const TABLE_SCORE: &str = "score";

#[derive(Debug, Deserialize, Serialize)]
pub struct Player {
    name: String,
    // id: String
    // score: i32,
    // id: Thing
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Game {
    name: String,
    // date: SystemTime,
    players: Vec<Player>,
}

impl Game {
    pub fn new(name: String, players: Vec<Player>) -> Game {
        Game {
            name,
            // date: SystemTime::now(),
            players,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Score<'a> {
    game: &'a Game,
    player: &'a Player,
    score: i32,
}

impl<'a> Score<'a> {
    pub fn new(game: &'a Game, player: &'a Player, score: i32) -> Score<'a> {
        Score {
            game,
            player,
            score,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Record {
    id: Thing
}


pub struct Database {
    db: Surreal<Db>,
}

impl Database {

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
        let player: Vec<Record> = self.db.create(TABLE_PLAYER).content(Player {
            name}).await?;
        // dbg!(player);
        Ok(())
    }

    pub async fn get_players(&self) -> Result<Vec<Player>> {
        // let players: Vec<Record> = self.db.select(TABLE_PLAYER).await?;
        // dbg!(players);

        // let mut response = self.db.query("SELECT * FROM player").await?;
        // dbg!(&response);
        // let players = response.take(0)?;
        // dbg!(&players);

        let players: Vec<Player> = self.db.select(TABLE_PLAYER).await?;
        Ok(players)
    }


    async fn get_player_id(&self, player: &Player) -> Result<Thing> {
        let mut response = self.db
            .query("SELECT * FROM player WHERE name = $name")
            .bind(("name", &player.name))
            .await?;
        let record :Option<Record> = response.take(0)?;
        let record = record.ok_or(BackendError::DbError(format!("ID from player {} not found", player.name)))?;
        Ok(record.id)
    }


    pub async fn create_game(&self, game: &Game) -> Result<()> {

        let mut ids = vec![];
        for player in &game.players {
            let id = self.get_player_id(player).await?;
            ids.push(id);
        }

        let mut res = self.db
            .query("CREATE game SET name = $name, players = $players")
            .bind(("name", &game.name))
            .bind(("players", ids))
            .await?;

        dbg!(&res);
        let res :Option<Record> = res.take(0)?;

        Ok(())
    }

    pub async fn get_games(&self) -> Result<Vec<Game>> {
        //fetch must be named as the member not the table
        let mut res = self.db.query("SELECT * FROM game FETCH players").await?;
        dbg!(&res);
        let games: Vec<Game> = res.take(0)?;


        // let games: Vec<Game> = self.db.select(TABLE_GAME).await?;
        Ok(games)
    }

    pub async fn set_score(&self, score: Score<'_>) -> Result<()> {
        let score: Vec<Record> = self.db.create(TABLE_SCORE).content(score).await?;
        dbg!(score);
        Ok(())
    }

    pub async fn get_scores(&self, game: &Game) -> Result<Vec<Player>> {
        let scores: Vec<Record> = self.db.select(TABLE_SCORE).await?;
        dbg!(scores);
        todo!()
    }
}
