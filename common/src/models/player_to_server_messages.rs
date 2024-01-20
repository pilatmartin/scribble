use serde::{Deserialize, Serialize};

// TODO: Remove once not needed
#[derive(Serialize, Deserialize, Clone)]
pub struct PlayerDebugMessage {
    pub text: String,
}
