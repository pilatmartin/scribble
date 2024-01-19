#[derive(Clone)]
pub struct PlayerLeaderboardModel {
    pub name: String,
    pub score: u32,
    pub position: u16,
}

#[derive(Clone)]
pub struct PlayerChatMessageModel {
    pub name: String,
    pub message: String,
}
