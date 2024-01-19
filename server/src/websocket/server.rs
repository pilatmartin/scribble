use crate::websocket::models::game::GameState;
use crate::{
    constants::{DEFAULT_GAME_CODE, GAME_CODE_MAX, GAME_CODE_MIN},
    websocket::messages::{ClientActorMessage, Connect, Disconnect},
};
use actix::prelude::{Actor, Context, Handler};
use rand::Rng;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use uuid::Uuid;

use super::models::{game::Game, player::Player};

#[derive(Default)]
pub struct Server {
    games: HashMap<u16, Game>,
}

impl Server {
    fn send_message_to_all_in_game(&self, message: &str, game_code: u16) {
        let Some(game) = self.game_by_code(game_code) else {
            todo!()
            // TODO: Handle non-existent game error
        };
        game.send_message_to_all(message);
    }

    fn send_message_to_all_in_game_but(&self, message: &str, game_code: u16, player_id: &Uuid) {
        let Some(game) = self.game_by_code(game_code) else {
            todo!()
            // TODO: Handle non-existent game error
        };
        game.send_message_to_all_but(message, player_id);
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

    fn game_by_code(&self, game_code: u16) -> Option<&Game> {
        self.games.get(&game_code)
    }

    fn game_state(&self, game_code: u16) -> GameState {
        if game_code == DEFAULT_GAME_CODE {
            GameState::BeingCreated
        } else if self.games.get(&game_code).is_some() {
            GameState::Existing
        } else {
            GameState::NonExisting
        }
    }
}

impl Actor for Server {
    type Context = Context<Self>;
}

impl Handler<Disconnect> for Server {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _: &mut Context<Self>) {
        self.send_message_to_all_in_game_but(
            &format!("Player {} disconnected.", &msg.player_id),
            msg.game_code,
            &msg.player_id,
        );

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
        let game_state = self.game_state(msg.game_code);
        if game_state == GameState::BeingCreated {
            if let Some(game_code) = self.generate_game_code() {
                msg.game_code = game_code;
            } else {
                Player::send_message("Unable to generate game code :(", &msg.player_mailbox);
            }
        } else if game_state == GameState::NonExisting {
            todo!()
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

        self.send_message_to_all_in_game_but(
            &format!("Player {} just joined!", msg.player_id),
            msg.game_code,
            &msg.player_id,
        );

        Player::send_message(
            &format!("your id is {} in room {}", msg.player_id, msg.game_code),
            &msg.player_mailbox,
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

        self.send_message_to_all_in_game(&format!("From server: {}", &msg.msg), msg.game_code);
    }
}
