use common::models::{
    player_to_server_messages::PlayerDebugMessage,
    server_to_player_messages::{
        GameCreatedMessage, GameJoinedMessage, PlayerJoinedMessage, ServerDebugMessage,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum PlayerToServerMessage {
    Debug(PlayerDebugMessage), // TODO: Remove once not needed
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerToPlayerMessage {
    Debug(ServerDebugMessage), // TODO: Remove once not needed
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    Error(String),
}
