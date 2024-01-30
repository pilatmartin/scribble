use super::messages::ServerToPlayerMessage;
use actix::Recipient;
use uuid::Uuid;

#[derive(Eq, PartialEq, Debug, Clone)]
pub struct Player {
    pub id: Uuid,
    pub username: String,
    pub mailbox: Recipient<ServerToPlayerMessage>,
    pub drawing_counter: u8,
    pub points: u64,
}

impl Player {
    pub fn new(id: Uuid, mailbox: Recipient<ServerToPlayerMessage>, username: String) -> Self {
        Self {
            id,
            username,
            mailbox,
            drawing_counter: 0,
            points: 0,
        }
    }

    pub fn send_message(
        message: &ServerToPlayerMessage,
        recipient_player_mailbox: &Recipient<ServerToPlayerMessage>,
    ) {
        let _ = recipient_player_mailbox.do_send(message.clone());
    }
}
