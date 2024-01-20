use actix::prelude::{Message, Recipient};
use uuid::Uuid;

use super::player_to_server_messages::PlayerToServerMessage;
use super::server_to_player_messages::ServerToPlayerMessage;

#[derive(Message)]
#[rtype(result = "u16")]
pub struct Connect {
    pub player_id: Uuid,
    pub player_mailbox: Recipient<ServerToPlayerMessage>,
    pub game_code: u16,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub player_id: Uuid,
    pub game_code: u16,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct PlayerToServerMessageWrapper {
    pub player_id: Uuid,
    pub game_code: u16,
    pub player_message: PlayerToServerMessage,
}
