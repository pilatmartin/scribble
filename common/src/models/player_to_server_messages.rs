use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct StartGameMessage {}

#[derive(Serialize, Deserialize, Clone)]
pub struct CanvasUpdateMessage {
    pub canvas: Vec<u8>,
}
