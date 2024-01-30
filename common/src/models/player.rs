use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerLeaderboardModel {
    pub id: String,
    pub name: String,
    pub score: u64,
    pub position: u16,
}

impl PlayerLeaderboardModel {
    pub fn new(id: String, name: String, score: u64, position: u16) -> Self {
        Self {
            id,
            name,
            score,
            position,
        }
    }
}
