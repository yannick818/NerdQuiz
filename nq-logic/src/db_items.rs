use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

pub type Id = String;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NoId;

pub type NewPlayer = Player<NoId>;
pub type NewGame = Game<NoId, Id>;
pub type NewScore = Score<NoId, Id>;
pub type SavedPlayer = Player<Id>;
pub type SavedGame = Game<Id, Id>;
pub type SavedScore = Score<Id, Id>;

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

impl SavedPlayer {
    pub fn cal_font_color(&self) -> String {
        let hex = self.color.trim_start_matches('#');
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap();
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap();
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap();
        let yiq = ((r as f32 * 299.0) + (g as f32 * 587.0) + (b as f32 * 114.0)) / 1000.0;
        if yiq >= 128.0 {
            "#4a4a4a".to_string()
        } else {
            "#ffffff".to_string()
        }
    }
}

impl<I: ToString> Player<I> {
    pub fn convert_id(self) -> SavedPlayer {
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

impl Eq for SavedPlayer {}

impl PartialEq for SavedPlayer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for SavedPlayer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SavedPlayer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order.cmp(&other.order)
    }
}

impl Hash for SavedPlayer {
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
    pub fn new(name: String, players: Vec<SavedPlayer>) -> Game<NoId, Id> {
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
    pub fn convert_id(self) -> SavedGame {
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

impl Eq for SavedGame {}

impl PartialEq for SavedGame {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for SavedGame { 
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SavedGame {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.date.cmp(&other.date)
    }
}

impl Hash for SavedGame {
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
    pub fn new(game: SavedGame, player: SavedPlayer, points: i32, note: String) -> Score<NoId, Id> {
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
    pub fn convert_id(self) -> SavedScore {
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

impl Eq for SavedScore {}

impl PartialEq for SavedScore {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for SavedScore {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SavedScore {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.time.cmp(&other.time)
    }
}
