use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::logic::player::Player;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Timestamp {
    pub player: Player,
    pub timestamp: String,
}

impl Timestamp {
    pub fn new(player: Player, timestamp: String) -> Self {
        Self { player, timestamp }
    }
}

impl Eq for Timestamp {}

impl PartialEq for Timestamp {
    fn eq(&self, other: &Self) -> bool {
        self.timestamp == other.timestamp && self.player == other.player
    }
}

impl PartialOrd for Timestamp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Timestamp {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = self.timestamp.cmp(&other.timestamp);
        println!("Ordering: {order:?} {self:?} {other:?}");
        order
    }
}