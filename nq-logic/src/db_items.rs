use std::usize;

use serde::{Deserialize, Serialize};

//TODO add id to all structs? may be needed for edits

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub color: String,
    pub sound: String, //TODO path?
    order: usize
}

impl Player {
    pub fn new(name: &str, color: &str, sound: &str, order: usize) -> Player {
        Player { 
            name: name.to_string(), 
            color: color.to_string(),
            sound: sound.to_string(),
            order
        }
    }
}

impl PartialOrd for Player {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Player {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order.cmp(&other.order)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Game {
    pub name: String,
    pub date: String,
    pub players: Vec<Player>,
}

impl Game {
    pub fn new(name: String, players: Vec<Player>) -> Game {
        Game {
            name,
            date: "".to_string(), //gets overwritten from DB
            players,
        }
    }
}

impl PartialOrd for Game {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Game {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.date.cmp(&other.date)
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct Score {
    pub game: Game,
    pub player: Player,
    pub points: i32,
    pub time: String,
    pub note: String
}

impl Score {
    pub fn new(game: Game, player: Player, points: i32, note: String) -> Score {
        Score {
            game,
            player,
            points,
            note,
            time: "".to_string(), //gets overwritten from DB
        }
    }
}

impl PartialOrd for Score {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Score {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.time.cmp(&other.time)
    }
}
