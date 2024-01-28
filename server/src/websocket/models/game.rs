use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use common::models::messages::player_to_server::{IngressChatMessage, WordPickedMessage};
use common::models::messages::server_to_player::{
    EgressChatMessage, GuessResult, PickWordMessage, TurnStartMessage,
};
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
    pub current_word: Option<String>,
    pub correct_guessers: HashSet<Uuid>,
    pub drawer_id: Option<Uuid>,
}

impl Game {
    pub fn new(code: u16) -> Self {
        Self {
            code,
            players: Vec::new(),
            round: 1,
            current_word: None,
            correct_guessers: HashSet::new(),
            drawer_id: None,
        }
    }

    pub fn handle_chat_message(&mut self, from_id: Uuid, message: IngressChatMessage) {
        let Some(player) = self.get_player_by_id(from_id) else {
            return;
        };

        match self.guess_state(&message.text) {
            GuessResult::Correct => {
                if self.correct_guessers.contains(&from_id) {
                    Player::send_message(
                        &ServerToPlayerMessage::EgressChat(EgressChatMessage {
                            id: Uuid::new_v4().to_string(),
                            from: player.username.clone(),
                            text: "You have already guessed correctly!".to_string(),
                            guess_result: GuessResult::Correct,
                        }),
                        &player.mailbox,
                    );
                    return;
                }

                Player::send_message(
                    &ServerToPlayerMessage::EgressChat(EgressChatMessage {
                        id: Uuid::new_v4().to_string(),
                        from: player.username.clone(),
                        text: "Your guess is correct!".to_string(),
                        guess_result: GuessResult::Correct,
                    }),
                    &player.mailbox,
                );
                self.send_message_to_all_but(
                    &ServerToPlayerMessage::EgressChat(EgressChatMessage {
                        id: Uuid::new_v4().to_string(),
                        from: player.username.clone(),
                        text: format!("{} guessed correctly!", player.username),
                        guess_result: GuessResult::Correct,
                    }),
                    &from_id,
                );
                self.correct_guessers.insert(from_id);
                // TODO: Handle score increase
            }
            GuessResult::AlmostCorrect => Player::send_message(
                &ServerToPlayerMessage::EgressChat(EgressChatMessage {
                    id: Uuid::new_v4().to_string(),
                    from: player.username.clone(),
                    text: "Your guess was almost correct, try again".to_string(),
                    guess_result: GuessResult::AlmostCorrect,
                }),
                &player.mailbox,
            ),
            GuessResult::Incorrect => {
                self.send_message_to_all(&ServerToPlayerMessage::EgressChat(EgressChatMessage {
                    id: Uuid::new_v4().to_string(),
                    from: player.username.clone(),
                    text: message.text,
                    guess_result: GuessResult::Incorrect,
                }));
            }
        }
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

        self.drawer_id = Some(drawer.id);

        self.send_message_to_all_but(
            &ServerToPlayerMessage::PickWord(PickWordMessage { words: None }),
            &self.drawer_id.unwrap(),
        );
    }

    pub fn handle_word_picked(&mut self, message: WordPickedMessage) {
        self.current_word = Some(message.clone().word);

        self.send_message_to_matching(
            &ServerToPlayerMessage::TurnStart(TurnStartMessage {
                word: message.clone().word,
                drawing: true,
                round: self.round,
            }),
            |player| player.id == self.drawer_id.unwrap(),
        );

        self.send_message_to_all_but(
            &ServerToPlayerMessage::TurnStart(TurnStartMessage {
                word: message.word,
                drawing: false,
                round: self.round,
            }),
            &self.drawer_id.unwrap(),
        );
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

    fn guess_state(&self, guessed_word: &str) -> GuessResult {
        match &self.current_word {
            Some(correct_word) => {
                if guessed_word.to_lowercase() == correct_word.to_lowercase() {
                    return GuessResult::Correct;
                }

                if (guessed_word.len() as i32 - correct_word.len() as i32).abs() > 1 {
                    return GuessResult::Incorrect;
                }

                let matched_letters = guessed_word
                    .chars()
                    .zip(correct_word.chars())
                    .map(|(guessed, correct)| usize::from(guessed == correct))
                    .sum::<usize>();
                // At least 80% matched letters => correct guess
                // matched_letters / word's length >= 8 / 10 <==> matched_letters * 10 >= 8 * word's length
                if matched_letters * 10 >= correct_word.len() * 8 {
                    GuessResult::AlmostCorrect
                } else {
                    GuessResult::Incorrect
                }
            }
            None => GuessResult::Incorrect,
        }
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
