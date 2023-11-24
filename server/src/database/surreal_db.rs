use crate::prelude::*;
use nq_logic::db_items::*;
use surrealdb::engine::local::*;
use surrealdb::Surreal;
use surrealdb::sql::{thing, Thing};
use rand::prelude::*;

//TODO cyclic backup, trigger on change
//TODO schemafull tables
//TODO DB UI (web)

/* SurrealDB Notes
FETCH must be named after field not table
 */

pub struct Database {
    db: Surreal<Db>,
}

async fn test_db(db: &Database) -> Result<()> {

    let sound = "/audio/bicycle-horn.mp3";

    db.add_player(Player::new("Dani", "#1E90FF", sound,1)).await?; //blue
    db.add_player(Player::new("Mark", "#FF0000", sound,2)).await?; //red
    db.add_player(Player::new("Donnie", "#FFA500", sound,3)).await?; //orange
    db.add_player(Player::new("Lelleck", "#32CD32", sound,4)).await?; //green
    //TODO change color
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
                error!("DB init error: {}", err);
            }
        };
        Ok(db)
    }

    pub async fn add_player(&self, player: NewPlayer) -> Result<()> {

        self.db.query("CREATE player SET name = $name, color = $color, sound = $sound, order = $order")
            .bind(("name", &player.name))
            .bind(("color", &player.color))
            .bind(("sound", &player.sound))
            .bind(("order", &player.order))
            .await?
            .check()?;

        Ok(())
    }

    pub async fn get_players(&self) -> Result<Vec<ActivePlayer>> {
        let players: Vec<Player<Thing>> = self.db.select("player").await?;
        let players = players
            .into_iter().map(|player| {
                player.convert_id()
            }).collect();

        Ok(players)
    }

    pub async fn create_game(&self, game: &NewGame) -> Result<()> {

        let mut ids = vec![];
        for player in &game.players {
            ids.push(thing(&player.id)?);
        }

        self.db
            .query("CREATE game SET name = $name, players = $players, date = time::now()")
            .bind(("name", &game.name))
            .bind(("players", ids))
            .await?
            .check()?;

        Ok(())
    }

    pub async fn get_games(&self) -> Result<Vec<ActiveGame>> {
        let mut res = self.db.query("SELECT * FROM game FETCH players").await?;
        // dbg!(&res);
        let games: Vec<Game<Thing, Thing>> = res.take(0)?;

        let games = games.into_iter().map(|game| {
            game.convert_id()
        }).collect();

        Ok(games)
    }

    pub async fn add_score(&self, score: NewScore) -> Result<()> {

        let sql = "CREATE score SET \
                        points = $points, \
                        player = $player, \
                        game = $game, \
                        time = time::now(), \
                        note = $note;";
        let _ = self.db
            .query(sql)
            .bind(("player", thing(&score.player.id)?))
            .bind(("game", thing(&score.game.id)?))
            .bind(("points", score.points))
            .bind(("note", score.note))
            .await?
            .check()?;

        Ok(())
    }

    pub async fn get_scores(&self, game: &ActiveGame) -> Result<Vec<ActiveScore>> {
        let sql = "SELECT * FROM score WHERE game.name = $game FETCH game, player, game.players";
        let mut response = self.db
            .query(sql)
            .bind(("game", &game.name))
            .await?;

        // dbg!(&response);
        let scores: Vec<Score<Thing, Thing>> = response.take(0)?;
        let mut scores = scores.into_iter().map(|score| {
            score.convert_id()
        }).collect::<Vec<_>>();

        scores.sort();

        Ok(scores)
    }

    pub async fn del_score(&self, score: ActiveScore) -> Result<()> {
        info!("Delete Score: {} Points from {}. ({})", score.points, score.player.name, score.note);

        let sql = "DELETE $id";
        self.db
            .query(sql)
            .bind(("id", thing(&score.id)?))
            .await?
            .check()?;

        Ok(())
    }

}
