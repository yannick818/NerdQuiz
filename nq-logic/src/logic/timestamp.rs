use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::db_items::*;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Timestamp {
    pub player: ActivePlayer,
    pub timestamp: String,
}

impl Timestamp {
    pub fn new(player: ActivePlayer, timestamp: String) -> Self {
        Self { player, timestamp }
    }
}

impl PartialOrd for Timestamp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Timestamp {
    fn cmp(&self, other: &Self) -> Ordering {
       self.timestamp.cmp(&other.timestamp)
    }
}