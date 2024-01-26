use actix::Message;
use common::models::messages::{
    bidirectional::CanvasUpdateMessage,
    player_to_server::{IngressChatMessage, StartGameMessage},
    server_to_player::{
        EgressChatMessage, GameCreatedMessage, GameJoinedMessage, GameStartedMessage,
        LeaderboardUpdateMessage, PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
    CanvasUpdate(CanvasUpdateMessage),
    IngressChat(IngressChatMessage),
}

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum ServerToPlayerMessage {
    PlayerLeft(PlayerLeftMessage),
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    GameStarted(GameStartedMessage),
    LeaderboardUpdate(LeaderboardUpdateMessage),
    CanvasUpdate(CanvasUpdateMessage),
    EgressChat(EgressChatMessage),
    Error(String),
}
