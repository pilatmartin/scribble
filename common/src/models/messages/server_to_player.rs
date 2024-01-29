use serde::{Deserialize, Serialize};

use crate::models::player::PlayerLeaderboardModel;

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerLeftMessage {
    pub id: String,
    pub username: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameCreatedMessage {
    pub game_code: u16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameJoinedMessage {
    pub game_code: u16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct GameEndedMessage {
    pub players: Vec<PlayerLeaderboardModel>,
    pub can_start: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerJoinedMessage {
    pub id: String,
    pub player_id: String,
    pub username: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PickWordMessage {
    pub words: Option<Vec<String>>, // Some(...) -> drawer || None -> guesser
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TurnStartMessage {
    pub word: String,
    pub drawing: bool,
    pub round: u8,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct LeaderboardUpdateMessage {
    pub players: Vec<PlayerLeaderboardModel>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct EgressChatMessage {
    pub id: String,
    pub from: String,
    pub text: String,
    pub guess_result: GuessResult,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum GuessResult {
    Correct,
    AlmostCorrect,
    /// Either incorrect or casual message to the game forum
    Incorrect,
}
