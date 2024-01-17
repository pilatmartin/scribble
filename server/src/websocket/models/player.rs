use actix::Recipient;
use uuid::Uuid;

use crate::websocket::messages::WsMessage;

#[derive(Eq, PartialEq, Hash, Debug)]
pub struct Player {
    pub id: Uuid,
    pub username: String,
    pub mailbox: Recipient<WsMessage>,
}

impl Player {
    pub fn new(id: Uuid, mailbox: Recipient<WsMessage>) -> Self {
        Self {
            id,
            username: id.to_string(), // Username is not known when creating new player
            mailbox,
        }
    }
}
