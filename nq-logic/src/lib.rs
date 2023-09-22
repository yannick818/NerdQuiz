use enum_iterator::*;
use std::str::FromStr;

pub mod timestamp;

#[derive(Sequence)]
pub enum Player {
    Mark,
    Donnie,
    Heinz,
    Daniel,
    Sebi,
    Tobi,
    Lelleck,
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
            Player::Daniel => "Daniel",
            Player::Sebi => "Seb",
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
            _ => "#FF00FF",
        }
    }
}

impl FromStr for Player {
    type Err = ();

    fn from_str(input: &str) -> Result<Player, Self::Err> {
        all::<Player>()
            .find(|player| -> bool { player.name().eq(input) })
            .ok_or(())
    }
}
