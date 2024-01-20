use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum ServerMessage {
    Debug(DebugMessage), // TODO: Remove once not needed
}

// TODO: Remove once not needed
#[derive(Serialize, Deserialize, Clone)]
pub struct DebugMessage {
    pub text: String,
}
