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

    pub fn send_message(message: &str, recipient_player_mailbox: &Recipient<WsMessage>) {
        let _ = recipient_player_mailbox.do_send(WsMessage(message.to_owned()));
    }
}
