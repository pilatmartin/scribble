use common::models::{
    player_to_server_messages::StartGameMessage,
    server_to_player_messages::{
        GameCreatedMessage, GameJoinedMessage, GameStartedMessage, PlayerJoinedMessage,
        ServerDebugMessage,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerToPlayerMessage {
    Debug(ServerDebugMessage), // TODO: Remove once not needed
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    GameStarted(GameStartedMessage),
    Error(String),
}
