use std::time::Duration;

pub const SIGNAL_ACCESS_ERROR: &str = "Unable to access signal.";
pub const USERNAME_INPUT_ACCESS_ERROR: &str = "Unable to access 'username' input";
pub const GAME_CODE_INPUT_ACCESS_ERROR: &str = "Unable to access 'game code' input";
pub const CHAT_INPUT_ACCESS_ERROR: &str = "Unable to access 'chat' input";

// Notification
pub const NOTIFICATION_LENGTH: Duration = Duration::from_secs(5);

// Leaderboard
pub const DEFAULT_ID: &str = "0";

// Canvas
pub const CANVAS_WIDTH: f64 = 800.0;
pub const CANVAS_HEIGHT: f64 = 600.0;
pub const DEFAULT_BRUSH_SIZE_PX: f64 = 8.0;
pub const DEFAULT_BRUSH_COLOR: &str = "black";
pub const CANVAS_PIXEL_BUFFER_SIZE: usize = 10;

// Chat
pub const PLAYER_MESSAGE_MAX_LENGTH: usize = 100;

// GameHeader
pub const TURN_DURATION: Duration = Duration::from_secs(90);

// Overlay
pub const WAIT_OR_START_TEXT: &str = "Wait for players or start the game!";
pub const WAIT_FOR_START_TEXT: &str = "Wait until the creator starts the game!";
pub const START_GAME_TEXT: &str = "Start game";
pub const PICK_WORD_TEXT: &str = "Pick a word to draw!";
pub const WAIT_FOR_DRAWER_TEXT: &str = "Wait for the drawer to pick a word!";
pub const LEADERBOARD_TEXT: &str = "Leaderboard";
