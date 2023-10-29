


use serde::{Deserialize, Serialize};
use surrealdb::engine::local::RocksDb;
use surrealdb::sql::Thing;
use surrealdb::Surreal;

//TODO String to slice

#[derive(Debug, Deserialize, Serialize)]
struct Player {
    name: String,
    score: i32,
}

impl Player {
    fn new(name: String) -> Player {
        Player {
            name,
            score: 0,
        }
    }
}

#[derive(Debug, Serialize)]
struct Game {
    name: String,
    date: String, //TODO Type
    players: Vec<Player>,
}

#[derive(Debug, Serialize)]
struct Score {
    game: Game,
    player: Player,
    score: i32,
}


pub async fn db_test() -> surrealdb::Result<()> {
    // Create database connection
    let db = Surreal::new::<RocksDb>("/Users/ysteiner/Documents/workspaces/nerdquiz/database/test.db").await?;


    // Select a specific namespace / database
    db.use_ns("namespace").use_db("database").await?;


    // Create a new person with a random id
    let created:Vec<Player> = db
        .create("player")
        .content(Player::new("Lelleck".to_string()))
        .await?;
    dbg!(created);

    // Update a person record with a specific id
    // let updated= db
    //     .update(("player", "Lelleck"))
    //     .merge(Responsibility { marketing: true })
    //     .await?;
    // dbg!(updated);

    // Select all people records
    let players: Vec<Player> = db.select("player").await?;
    dbg!(players);

    // Perform a custom advanced query
    // let groups = db
    //     .query("SELECT marketing, count() FROM type::table($table) GROUP BY marketing")
    //     .bind(("table", "person"))
    //     .await?;
    // dbg!(groups);

    Ok(())
}