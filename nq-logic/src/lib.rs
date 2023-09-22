use enum_iterator::*;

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

impl Player {
    pub fn name(&self) -> &'static str {
        match self {
            Player::Mark => "Mark",
            Player::Donnie => "Donnie",
            Player::Heinz => "Heinz",
            Player::Daniel => "Daniel",
            Player::Sebi => "Sebi",
            Player::Tobi => "Tobi",
            Player::Lelleck => "Lelleck",
        }
    }
}
