use crate::constants::{DEFAULT_GAME_CODE, GAME_CODE_MAX, GAME_CODE_MIN};
use crate::websocket::models::game::GameState;
use actix::prelude::{Actor, Context, Handler};
use actix_web_actors::ws::{CloseCode, CloseReason};
use common::models::messages::server_to_player::{
    GameCreatedMessage, GameJoinedMessage, LeaderboardUpdateMessage, PlayerJoinedMessage,
    PlayerLeftMessage,
};
use common::models::player::PlayerLeaderboardModel;
use rand::Rng;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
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
    fn send_message_to_all_in_game(&mut self, message: &ServerToPlayerMessage, game_code: u16) {
        if let Some(game) = self.game_by_code(game_code) {
            game.send_message_to_all(message);
        }
    }

    fn send_message_to_all_in_game_but(
        &mut self,
        message: &ServerToPlayerMessage,
        game_code: u16,
        player_id: &Uuid,
    ) {
        if let Some(game) = self.game_by_code(game_code) {
            game.send_message_to_all_but(message, player_id);
        }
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

    fn game_by_code(&mut self, game_code: u16) -> Option<&mut Game> {
        self.games.get_mut(&game_code)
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
            &ServerToPlayerMessage::PlayerLeft(PlayerLeftMessage {
                id: Uuid::new_v4().to_string(),
                username: msg.username.clone(),
            }),
            msg.game_code,
            &msg.player_id,
        );

        if let Some(game) = self.games.get_mut(&msg.game_code) {
            if game.players.len() > 1 {
                game.players.retain(|player| player.id != msg.player_id);

                let players = game
                    .players
                    .iter()
                    .map(|player| {
                        PlayerLeaderboardModel::new(player.id.to_string(), player.clone().username)
                    })
                    .collect();

                self.send_message_to_all_in_game(
                    &ServerToPlayerMessage::LeaderboardUpdate(LeaderboardUpdateMessage { players }),
                    msg.game_code,
                )
            } else {
                //only one in the lobby, remove it entirely
                self.games.remove(&msg.game_code);
            }
        }
    }
}

impl Handler<Connect> for Server {
    type Result = Result<u16, CloseReason>;

    fn handle(&mut self, mut msg: Connect, _: &mut Context<Self>) -> Self::Result {
        let game_state = self.game_state(msg.game_code);
        let is_create = msg.game_code == DEFAULT_GAME_CODE;
        if game_state == GameState::BeingCreated {
            if let Some(game_code) = self.generate_game_code() {
                msg.game_code = game_code;
            } else {
                return Err(CloseReason {
                    code: CloseCode::Error,
                    description: Some("Unable to generate game code.".to_string()),
                });
            }
        } else if game_state == GameState::NonExisting {
            return Err(CloseReason {
                code: CloseCode::Invalid,
                description: Some(format!("Game with code {} does not exist.", msg.game_code)),
            });
        }

        if let Entry::Vacant(e) = self.games.entry(msg.game_code) {
            e.insert(Game::new(msg.game_code));
        }

        let new_player = Player::new(
            msg.player_id,
            msg.player_mailbox.clone(),
            msg.username.clone(),
        );

        if let Some(game) = self.games.get_mut(&msg.game_code) {
            if game.players.is_empty() {
                game.creator = Some(new_player.clone());
            }
            game.players.push(new_player);

            let players = game
                .players
                .iter()
                .map(|player| {
                    PlayerLeaderboardModel::new(player.id.to_string(), player.clone().username)
                })
                .collect();

            self.send_message_to_all_in_game(
                &ServerToPlayerMessage::PlayerJoined(PlayerJoinedMessage {
                    id: Uuid::new_v4().to_string(),
                    player_id: msg.player_id.to_string(),
                    username: msg.username.clone(),
                }),
                msg.game_code,
            );

            self.send_message_to_all_in_game(
                &ServerToPlayerMessage::LeaderboardUpdate(LeaderboardUpdateMessage { players }),
                msg.game_code,
            );
        }

        if is_create {
            Player::send_message(
                &ServerToPlayerMessage::GameCreated(GameCreatedMessage {
                    game_code: msg.game_code,
                }),
                &msg.player_mailbox,
            );
        } else {
            Player::send_message(
                &ServerToPlayerMessage::GameJoined(GameJoinedMessage {
                    game_code: msg.game_code,
                }),
                &msg.player_mailbox,
            );
        }

        Ok(msg.game_code)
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
            PlayerToServerMessage::StartGame(_) => {
                if let Some(game) = self.game_by_code(player_message_wrapper.game_code) {
                    game.handle_start_game();
                }
            }
            PlayerToServerMessage::CanvasUpdate(message) => {
                self.send_message_to_all_in_game_but(
                    &ServerToPlayerMessage::CanvasUpdate(message),
                    player_message_wrapper.game_code,
                    &player_message_wrapper.player_id,
                );
            }
            PlayerToServerMessage::IngressChat(ingress_chat_message) => {
                if let Some(game) = self.game_by_code(player_message_wrapper.game_code) {
                    game.handle_chat_message(
                        player_message_wrapper.player_id,
                        ingress_chat_message,
                    );
                }
            }
            PlayerToServerMessage::WordPicked(message) => {
                if let Some(game) = self.game_by_code(player_message_wrapper.game_code) {
                    game.handle_word_picked(message);
                }
            }
            PlayerToServerMessage::EndTurn(_) => {
                if let Some(game) = self.game_by_code(player_message_wrapper.game_code) {
                    game.handle_end_turn();
                }
            }
        }
    }
}
