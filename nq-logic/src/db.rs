use serde::{Deserialize, Serialize};

//TODO test EQ
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Player {
    pub name: String,
    pub color: String,
    pub sound: String
}

impl Player {
    pub fn new(name: &str, color: &str, sound: &str) -> Player {
        Player { 
            name: name.to_string(), 
            color: color.to_string(),
            sound: sound.to_string()
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Game {
    pub name: String,
    // date: SystemTime,
    pub players: Vec<Player>,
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

#[derive(Debug, Serialize, Deserialize)]
pub struct Score {
    pub game: Game,
    pub player: Player,
    pub points: i32,
    //TODO Timestamp
}

impl Score {
    pub fn new(game: Game, player: Player, points: i32) -> Score {
        Score {
            game,
            player,
            points,
        }
    }
}
