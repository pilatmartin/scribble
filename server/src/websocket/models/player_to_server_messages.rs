use actix::Message;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Message)]
#[rtype(result = "()")]
pub enum PlayerToServerMessage {
    Debug(DebugMessage), // TODO: Remove once not needed
}

// TODO: Remove once not needed
#[derive(Serialize, Deserialize)]
pub struct DebugMessage {
    pub text: String,
}
