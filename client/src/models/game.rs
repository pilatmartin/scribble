#[derive(Clone)]
pub struct TurnData {
    pub word: String,
    pub drawing: bool,
    pub round: u8,
}

impl TurnData {
    pub fn default() -> Self {
        Self {
            word: "".to_string(),
            drawing: false,
            round: 1,
        }
    }

    pub fn new(word: String, drawing: bool, round: u8) -> Self {
        Self {
            word,
            drawing,
            round,
        }
    }
}
