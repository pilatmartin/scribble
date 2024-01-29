use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct StartGameMessage {}

#[derive(Serialize, Deserialize, Clone)]
pub struct IngressChatMessage {
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct WordPickedMessage {
    pub word: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct EndTurnMessage {}
