use actix::prelude::{Message, Recipient};
use uuid::Uuid;

#[derive(Message)]
#[rtype(result = "()")]
pub struct WsMessage(pub String);

#[derive(Message)]
#[rtype(result = "()")]
pub struct Connect {
    pub player_id: Uuid,
    pub player_mailbox: Recipient<WsMessage>,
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
pub struct ClientActorMessage {
    pub player_id: Uuid,
    pub game_code: u16,
    pub msg: String,
}
