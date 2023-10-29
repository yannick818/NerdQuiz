use crate::prelude::*;
use enum_iterator::*;
use serde::{Serialize, Deserialize};
pub use std::str::FromStr;

//TODO Admin has to setup Players: live buzzer update etc
#[derive(Sequence, PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub enum Player {
    Daniel,
    Mark,
    Donnie,
    Lelleck,
    Tobi,
    Sebi,
    Heinz,
}
pub enum PlayerColor {
    Red,
    Green,
    Blue,
    Orange,
}

impl Player {
    pub fn name(&self) -> &'static str {
        match self {
            Player::Mark => "Mark",
            Player::Donnie => "Donnie",
            Player::Heinz => "Heinz",
            Player::Daniel => "Dani",
            Player::Sebi => "Manu",
            Player::Tobi => "Tobi",
            Player::Lelleck => "Lelleck",
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            Player::Mark => "#FF0000",    // red
            Player::Donnie => "#FFA500",  // orange
            Player::Daniel => "#1E90FF",  // blue
            Player::Lelleck => "#32CD32", // green
            Player::Sebi => "#FFB6C1", // pink
            Player::Tobi => "#181818", // black
            Player::Heinz => "FFB6C1"
        }
    }

    pub fn sound(&self) -> &'static str {
        "/audio/bicycle-horn.mp3"
    }
}

impl FromStr for Player {
    type Err = NqError;

    fn from_str(input: &str) -> Result<Player> {
        all::<Player>()
            .find(|player| -> bool { player.name().eq(input) })
            .ok_or(NqError::Logic(format!("Player {input} not found")))
    }

}

