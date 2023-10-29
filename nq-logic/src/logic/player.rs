
use enum_iterator::*;
use serde::{Serialize, Deserialize};
use std::fmt;
pub use std::str::FromStr;

//TODO Admin has to setup Players: live buzzer update etc
//TODO Move to database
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

#[derive(Debug)]
pub struct PlayerError {
    text: String,
}

impl PlayerError {
    fn new(text: String) -> PlayerError {
        PlayerError { text }
    }
}

impl std::error::Error for PlayerError {
    fn description(&self) -> &str {
        "Player not found"
    }
}

impl fmt::Display for PlayerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}

impl FromStr for Player {
    type Err = PlayerError;

    fn from_str(input: &str) -> Result<Player, PlayerError> {
        all::<Player>()
            .find(|player| -> bool { player.name().eq(input) })
            .ok_or(PlayerError::new(format!("Player {input} not found")))
    }

}

