use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerLeaderboardModel {
    pub id: String,
    pub name: String,
    pub score: u32,
    pub position: u16,
}

impl PlayerLeaderboardModel {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            score: 0,
            position: 1,
        }
    }
}
