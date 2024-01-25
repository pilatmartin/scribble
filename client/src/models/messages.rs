use common::models::{
    bidirectional_messages::CanvasUpdateMessage,
    player_to_server_messages::StartGameMessage,
    server_to_player_messages::{
        GameCreatedMessage, GameJoinedMessage, GameStartedMessage, LeaderboardUpdateMessage,
        PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
    CanvasUpdate(CanvasUpdateMessage),
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerToPlayerMessage {
    GameStarted(GameStartedMessage),
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    PlayerLeft(PlayerLeftMessage),
    LeaderboardUpdate(LeaderboardUpdateMessage),
    CanvasUpdate(CanvasUpdateMessage),
    Error(String),
}
