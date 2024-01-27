use std::fmt;

#[derive(Clone, Debug)]
pub struct PlayerChatMessageModel {
    pub id: String,
    pub name: String,
    pub message: String,
    pub color: MessageColor,
}

/// Color of the message's text
#[derive(Clone, Debug)]
pub enum MessageColor {
    Black,
    Green,
    Blue,
    Red,
}

impl fmt::Display for MessageColor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MessageColor::Black => write!(f, "black"),
            MessageColor::Green => write!(f, "green"),
            MessageColor::Blue => write!(f, "blue"),
            MessageColor::Red => write!(f, "red"),
        }
    }
}
