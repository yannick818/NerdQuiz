use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Timestamp {
    pub name: String,
    pub timestamp: String,
}