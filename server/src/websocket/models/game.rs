use std::collections::HashSet;

use common::models::messages::player_to_server::IngressChatMessage;
use common::models::messages::server_to_player::EgressChatMessage;
use uuid::Uuid;

use super::messages::ServerToPlayerMessage;
use super::player::Player;

#[derive(Default, Debug)]
pub struct Game {
    pub code: u16,
    pub players: HashSet<Player>,
}

impl Game {
    pub fn new(code: u16) -> Self {
        Self {
            code,
            players: HashSet::new(),
        }
    }

    pub fn handle_chat_message(&self, from_id: Uuid, message: IngressChatMessage) {
        let Some(player) = self.get_player_by_id(from_id) else {
            return;
        };

        // TODO: Add guess handling

        self.send_message_to_all(&ServerToPlayerMessage::EgressChat(EgressChatMessage {
            id: Uuid::new_v4().to_string(),
            from: player.username.clone(),
            text: message.text,
        }))
    }

    pub fn send_message_to_all(&self, message: &ServerToPlayerMessage) {
        self.send_message_to_matching(message, |_| true);
    }

    pub fn send_message_to_all_but(&self, message: &ServerToPlayerMessage, player_id: &Uuid) {
        self.send_message_to_matching(message, |player| player.id != *player_id);
    }

    fn send_message_to_matching<P: Fn(&Player) -> bool>(
        &self,
        message: &ServerToPlayerMessage,
        predicate: P,
    ) {
        self.players
            .iter()
            .filter(|player| predicate(player))
            .for_each(|player| {
                Player::send_message(message, &player.mailbox);
            });
    }

    fn get_player_by_id(&self, player_id: Uuid) -> Option<&Player> {
        self.players.iter().find(|&player| player.id == player_id)
    }
}

#[derive(Eq, PartialEq)]
pub enum GameState {
    BeingCreated,
    Existing,
    NonExisting,
}
