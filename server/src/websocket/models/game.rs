use std::collections::HashSet;

use uuid::Uuid;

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

    pub fn send_message_to_all(&self, message: &str) {
        self.send_message_to_matching(message, |_| true);
    }

    pub fn send_message_to_all_but(&self, message: &str, player_id: &Uuid) {
        self.send_message_to_matching(message, |player| player.id != *player_id);
    }

    fn send_message_to_matching<P: Fn(&Player) -> bool>(&self, message: &str, predicate: P) {
        self.players
            .iter()
            .filter(|player| predicate(player))
            .for_each(|player| {
                Player::send_message(message, &player.mailbox);
            });
    }
}

#[derive(Eq, PartialEq)]
pub enum GameState {
    BeingCreated,
    Existing,
    NonExisting,
}
