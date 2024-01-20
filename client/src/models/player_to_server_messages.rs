use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum PlayerMessage {
    Debug(DebugMessage), // TODO: Remove once not needed
}

// TODO: Remove once not needed
#[derive(Serialize, Deserialize)]
pub struct DebugMessage {
    pub text: String,
}
