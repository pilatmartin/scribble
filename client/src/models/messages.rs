use common::models::{
    player_to_server_messages::{IngressChatMessage, StartGameMessage},
    server_to_player_messages::{
        EgressChatMessage, GameCreatedMessage, GameJoinedMessage, GameStartedMessage,
        LeaderboardUpdateMessage, PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
    IngressChat(IngressChatMessage),
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerToPlayerMessage {
    GameStarted(GameStartedMessage),
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    PlayerLeft(PlayerLeftMessage),
    LeaderboardUpdate(LeaderboardUpdateMessage),
    EgressChat(EgressChatMessage),
    Error(String),
}
