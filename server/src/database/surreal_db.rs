use crate::{prelude::*, dbgfmt};
use nq_logic::db_items::*;
use serde::Deserialize;
use surrealdb::engine::local::*;
use surrealdb::Surreal;
use surrealdb::sql::Thing;
use rand::prelude::*;

//TODO cyclic backup
//TODO schemafull tables
//TODO use check insted of Record

#[derive(Debug, Deserialize)]
struct Record {
    id: Thing
}

pub struct Database {
    db: Surreal<Db>,
}

async fn test_db(db: &Database) -> Result<()> {

    let sound = "/audio/bicycle-horn.mp3";

    db.add_player(Player::new("Dani", "#1E90FF", sound,1)).await?; //blue
    db.add_player(Player::new("Mark", "#FF0000", sound,2)).await?; //red
    db.add_player(Player::new("Donnie", "#FFA500", sound,3)).await?; //orange
    db.add_player(Player::new("Lelleck", "#32CD32", sound,4)).await?; //green
    db.add_player(Player::new("Tobi", "#181818", sound,5)).await?; //black
    db.add_player(Player::new("Manu", "#FFB6C1", sound,6)).await?; //pink

    let players = db.get_players().await?;
    // let game = Game::new("Test Game".to_string(), players.clone());
    // db.create_game(&game).await?;
    let game2 = Game::new("Latest Game".to_string(), players);
    db.create_game(&game2).await?;

    for game in db.get_games().await? {
        dbg!(game);
    }

    let mut rng = rand::thread_rng();
    let game = db.get_games().await?.first().unwrap().clone();

    for _ in 0..10 {
        let players = &game.players;
        let player = &players[rand::random::<usize>() % players.len()];
        let points = rng.gen_range(-1..=5) *100;
        let score = Score::new(game.clone(), player.clone(), points, "Notiz".to_string());
        db.add_score(score).await?;
    }
    // let player = game.players.first().unwrap();
    // let score = Score::new(game.clone(), player.clone(), 100, "Notiz".to_string());
    // db.add_score(score).await?;

    // let scores = db.get_scores(&game2).await?;
    // dbg!(scores);

    Ok(())

}


impl Database {

    pub async fn new(_path: &str) -> Result<Database> {
        let db = Database {
            // db: Surreal::new::<RocksDb>(path).await?
            db: Surreal::new::<Mem>(()).await?
        };
        db.db.use_ns("nq_ns").use_db("nq_db").await?;
        match test_db(&db).await {
            Ok(_) => (),
            Err(err) => {
                dbgfmt!("DB init error: {}", err);
            }
        };
        Ok(db)
    }

    pub async fn add_player(&self, player: NewPlayer) -> Result<()> {
        // TODO check if player already exists
        let _: Vec<Record> = self.db
            .create("player")
            .content(player)
            .await?;
        // dbg!(record);
        Ok(())
    }

    pub async fn get_players(&self) -> Result<Vec<ActivePlayer>> {
        let players: Vec<Player<Thing>> = self.db.select("player").await?;
        let players = players
            .into_iter().map(|player| {
                let id = player.id.to_string();
                player.set_id(id)
            }).collect();

        Ok(players)
    }

    async fn get_player_id(&self, player: &NewPlayer) -> Result<Thing> {
        let mut response = self.db
            .query("SELECT * FROM player WHERE name = $name")
            .bind(("name", &player.name))
            .await?;
        let record :Option<Record> = response.take(0)?;
        let record = record.ok_or(BackendError::DbError(format!("ID from player {} not found", player.name)))?;
        Ok(record.id)
    }

    pub async fn create_game(&self, game: &NewGame) -> Result<()> {

        let ids: Vec<String> = game.players.iter().map(|player| {
            player.id.clone()
        }).collect::<Vec<String>>();

        self.db
            .query("CREATE game SET name = $name, players = $players, date = time::now()")
            .bind(("name", &game.name))
            .bind(("players", ids))
            .await?
            .check()?;

        Ok(())
    }

    pub async fn get_games(&self) -> Result<Vec<ActiveGame>> {
        //fetch must be named as the member not the table
        dbg!("get_games");
        let mut res = self.db.query("SELECT * FROM game FETCH players").await?;
        // dbg!(&res);
        Ok(res.take(0)?)
    }

    async fn get_game_id(&self, game: &NewGame) -> Result<Thing> {
        let mut response = self.db
            .query("SELECT * FROM game WHERE name = $name")
            .bind(("name", &game.name))
            .await?;
        let record :Option<Record> = response.take(0)?;
        let record = record.ok_or(BackendError::DbError(format!("ID from game {} not found", game.name)))?;
        Ok(record.id)
    }

    pub async fn add_score(&self, score: NewScore) -> Result<()> {

        let sql = "CREATE score SET \
                        points = $points, \
                        player = $player, \
                        game = $game, \
                        time = time::now(), \
                        note = $note;";
        let mut response = self.db
            .query(sql)
            .bind(("player", score.player.id))
            .bind(("game", score.game.id))
            .bind(("points", score.points))
            .bind(("note", score.note))
            .await?;

        let record: Option<Record> = response.take(0)?;
        let _ = record.ok_or(BackendError::DbError(
            format!("Could not create score for player {} in game {}", 
            score.player.name, 
            score.game.name)))?;
        Ok(())
    }

    pub async fn get_scores(&self, game: &ActiveGame) -> Result<Vec<ActiveScore>> {
        let sql = "SELECT * FROM score WHERE game.name = $game FETCH game, player, game.players";
        let mut response = self.db
            .query(sql)
            .bind(("game", &game.name))
            .await?;

        // dbg!(&response);
        Ok(response.take(0)?)
    }

}
