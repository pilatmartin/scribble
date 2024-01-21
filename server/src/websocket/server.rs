use crate::constants::{DEFAULT_GAME_CODE, GAME_CODE_MAX, GAME_CODE_MIN};
use crate::websocket::models::game::GameState;
use actix::prelude::{Actor, Context, Handler};
use common::models::server_to_player_messages::ServerDebugMessage;
use rand::Rng;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::thread::{sleep, spawn};
use std::time::Duration;
use uuid::Uuid;

use super::models::connection_to_server_messages::{
    Connect, Disconnect, PlayerToServerMessageWrapper,
};
use super::models::messages::PlayerToServerMessage;
use super::models::messages::ServerToPlayerMessage;
use super::models::{game::Game, player::Player};

#[derive(Default)]
pub struct Server {
    games: HashMap<u16, Game>,
}

impl Server {
    fn send_message_to_all_in_game(&self, message: &ServerToPlayerMessage, game_code: u16) {
        let Some(game) = self.game_by_code(game_code) else {
            todo!()
            // TODO: Handle non-existent game error
        };
        game.send_message_to_all(message);
    }

    fn send_message_to_all_in_game_but(
        &self,
        message: &ServerToPlayerMessage,
        game_code: u16,
        player_id: &Uuid,
    ) {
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
        println!("Disconnect");
        self.send_message_to_all_in_game_but(
            &ServerToPlayerMessage::Debug(ServerDebugMessage {
                text: format!("Player {} disconnected.", &msg.username),
            }),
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
    type Result = Option<u16>;

    fn handle(&mut self, mut msg: Connect, _: &mut Context<Self>) -> Self::Result {
        let game_state = self.game_state(msg.game_code);
        if game_state == GameState::BeingCreated {
            if let Some(game_code) = self.generate_game_code() {
                msg.game_code = game_code;
            } else {
                Player::send_message(
                    &ServerToPlayerMessage::Error("Unable to generate game code :(".to_string()),
                    &msg.player_mailbox,
                );
                return None;
            }
        } else if game_state == GameState::NonExisting {
            Player::send_message(
                &ServerToPlayerMessage::Error(format!(
                    "Game with code {} does not exist",
                    &msg.game_code
                )),
                &msg.player_mailbox,
            );
            return None;
        }

        if let Entry::Vacant(e) = self.games.entry(msg.game_code) {
            e.insert(Game::new(msg.game_code));
        }

        let new_player = Player::new(
            msg.player_id,
            msg.player_mailbox.clone(),
            msg.username.clone(),
        );

        self.games
            .get_mut(&msg.game_code)
            .unwrap()
            .players
            .insert(new_player);

        self.send_message_to_all_in_game_but(
            &ServerToPlayerMessage::Debug(ServerDebugMessage {
                text: format!("Player {} just joined!", msg.username.clone()),
            }),
            msg.game_code,
            &msg.player_id,
        );

        Player::send_message(
            &ServerToPlayerMessage::Debug(ServerDebugMessage {
                text: format!(
                    "Your username is {} in room {}",
                    msg.username, msg.game_code
                ),
            }),
            &msg.player_mailbox,
        );

        Some(msg.game_code)
    }
}

impl Handler<PlayerToServerMessageWrapper> for Server {
    type Result = ();

    fn handle(
        &mut self,
        player_message_wrapper: PlayerToServerMessageWrapper,
        _ctx: &mut Context<Self>,
    ) -> Self::Result {
        match player_message_wrapper.player_message {
            PlayerToServerMessage::Debug(debug_message) => {
                println!(
                    "Server received debug message: '{}' in game '{}' from '{}'",
                    debug_message.text,
                    player_message_wrapper.game_code,
                    player_message_wrapper.player_id
                );

                self.send_message_to_all_in_game(
                    &ServerToPlayerMessage::Debug(ServerDebugMessage {
                        text: format!("From server: {}", debug_message.text),
                    }),
                    player_message_wrapper.game_code,
                );
            }
        }
    }
}
