use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialOrd, Eq, PartialEq)]
pub struct Timestamp {
    pub name: String,
    pub timestamp: String,
}

impl Ord for Timestamp {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare by age, then by name if ages are equal
        match self.timestamp.cmp(&other.timestamp) {
            Ordering::Equal => self.name.cmp(&other.name),
            ordering => ordering,
        }
    }
}