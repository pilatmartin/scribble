use actix::Message;
use common::models::bidirectional_messages::CanvasUpdateMessage;
use common::models::player_to_server_messages::StartGameMessage;
use common::models::server_to_player_messages::{
    GameCreatedMessage, GameStartedMessage, LeaderboardUpdateMessage, PlayerLeftMessage,
};
use common::models::server_to_player_messages::{GameJoinedMessage, PlayerJoinedMessage};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum PlayerToServerMessage {
    StartGame(StartGameMessage),
    CanvasUpdate(CanvasUpdateMessage),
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
    Error(String),
}
