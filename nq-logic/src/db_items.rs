use std::{usize, marker::PhantomData};

use serde::{Deserialize, Serialize};
// use surrealdb::sql::Thing;


//TODO add id to all structs? may be needed for edits

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(String);
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct NoId;


#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Player<I> {
    pub name: String,
    pub color: String,
    pub sound: String, //TODO path?
    order: usize,
    pub id: I,
}

impl Player<NoId> {
    pub fn new(name: &str, color: &str, sound: &str, order: usize) -> Self {
        Self { 
            name: name.to_string(), 
            color: color.to_string(),
            sound: sound.to_string(),
            order,
            id: NoId,
        }
    }
}

impl<I> Player<I> {
    pub fn set_id(self, id: String) -> Player<Id> {
        Player {
            name: self.name,
            color: self.color,
            sound: self.sound,
            order: self.order,
            id: Id(id),
        }
    }
}

impl<I: Ord> PartialOrd for Player<I> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<I: Ord> Ord for Player<I> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order.cmp(&other.order)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Game {
    pub name: String,
    pub date: String,
    pub players: Vec<Player<Id>>,
}

impl Game {
    pub fn new(name: String, players: Vec<Player<Id>>) -> Game {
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
    pub player: Player<Id>,
    pub points: i32,
    pub time: String,
    pub note: String,
}

impl Score {
    pub fn new(game: Game, player: Player<Id>, points: i32, note: String) -> Score {
        Score {
            game,
            player,
            points,
            note,
            time: String::default(), //gets overwritten from DB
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
