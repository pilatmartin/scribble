use actix::Message;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message, Clone)]
#[rtype(result = "()")]
pub enum ServerToPlayerMessage {
    Debug(DebugMessage), // TODO: Remove once not needed
}

// TODO: Remove once not needed
#[derive(Serialize, Deserialize, Clone)]
pub struct DebugMessage {
    pub text: String,
}
