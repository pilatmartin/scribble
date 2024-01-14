use crate::websocket::messages::{ClientActorMessage, Connect, Disconnect, WsMessage};
use actix::prelude::{Actor, Context, Handler, Recipient};
use rand::Rng;
use std::collections::{HashMap, HashSet};

type Socket = Recipient<WsMessage>;

#[derive(Default)]
pub struct Lobby {
    sessions: HashMap<i16, Socket>,    //self id to self
    rooms: HashMap<i16, HashSet<i16>>, //room id  to list of users id
}

impl Lobby {
    fn send_message(&self, message: &str, id_to: i16) {
        if let Some(socket_recipient) = self.sessions.get(&id_to) {
            let _ = socket_recipient.do_send(WsMessage(message.to_owned()));
        } else {
            println!("attempting to send message but couldn't find user id.");
        }
    }

    fn generate_room_code(&self) -> Option<i16> {
        let mut counter = 1;
        let mut generator = rand::thread_rng();
        let mut generated_room_code = generator.gen_range(1000..=9999);

        while self.rooms.iter().any(|room| *room.0 == generated_room_code) {
            if counter >= 3 {
                return None;
            }

            generated_room_code = generator.gen_range(1000..=9999);
            counter += 1;
        }

        Some(generated_room_code)
    }
}

impl Actor for Lobby {
    type Context = Context<Self>;
}

impl Handler<Disconnect> for Lobby {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _: &mut Context<Self>) {
        if self.sessions.remove(&msg.id).is_some() {
            self.rooms
                .get(&msg.room_id)
                .unwrap()
                .iter()
                .filter(|conn_id| *conn_id.to_owned() != msg.id)
                .for_each(|user_id| {
                    self.send_message(&format!("{} disconnected.", &msg.id), *user_id)
                });
            if let Some(lobby) = self.rooms.get_mut(&msg.room_id) {
                if lobby.len() > 1 {
                    lobby.remove(&msg.id);
                } else {
                    //only one in the lobby, remove it entirely
                    self.rooms.remove(&msg.room_id);
                }
            }
        }
    }
}

impl Handler<Connect> for Lobby {
    type Result = ();

    fn handle(&mut self, mut msg: Connect, _: &mut Context<Self>) -> Self::Result {
        if msg.lobby_id < 0 {
            if let Some(room_code) = self.generate_room_code() {
                msg.lobby_id = room_code;
            } else {
                self.send_message("Unable to generate room code :(", msg.self_id);
            }
        } else {
            // TODO: handle joining non-existent room
        }

        self.rooms
            .entry(msg.lobby_id)
            .or_default()
            .insert(msg.self_id);

        self.rooms
            .get(&msg.lobby_id)
            .unwrap()
            .iter()
            .filter(|conn_id| *conn_id.to_owned() != msg.self_id)
            .for_each(|conn_id| {
                self.send_message(&format!("{} just joined!", msg.self_id), *conn_id)
            });

        self.sessions.insert(msg.self_id, msg.addr);

        self.send_message(
            &format!("your id is {} in room {}", msg.self_id, msg.lobby_id),
            msg.self_id,
        );
    }
}

impl Handler<ClientActorMessage> for Lobby {
    type Result = ();

    fn handle(&mut self, msg: ClientActorMessage, _ctx: &mut Context<Self>) -> Self::Result {
        if msg.msg.starts_with("\\w") {
            if let Some(id_to) = msg.msg.split(' ').collect::<Vec<&str>>().get(1) {
                self.send_message(&msg.msg, id_to.parse::<i16>().unwrap());
            }
        } else {
            println!(
                "Server received: '{}' in room '{}' from: '{}'",
                &msg.msg, &msg.room_id, msg.id
            );
            self.rooms
                .get(&msg.room_id)
                .unwrap()
                .iter()
                .for_each(|client| {
                    self.send_message(format!("From server: {}", &msg.msg).as_str(), *client)
                });
        }
    }
}
