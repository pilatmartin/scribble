use crate::{
    constants::{DEFAULT_GAME_CODE, GAME_CODE_MAX, GAME_CODE_MIN},
    websocket::messages::{ClientActorMessage, Connect, Disconnect, WsMessage},
};
use actix::prelude::{Actor, Context, Handler, Recipient};
use rand::Rng;
use std::collections::hash_map::Entry;
use std::collections::HashMap;

use super::models::{game::Game, player::Player};

#[derive(Default)]
pub struct Server {
    games: HashMap<u16, Game>,
}

impl Server {
    fn send_message(&self, message: &str, recipient_player_mailbox: Recipient<WsMessage>) {
        let _ = recipient_player_mailbox.do_send(WsMessage(message.to_owned()));
    }

    fn generate_game_code(&self) -> Option<u16> {
        let mut counter = 1;
        let mut generator = rand::thread_rng();
        let mut generated_room_code = generator.gen_range(GAME_CODE_MIN..=GAME_CODE_MAX);

        while self.games.iter().any(|game| *game.0 == generated_room_code) {
            if counter >= 3 {
                return None;
            }

            generated_room_code = generator.gen_range(GAME_CODE_MIN..=GAME_CODE_MAX);
            counter += 1;
        }

        Some(generated_room_code)
    }
}

impl Actor for Server {
    type Context = Context<Self>;
}

impl Handler<Disconnect> for Server {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _: &mut Context<Self>) {
        self.games
            .get(&msg.game_code)
            .unwrap()
            .players
            .iter()
            .filter(|player| player.id != msg.player_id)
            .for_each(|player| {
                self.send_message(
                    &format!("Player {} disconnected.", &msg.player_id),
                    player.mailbox.clone(),
                )
            });

        if let Some(game) = self.games.get_mut(&msg.game_code) {
            if game.players.len() > 1 {
                game.players.retain(|player| player.id != msg.player_id);
            } else {
                //only one in the lobby, remove it entirely
                self.games.remove(&msg.game_code);
            }
        }
    }
}

impl Handler<Connect> for Server {
    type Result = ();

    fn handle(&mut self, mut msg: Connect, _: &mut Context<Self>) -> Self::Result {
        if msg.game_code == DEFAULT_GAME_CODE {
            if let Some(game_code) = self.generate_game_code() {
                msg.game_code = game_code;
            } else {
                self.send_message(
                    "Unable to generate game code :(",
                    msg.player_mailbox.clone(),
                );
            }
        } else {
            // TODO: handle joining non-existent room
        }

        if let Entry::Vacant(e) = self.games.entry(msg.game_code) {
            e.insert(Game::new(msg.game_code));
        }

        let new_player = Player::new(msg.player_id, msg.player_mailbox.clone());

        self.games
            .get_mut(&msg.game_code)
            .unwrap()
            .players
            .insert(new_player);

        self.games
            .get(&msg.game_code)
            .unwrap()
            .players
            .iter()
            .filter(|player| player.id != msg.player_id)
            .for_each(|player| {
                self.send_message(
                    &format!("Player {} just joined!", msg.player_id),
                    player.mailbox.clone(),
                )
            });

        self.send_message(
            &format!("your id is {} in room {}", msg.player_id, msg.game_code),
            msg.player_mailbox,
        );
    }
}

impl Handler<ClientActorMessage> for Server {
    type Result = ();

    fn handle(&mut self, msg: ClientActorMessage, _ctx: &mut Context<Self>) -> Self::Result {
        println!(
            "Server received: '{}' in game '{}' from: '{}'",
            &msg.msg, &msg.game_code, msg.player_id
        );

        self.games
            .get(&msg.game_code)
            .unwrap()
            .players
            .iter()
            .for_each(|player| {
                self.send_message(
                    format!("From server: {}", &msg.msg).as_str(),
                    player.mailbox.clone(),
                )
            });
    }
}
