use actix::prelude::{Message, Recipient};

#[derive(Message)]
#[rtype(result = "()")]
pub struct WsMessage(pub String);

#[derive(Message)]
#[rtype(result = "()")]
pub struct Connect {
    pub addr: Recipient<WsMessage>,
    pub lobby_id: i16,
    pub self_id: i16,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub id: i16,
    pub room_id: i16,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct ClientActorMessage {
    pub id: i16,
    pub msg: String,
    pub room_id: i16,
}
