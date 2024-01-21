use actix::Message;
use common::models::server_to_player_messages::{
    GameJoinedMessage, PlayerJoinedMessage, ServerDebugMessage,
};
use common::models::{
    player_to_server_messages::PlayerDebugMessage, server_to_player_messages::GameCreatedMessage,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum PlayerToServerMessage {
    Debug(PlayerDebugMessage), // TODO: Remove once not needed
}

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum ServerToPlayerMessage {
    Debug(ServerDebugMessage), // TODO: Remove once not needed
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    Error(String),
}
