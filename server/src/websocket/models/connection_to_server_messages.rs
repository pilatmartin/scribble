use actix::prelude::{Message, Recipient};
use uuid::Uuid;

use super::messages::PlayerToServerMessage;
use super::messages::ServerToPlayerMessage;

#[derive(Message)]
#[rtype(result = "Option<u16>")]
pub struct Connect {
    pub player_id: Uuid,
    pub player_mailbox: Recipient<ServerToPlayerMessage>,
    pub game_code: u16,
    pub username: String,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub player_id: Uuid,
    pub game_code: u16,
    pub username: String,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct PlayerToServerMessageWrapper {
    pub player_id: Uuid,
    pub game_code: u16,
    pub player_message: PlayerToServerMessage,
}
