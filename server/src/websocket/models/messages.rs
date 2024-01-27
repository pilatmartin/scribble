use actix::Message;
use common::models::messages::{
    bidirectional::CanvasUpdateMessage,
    player_to_server::{IngressChatMessage, StartGameMessage, WordPickedMessage},
    server_to_player::{
        EgressChatMessage, GameCreatedMessage, GameJoinedMessage, LeaderboardUpdateMessage,
        PickWordMessage, PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
    CanvasUpdate(CanvasUpdateMessage),
    IngressChat(IngressChatMessage),
    WordPicked(WordPickedMessage),
}

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum ServerToPlayerMessage {
    PlayerLeft(PlayerLeftMessage),
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    PlayerJoined(PlayerJoinedMessage),
    PickWord(PickWordMessage),
    LeaderboardUpdate(LeaderboardUpdateMessage),
    CanvasUpdate(CanvasUpdateMessage),
    EgressChat(EgressChatMessage),
    Error(String),
}
