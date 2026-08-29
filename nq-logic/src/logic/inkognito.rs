use serde::{Deserialize, Serialize};

use crate::db_items::*;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Inkognito {
    pub player: SavedPlayer,
    pub text: String,
}

impl Inkognito {
    pub fn new(player: SavedPlayer, text: String) -> Self {
        Self { player, text }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VisibilityUpdate {
    pub author: Option<SavedPlayer>,
    pub visible: bool,
}

impl VisibilityUpdate {
    pub fn new(author: Option<SavedPlayer>, visible: bool) -> Self {
        Self { author, visible }
    }
}

// entry state kept per author (None = admin decoy entry)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InkognitoData {
    pub text: String,
    pub visible: bool,
    pub number: usize,
}

// guest-facing, anonymized: no author info leaves the server
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GuestInkognito {
    pub number: usize,
    pub text: String,
}
