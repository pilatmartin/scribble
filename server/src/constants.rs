use std::{time::Duration, vec};

// Game code
pub const GAME_CODE_MIN: u16 = 1000;
pub const GAME_CODE_MAX: u16 = 9999;
pub const DEFAULT_GAME_CODE: u16 = 0;

// Web socket connection
pub const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
pub const CLIENT_TIMEOUT: Duration = Duration::from_secs(10);

// Game
pub const WORD_AMOUNT: usize = 3;
pub const WORD_LIST_PATH: &str = "./assets/words.txt";
pub const FALLBACK_WORDS: &[&str] = &["cat", "mexico", "taxi", "headphones", "micro", "usb"];
