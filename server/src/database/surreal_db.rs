use crate::prelude::*;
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
    let game: Game = Game::new("Test Game".to_string(), players.clone());
    db.create_game(&game).await?;
    let game2: Game = Game::new("Latest Game".to_string(), players);
    db.create_game(&game2).await?;

    for game in db.get_games().await? {
        dbg!(game);
    }

    let mut rng = rand::thread_rng();

    for _ in 0..10 {
        let game = &game2;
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
                eprintln!("DB init error: {err}");
            }
        };
        Ok(db)
    }

    pub async fn add_player(&self, player: Player<NoId>) -> Result<()> {
        // TODO check if player already exists
        let _: Vec<Record> = self.db
            .create("player")
            .content(player)
            .await?;
        // dbg!(record);
        Ok(())
    }

    pub async fn get_players(&self) -> Result<Vec<Player<Id>>> {
        let players: Vec<Player<Thing>> = self.db.select("player").await?;
        let players = players
            .into_iter().map(|player| {
                let id = player.id.to_string();
                player.set_id(id)
            }).collect();

        Ok(players)
    }

    async fn get_player_id(&self, player: &Player<NoId>) -> Result<Thing> {
        let mut response = self.db
            .query("SELECT * FROM player WHERE name = $name")
            .bind(("name", &player.name))
            .await?;
        let record :Option<Record> = response.take(0)?;
        let record = record.ok_or(BackendError::DbError(format!("ID from player {} not found", player.name)))?;
        Ok(record.id)
    }

    pub async fn create_game(&self, game: &Game) -> Result<()> {

        let mut ids: Vec<Thing> = vec![];
        for player in &game.players {
            // let id = self.get_player_id(player).await?;
            // ids.push(id);
        }

        let mut res = self.db
            .query("CREATE game SET name = $name, players = $players, date = time::now()")
            .bind(("name", &game.name))
            .bind(("players", ids))
            .await?;

        // dbg!(&res);
        let res :Option<Record> = res.take(0)?;
        // dbg!(res);
        let _ = res.ok_or(BackendError::DbError(format!("Could not create game {}", game.name)))?;

        Ok(())
    }

    pub async fn get_games(&self) -> Result<Vec<Game>> {
        //fetch must be named as the member not the table
        let mut res = self.db.query("SELECT * FROM game FETCH players").await?;
        // dbg!(&res);
        let games: Vec<Game> = res.take(0)?;
        Ok(games)
    }

    async fn get_game_id(&self, game: &Game) -> Result<Thing> {
        let mut response = self.db
            .query("SELECT * FROM game WHERE name = $name")
            .bind(("name", &game.name))
            .await?;
        let record :Option<Record> = response.take(0)?;
        let record = record.ok_or(BackendError::DbError(format!("ID from game {} not found", game.name)))?;
        Ok(record.id)
    }

    pub async fn add_score(&self, score: Score) -> Result<()> {
        let game_id = self.get_game_id(&score.game).await?;
        // let player_id = self.get_player_id(&score.player).await?;
        // let player_id = todo!(); 

        let sql = "CREATE score SET \
                        points = $points, \
                        player = $player, \
                        game = $game, \
                        time = time::now(), \
                        note = $note;";
        let mut response = self.db
            .query(sql)
            .bind(("player", score.player.id))
            .bind(("game", game_id))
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

    pub async fn get_scores(&self, game: &Game) -> Result<Vec<Score>> {
        let sql = "SELECT * FROM score WHERE game.name = $game FETCH game, player, game.players";
        let mut response = self.db
            .query(sql)
            .bind(("game", &game.name))
            .await?;

        // dbg!(&response);
        let scores: Vec<Score> = response.take(0)?;
        // dbg!(&scores);
        Ok(scores)
    }

}
