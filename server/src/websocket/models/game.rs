use std::collections::{BTreeSet, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::time::Instant;

use common::models::messages::player_to_server::{IngressChatMessage, WordPickedMessage};
use common::models::messages::server_to_player::{
    EgressChatMessage, GameEndedMessage, GuessResult, LeaderboardUpdateMessage, PickWordMessage,
    TurnStartMessage,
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
    pub turn_start: Option<Instant>,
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
            turn_start: None,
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
                        text: "guessed correctly!".to_string(),
                        guess_result: GuessResult::Correct,
                    }),
                    &from_id,
                );

                self.correct_guessers.insert(from_id);
                let p_count = self.players.len() as u64;
                let g_count = self.correct_guessers.len() as u64;
                let guesser_points = self.seconds_remaining() + p_count - 2 - g_count;
                self.increase_points_to_player_by_id(guesser_points, from_id);

                // TODO: Remove this
                let players = self.compute_leaderboard();
                println!("*****computed players:");
                players
                    .iter()
                    .for_each(|p| println!("{}: {}", p.name, p.score));
                // TODO: Until here

                self.send_message_to_all(&ServerToPlayerMessage::LeaderboardUpdate(
                    LeaderboardUpdateMessage {
                        players: self.compute_leaderboard(),
                    },
                ));

                if self.correct_guessers.len() == self.players.len() - 1 {
                    self.handle_end_turn();
                }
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
        self.turn_start = Some(Instant::now());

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
        let p_count = self.players.len() as u64;
        let g_count = self.correct_guessers.len() as u64;

        let drawer_points = DRAWER_MAX_POINTS as u64 * (g_count / (p_count - 1));
        self.increase_points_to_player_by_id(drawer_points, self.drawer_id.unwrap());

        // TODO: Remove this
        let players = self.compute_leaderboard();
        println!("*****computed players:");
        players
            .iter()
            .for_each(|p| println!("{}: {}", p.name, p.score));
        // TODO: Until here

        self.send_message_to_all(&ServerToPlayerMessage::LeaderboardUpdate(
            LeaderboardUpdateMessage {
                players: self.compute_leaderboard(),
            },
        ));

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
                PlayerLeaderboardModel::new(
                    player.id.to_string(),
                    player.clone().username,
                    player.points,
                    self.position_of(player.id),
                )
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
        self.players.iter().find(|player| player.id == player_id)
    }

    fn increase_points_to_player_by_id(&mut self, points_to_add: u64, player_id: Uuid) {
        self.players
            .iter_mut()
            .find(|player| player.id == player_id)
            .unwrap()
            .points += points_to_add;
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
        self.correct_guessers = HashSet::new();
        self.turn_start = None;
        // TODO clear necessary stuff
    }

    pub fn compute_leaderboard(&self) -> Vec<PlayerLeaderboardModel> {
        self.players
            .iter()
            .map(|player| {
                PlayerLeaderboardModel::new(
                    player.id.to_string(),
                    player.username.clone(),
                    player.points,
                    self.position_of(player.id),
                )
            })
            .collect()
    }

    fn position_of(&self, player_id: Uuid) -> u16 {
        let player_points = match self.get_player_by_id(player_id) {
            Some(player) => player.points,
            None => 0,
        };

        let mut players = self.players.clone();
        players.sort_by(|a, b| b.points.cmp(&a.points));

        (players
            .iter()
            .position(|p| p.points == player_points)
            .unwrap_or_default()
            + 1) as u16
    }

    fn seconds_remaining(&self) -> u64 {
        let seconds_since_start = Instant::now()
            .duration_since(self.turn_start.unwrap())
            .as_secs();
        if seconds_since_start > DRAWER_MAX_POINTS as u64 {
            0
        } else {
            DRAWER_MAX_POINTS as u64 - seconds_since_start
        }
    }
}

#[derive(Eq, PartialEq)]
pub enum GameState {
    BeingCreated,
    Existing,
    NonExisting,
}
