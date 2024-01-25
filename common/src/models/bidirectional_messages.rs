use serde::{Deserialize, Serialize};

use super::canvas::Path;

#[derive(Serialize, Deserialize, Clone)]
pub struct CanvasUpdateMessage {
    // path to draw on canvas
    pub path: Option<Path>,
    // whether to clear canvas
    pub clear: bool,
}
