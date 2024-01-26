use std::time::Duration;

pub const SIGNAL_ACCESS_ERROR: &str = "Unable to access signal.";
pub const USERNAME_INPUT_ACCESS_ERROR: &str = "Unable to access 'username' input";
pub const GAME_CODE_INPUT_ACCESS_ERROR: &str = "Unable to access 'game code' input";
pub const NOTIFICATION_LENGTH: Duration = Duration::from_millis(5000);
pub const DEFAULT_ID: &str = "0";
pub const CANVAS_WIDTH: f64 = 800.0;
pub const CANVAS_HEIGHT: f64 = 600.0;
pub const DEFAULT_BRUSH_SIZE_PX: f64 = 8.0;
pub const DEFAULT_BRUSH_COLOR: &str = "black";
pub const PLAYER_MESSAGE_MAX_LENGTH: usize = 100;
