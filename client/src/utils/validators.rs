pub fn validate_game_code(game_code: String) -> Option<String> {
    let error_required = Some("Game code is required!".to_string());
    let error_format = Some("Invalid game code!".to_string());

    if game_code.is_empty() {
        return error_required;
    }

    let Ok(game_code) = game_code.parse::<u16>() else {
        return error_format;
    };

    if !(1000..=9999).contains(&game_code) {
        return error_format;
    }

    None
}

pub fn validate_username(username: String) -> Option<String> {
    if username.is_empty() {
        return Some("Username is required!".to_string());
    }

    None
}
