use common::models::{
    player_to_server_messages::PlayerDebugMessage, server_to_player_messages::ServerDebugMessage,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum PlayerToServerMessage {
    Debug(PlayerDebugMessage), // TODO: Remove once not needed
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerToPlayerMessage {
    Debug(ServerDebugMessage), // TODO: Remove once not needed
    Error(String),
}
