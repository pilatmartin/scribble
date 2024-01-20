use serde::{Deserialize, Serialize};

// TODO: Remove once not needed
#[derive(Serialize, Deserialize, Clone)]
pub struct ServerDebugMessage {
    pub text: String,
}
