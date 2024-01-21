use actix::Message;
use common::models::player_to_server_messages::PlayerDebugMessage;
use common::models::server_to_player_messages::ServerDebugMessage;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum PlayerToServerMessage {
    Debug(PlayerDebugMessage), // TODO: Remove once not needed
}

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum ServerToPlayerMessage {
    Debug(ServerDebugMessage),
    Error(String), // TODO: Remove once not needed
}
