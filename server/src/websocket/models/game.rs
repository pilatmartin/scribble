use std::collections::HashSet;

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
}
