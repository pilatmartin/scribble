use actix::Message;
use common::models::messages::{
    bidirectional::CanvasUpdateMessage,
    player_to_server::{EndTurnMessage, IngressChatMessage, StartGameMessage, WordPickedMessage},
    server_to_player::{
        EgressChatMessage, GameCreatedMessage, GameEndedMessage, GameJoinedMessage,
        LeaderboardUpdateMessage, PickWordMessage, PlayerJoinedMessage, PlayerLeftMessage,
        TurnStartMessage,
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
    EndTurn(EndTurnMessage),
}

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum ServerToPlayerMessage {
    PlayerLeft(PlayerLeftMessage),
    GameCreated(GameCreatedMessage),
    GameJoined(GameJoinedMessage),
    GameEnded(GameEndedMessage),
    PlayerJoined(PlayerJoinedMessage),
    PickWord(PickWordMessage),
    TurnStart(TurnStartMessage),
    LeaderboardUpdate(LeaderboardUpdateMessage),
    CanvasUpdate(CanvasUpdateMessage),
    EgressChat(EgressChatMessage),
    Error(String),
}
