use common::models::{
    player_to_server_messages::PlayerDebugMessage, server_to_player_messages::ServerDebugMessage,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum PlayerMessage {
    Debug(PlayerDebugMessage), // TODO: Remove once not needed
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerMessage {
    Debug(ServerDebugMessage), // TODO: Remove once not needed
}
