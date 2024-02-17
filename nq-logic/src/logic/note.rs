
use serde::{Deserialize, Serialize};

use crate::db_items::*;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Note {
    pub player: SavedPlayer,
    pub note: String,
}

impl Note {
    pub fn new(player: SavedPlayer, note: String) -> Self {
        Self { player, note }
    }
}
