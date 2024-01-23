use serde::{Deserialize, Serialize};

// TODO: Remove once not needed
#[derive(Serialize, Deserialize, Clone)]
pub struct ServerDebugMessage {
    pub text: String,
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
