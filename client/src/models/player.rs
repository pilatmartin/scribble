#[derive(Clone)]
pub struct PlayerLeaderboardModel {
    pub name: String,
    pub score: u32,
    pub position: u16,
}

#[derive(Clone, Debug)]
pub struct PlayerChatMessageModel {
    pub id: String,
    pub name: String,
    pub message: String,
}
