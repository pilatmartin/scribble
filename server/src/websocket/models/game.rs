use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use common::models::messages::player_to_server::{IngressChatMessage, WordPickedMessage};
use common::models::messages::server_to_player::{
    EgressChatMessage, GameEndedMessage, GuessResult, PickWordMessage, TurnStartMessage,
};
use common::models::player::PlayerLeaderboardModel;
use rand::seq::{IteratorRandom, SliceRandom};
use uuid::Uuid;

use crate::constants::{DRAWER_MAX_POINTS, FALLBACK_WORDS, MAX_ROUND, WORD_AMOUNT, WORD_LIST_PATH};

use super::messages::ServerToPlayerMessage;
use super::player::Player;

#[derive(Default, Debug)]
pub struct Game {
    pub code: u16,
    pub creator: Option<Player>,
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
            creator: None,
            players: Vec::new(),
            round: 1,
            current_word: None,
            correct_guessers: HashSet::new(),
            drawer_id: None,
        }
    }

    pub fn handle_chat_message(&self, from_id: Uuid, message: IngressChatMessage) {
        let Some(player) = self.get_player_by_id(from_id) else {
            return;
        };
        let non_existent_player_id_message: &str = &format!("Cannot find player with id={from_id}");

        match self.guess_state(&message.text) {
            GuessResult::Correct => Player::send_message(
                &ServerToPlayerMessage::EgressChat(EgressChatMessage {
                    id: Uuid::new_v4().to_string(),
                    from: player.username.clone(),
                    text: "Your guess was correct!".to_string(),
                    guess_result: GuessResult::Correct,
                }),
                &self
                    .get_player_by_id(from_id)
                    .expect(non_existent_player_id_message)
                    .mailbox,
            ),
            GuessResult::AlmostCorrect => Player::send_message(
                &ServerToPlayerMessage::EgressChat(EgressChatMessage {
                    id: Uuid::new_v4().to_string(),
                    from: player.username.clone(),
                    text: "Your guess was almost correct, try again".to_string(),
                    guess_result: GuessResult::AlmostCorrect,
                }),
                &self
                    .get_player_by_id(from_id)
                    .expect(non_existent_player_id_message)
                    .mailbox,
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
        self.clear_state();
        self.handle_start_turn();
    }

    pub fn handle_start_turn(&mut self) {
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

    pub fn handle_end_turn(&mut self) {
        let drawers_count = self
            .players
            .iter()
            .filter(|player| player.drawing_counter == self.round)
            .count();

        let round_ended = drawers_count == self.players.len();
        let game_ended = round_ended && self.round == MAX_ROUND;

        // Calculate drawer points before state reset
        if round_ended {
            let p_count = self.players.len();
            let g_count = self.correct_guessers.len();

            let _drawer_points = DRAWER_MAX_POINTS * (g_count / (p_count - 1));
            // TODO: Save drawer points
        }

        self.correct_guessers = HashSet::new();
        self.current_word = None;
        self.drawer_id = None;

        if game_ended {
            self.handle_game_end();
            return;
        } else if round_ended {
            self.round += 1;
        }

        self.handle_start_turn();
    }

    fn handle_game_end(&self) {
        let creator = self
            .creator
            .clone()
            .expect("Creator must be defined otherwise game does not exist.");

        let players: Vec<_> = self
            .players
            .iter()
            .map(|player| {
                PlayerLeaderboardModel::new(player.id.to_string(), player.clone().username)
            })
            .collect();

        self.send_message_to_all_but(
            &ServerToPlayerMessage::GameEnded(GameEndedMessage {
                players: players.clone(),
                can_start: false,
            }),
            &creator.id,
        );

        self.send_message_to_matching(
            &ServerToPlayerMessage::GameEnded(GameEndedMessage {
                players,
                can_start: true,
            }),
            |player| player.id == creator.id,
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

    fn clear_state(&mut self) {
        self.round = 1;
        self.current_word = None;
        self.players
            .iter_mut()
            .for_each(|player| player.drawing_counter = 0);
        // TODO clear necessary stuff
    }
}

#[derive(Eq, PartialEq)]
pub enum GameState {
    BeingCreated,
    Existing,
    NonExisting,
}
