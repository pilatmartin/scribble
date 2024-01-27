use common::models::messages::{
    bidirectional::CanvasUpdateMessage,
    player_to_server::{IngressChatMessage, StartGameMessage, WordPickedMessage},
    server_to_player::{
        EgressChatMessage, GameCreatedMessage, GameJoinedMessage, LeaderboardUpdateMessage,
        PickWordMessage, PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
    CanvasUpdate(CanvasUpdateMessage),
    IngressChat(IngressChatMessage),
    WordPicked(WordPickedMessage),
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerToPlayerMessage {
    PickWord(PickWordMessage),
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    PlayerLeft(PlayerLeftMessage),
    LeaderboardUpdate(LeaderboardUpdateMessage),
    CanvasUpdate(CanvasUpdateMessage),
    EgressChat(EgressChatMessage),
    Error(String),
}
