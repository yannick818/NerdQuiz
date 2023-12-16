use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

pub type Id = String;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NoId;

//TODO rename to SavedPlayer?
pub type NewPlayer = Player<NoId>;
pub type NewGame = Game<NoId, Id>;
pub type NewScore = Score<NoId, Id>;
pub type ActivePlayer = Player<Id>;
pub type ActiveGame = Game<Id, Id>;
pub type ActiveScore = Score<Id, Id>;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Player<I> {
    pub name: String,
    pub color: String,
    pub sound: String,
    pub avatar: String,
    pub order: usize,
    pub id: I,
}

impl NewPlayer {
    pub fn new(name: &str, color: &str, sound: &str, avatar: &str, order: usize) -> Self {
        Self { 
            name: name.to_string(), 
            color: color.to_string(),
            sound: sound.to_string(),
            avatar: avatar.to_string(),
            order,
            id: NoId,
        }
    }
}

impl<I: ToString> Player<I> {
    pub fn convert_id(self) -> ActivePlayer {
        Player {
            name: self.name,
            color: self.color,
            sound: self.sound,
            order: self.order,
            avatar: self.avatar,
            id: self.id.to_string(),
        }
    }
}

impl Eq for ActivePlayer {}

impl PartialEq for ActivePlayer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for ActivePlayer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ActivePlayer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order.cmp(&other.order)
    }
}

impl Hash for ActivePlayer {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Game<GameId, PlayerId> {
    pub name: String,
    pub date: String,
    pub players: Vec<Player<PlayerId>>,
    pub active: bool,
    pub id: GameId,
}

impl Game<NoId, Id> {
    pub fn new(name: String, players: Vec<ActivePlayer>) -> Game<NoId, Id> {
        Game {
            name,
            date: String::default(), //gets overwritten from DB
            players,
            id: NoId,
            active: false,
        }
    }
}

impl<I: ToString> Game<I, I> {
    pub fn convert_id(self) -> ActiveGame {
        let players = self.players.into_iter().map(|player| {
            player.convert_id()
        }).collect();

        Game {
            name: self.name,
            date: self.date,
            active: self.active,
            players,
            id: self.id.to_string(),
        }
    }
}

impl Eq for ActiveGame {}

impl PartialEq for ActiveGame {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for ActiveGame { 
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ActiveGame {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.date.cmp(&other.date)
    }
}

impl Hash for ActiveGame {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}   

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Score<ScoreId, InnerId> {
    pub game: Game<InnerId, InnerId>,
    pub player: Player<InnerId>,
    pub points: i32,
    pub time: String,
    pub note: String,
    pub id: ScoreId,
}

impl Score<NoId, Id> {
    pub fn new(game: ActiveGame, player: ActivePlayer, points: i32, note: String) -> Score<NoId, Id> {
        Score {
            game,
            player,
            points,
            note,
            time: String::default(), //gets overwritten from DB
            id: NoId,
        }
    }
}

impl<I: ToString> Score<I, I> {
    pub fn convert_id(self) -> ActiveScore {
        Score {
            game: self.game.convert_id(),
            player: self.player.convert_id(),
            points: self.points,
            note: self.note,
            time: self.time,
            id: self.id.to_string(),
        }
    }
}

impl Eq for ActiveScore {}

impl PartialEq for ActiveScore {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for ActiveScore {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ActiveScore {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.time.cmp(&other.time)
    }
}
