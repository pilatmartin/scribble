use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerLeftMessage {
    pub id: String,
    pub username: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameCreatedMessage {
    pub game_code: u16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameJoinedMessage {
    pub game_code: u16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerJoinedMessage {
    pub id: String,
    pub username: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameStartedMessage {
    // TODO: Add necessary attributes
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameCreatedMessage {
    pub game_code: u16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameJoinedMessage {}

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerJoinedMessage {
    pub id: String,
    pub username: String,
}
