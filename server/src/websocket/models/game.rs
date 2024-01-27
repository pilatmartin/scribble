use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use common::models::messages::player_to_server::{IngressChatMessage, WordPickedMessage};
use common::models::messages::server_to_player::{EgressChatMessage, PickWordMessage};
use rand::seq::{IteratorRandom, SliceRandom};
use uuid::Uuid;

use crate::constants::{FALLBACK_WORDS, WORD_AMOUNT, WORD_LIST_PATH};

use super::messages::ServerToPlayerMessage;
use super::player::Player;

#[derive(Default, Debug)]
pub struct Game {
    pub code: u16,
    pub players: Vec<Player>,
    pub round: u8,
}

impl Game {
    pub fn new(code: u16) -> Self {
        Self {
            code,
            players: Vec::new(),
            round: 1,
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

    pub fn handle_start_game(&mut self) {
        self.handle_turn_start();
    }

    pub fn handle_turn_start(&mut self) {
        let words = self.pick_words();
        let drawer = self.pick_drawer();
        drawer.drawing_counter += 1;

        Player::send_message(
            &ServerToPlayerMessage::PickWord(PickWordMessage { words: Some(words) }),
            &drawer.mailbox,
        );

        let drawer_id = drawer.id;

        self.send_message_to_all_but(
            &ServerToPlayerMessage::PickWord(PickWordMessage { words: None }),
            &drawer_id,
        );
    }

    pub fn handle_word_picked(&mut self, drawer_id: Uuid, message: WordPickedMessage) {
        // TODO: Implement start of the turn

        dbg!("Word picked", drawer_id, message.word);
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

    fn pick_drawer(&mut self) -> &mut Player {
        self.players
            .iter_mut()
            .filter(|player| player.drawing_counter == self.round - 1)
            .choose(&mut rand::thread_rng())
            .unwrap() // TODO: Remove unwrap
    }

    fn get_player_by_id(&self, player_id: Uuid) -> Option<&Player> {
        self.players.iter().find(|&player| player.id == player_id)
    }

    fn pick_words(&mut self) -> Vec<String> {
        let path = Path::new(WORD_LIST_PATH);
        let file = File::open(path);

        if let Ok(file) = file {
            let reader = BufReader::new(file);
            let words: Vec<String> = reader
                .lines()
                .map_while(Result::ok)
                .choose_multiple(&mut rand::thread_rng(), WORD_AMOUNT);

            return words;
        }

        // In case reading file does not work
        let words: Vec<String> = FALLBACK_WORDS
            .choose_multiple(&mut rand::thread_rng(), WORD_AMOUNT)
            .map(|word| word.to_string())
            .collect();

        words
    }
}

#[derive(Eq, PartialEq)]
pub enum GameState {
    BeingCreated,
    Existing,
    NonExisting,
}
