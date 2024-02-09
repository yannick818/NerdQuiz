use crate::prelude::*;
use nq_logic::db_items::*;
use surrealdb::engine::local::*;
use surrealdb::Surreal;
use surrealdb::sql::{thing, Thing};
use rand::prelude::*;
use chrono::prelude::*;

//TODO cyclic backup, trigger on change
//HACK schemafull tables

/* SurrealDB Notes
FETCH must be named after field not table
 */

pub struct Database {
    db: Surreal<Db>,
}

#[allow(dead_code)]
async fn test_db(db: &Database) -> Result<()> {

    db.add_player(Player::new("Dani", 
        "#0073e3", //dark blue
        "audio/buzzer_blue.mpeg",
        "images/avatar/Dani Avatar.png",
        1)).await?;
    db.add_player(Player::new("Mark", 
        "#FF0000", //red
        "audio/buzzer_red.mpeg",
        "images/avatar/Marky Avatar.png", 2)).await?;
    db.add_player(Player::new("Donnie", 
        "#FFA500", //orange
        "audio/buzzer_orange.mpeg",
        "images/avatar/Donnie Avatar.png", 3)).await?;
    db.add_player(Player::new("Lelleck", 
        "#32CD32", //green
        "audio/buzzer_green.mpeg",
        "images/avatar/Lelleck Avatar.png", 4)).await?;
    db.add_player(Player::new("Tobi", 
        "#89CFF0", //light blue
        "/audio/airhorn.mpeg",
        "images/avatar/Tobi Avatar.png", 5)).await?;
    db.add_player(Player::new("Manu", 
        "#FFB6C1", //pink
        "audio/buzzer_pink.mpeg",
        "images/avatar/Manu Avatar.png", 6)).await?;

    let players = db.get_players().await?;
    // let game = Game::new("Test Game".to_string(), players.clone());
    // db.create_game(&game).await?;
    let game2 = Game::new("Test Game".to_string(), players);
    db.create_game(&game2).await?;

    for game in db.get_games().await? {
        dbg!(game);
    }

    let mut rng = rand::thread_rng();
    let game = db.get_games().await?.first().unwrap().clone();

    for _ in 0..100 {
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

    pub async fn backup(&self) {
        let now = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
        let name = format!("database/backup/nq_backup_{}.surql", now);
        let res = self.db.export(name).await;
        if let Err(err) = res {
            error!("Backup failed: {}", err)
        }
    }

    pub async fn new(path: &str) -> Result<Database> {
        let db = Database {
            db: Surreal::new::<RocksDb>(path).await?
            // db: Surreal::new::<Mem>(()).await?
        };
        db.db.use_ns("nq_ns").use_db("nq_db").await?;
        // match test_db(&db).await {
        //     Ok(_) => (),
        //     Err(err) => {
        //         error!("DB init error: {}", err);
        //     }
        // };
        Ok(db)
    }

    pub async fn add_player(&self, player: NewPlayer) -> Result<()> {

        self.db.query("CREATE player SET name = $name, color = $color, sound = $sound, avatar = $avatar, order = $order")
            .bind(("name", &player.name))
            .bind(("color", &player.color))
            .bind(("sound", &player.sound))
            .bind(("avatar", &player.avatar))
            .bind(("order", &player.order))
            .await?
            .check()?;

        Ok(())
    }

    pub async fn get_players(&self) -> Result<Vec<SavedPlayer>> {
        let players: Vec<Player<Thing>> = self.db.select("player").await?;
        let mut players: Vec<SavedPlayer> = players
            .into_iter().map(|player| {
                player.convert_id()
            }).collect();

        players.sort();
        Ok(players)
    }

    pub async fn create_game(&self, game: &NewGame) -> Result<()> {

        let mut ids = vec![];
        for player in &game.players {
            ids.push(thing(&player.id)?);
        }

        self.db
            .query("CREATE game SET name = $name, players = $players, date = time::now(), active = $active")
            .bind(("name", &game.name))
            .bind(("players", ids))
            .bind(("active", game.active))
            .await?
            .check()?;

        Ok(())
    }

    pub async fn get_games(&self) -> Result<Vec<SavedGame>> {
        let mut res = self.db.query("SELECT * FROM game FETCH players").await?;
        // dbg!(&res);
        let games: Vec<Game<Thing, Thing>> = res.take(0)?;

        let mut games = games.into_iter().map(|game| {
            game.convert_id()
        }).collect::<Vec<_>>();

        games.sort();
        games.reverse();

        Ok(games)
    }

    pub async fn get_active_game(&self) -> Option<SavedGame> {

        match self.get_games().await {
            Ok(games) => {

                if games.is_empty() {
                    error!("No Games");
                    return None;
                }

                let games: Vec<SavedGame> = games.into_iter()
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

    pub async fn set_active_game(&self, game: SavedGame) -> Result<()> {

        let id = thing(&game.id)?;

        self.db
        .query("BEGIN TRANSACTION;")
        .query("UPDATE game SET active = false;")
        .query("UPDATE $id SET active = true;")
        .bind(("id", id))
        .query("COMMIT TRANSACTION;")
        .await?
        .check()?;

        Ok(())
    }

    pub async fn change_game(&self, game: SavedGame) -> Result<()> {

        let game_id: Thing = thing(&game.id)?;
        let mut player_ids = vec![];
        for player in &game.players {
            player_ids.push(thing(&player.id)?);
        }

        self.db
        .query("UPDATE $id SET name = $name, players = $players;")
        .bind(("id", game_id))
        .bind(("name", &game.name))
        .bind(("players", player_ids))
        .await?
        .check()?;

        Ok(())
    }

    pub async fn change_player(&self, player: SavedPlayer) -> Result<()> {

        let player_id: Thing = thing(&player.id)?;

        self.db
        .query("UPDATE $id SET name = $name, color = $color, sound = $sound, avatar = $avatar, order = $order")
        .bind(("id", player_id))
        .bind(("name", &player.name))
        .bind(("order", &player.order))
        .bind(("color", &player.color))
        .bind(("sound", &player.sound))
        .bind(("avatar", &player.avatar))
        .await?
        .check()?;

        Ok(())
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

        self.backup().await;

        Ok(())
    }

    pub async fn get_scores(&self, game: &SavedGame) -> Result<Vec<SavedScore>> {

        let sql = "SELECT * FROM score WHERE game = $game FETCH game, player, game.players";
        let mut response = self.db
            .query(sql)
            .bind(("game", thing(&game.id)?))
            .await?;

        // dbg!(&response);
        let scores: Vec<Score<Thing, Thing>> = response.take(0)?;
        let mut scores = scores.into_iter().map(|score| {
            score.convert_id()
        }).collect::<Vec<_>>();

        scores.sort();

        Ok(scores)
    }

    pub async fn del_score(&self, score: SavedScore) -> Result<()> {
        info!("Delete Score: {} Points from {}. ({})", score.points, score.player.name, score.note);
        
        self.backup().await;

        let sql = "DELETE $id";
        self.db
            .query(sql)
            .bind(("id", thing(&score.id)?))
            .await?
            .check()?;

        Ok(())
    }

}
