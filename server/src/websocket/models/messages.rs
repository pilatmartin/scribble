use actix::Message;
use common::models::player_to_server_messages::StartGameMessage;
use common::models::server_to_player_messages::{GameCreatedMessage, GameStartedMessage};
use common::models::server_to_player_messages::{
    GameJoinedMessage, PlayerJoinedMessage, ServerDebugMessage,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
}

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum ServerToPlayerMessage {
    Debug(ServerDebugMessage), // TODO: Remove once not needed
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    GameStarted(GameStartedMessage),
    Error(String),
}
