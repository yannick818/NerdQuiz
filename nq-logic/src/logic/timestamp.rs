use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

//TODO Player and JSValue as Timestamp?
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Timestamp {
    pub name: String,
    pub timestamp: String,
}

impl Eq for Timestamp {}

impl PartialEq for Timestamp {
    fn eq(&self, other: &Self) -> bool {
        self.timestamp == other.timestamp && self.name == other.name
    }
}

impl PartialOrd for Timestamp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Timestamp {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = match self.timestamp.cmp(&other.timestamp) {
            Ordering::Equal => self.name.cmp(&other.name),
            ordering => ordering,
        };
        println!("Ordering: {order:?} {self:?} {other:?}");
        order
    }
}