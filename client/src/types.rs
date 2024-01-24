use common::models::{
    player_to_server_messages::CanvasUpdateMessage,
    server_to_player_messages::{
        GameCreatedMessage, GameJoinedMessage, GameStartedMessage, LeaderboardUpdateMessage,
        PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use leptos::{ReadSignal, WriteSignal};

pub type Signal<T> = (ReadSignal<T>, WriteSignal<T>);

pub type GameCreatedMessageSignal = Signal<Option<GameCreatedMessage>>;

pub type GameJoinedMessageSignal = Signal<Option<GameJoinedMessage>>;

pub type GameStartedMessageSignal = Signal<Option<GameStartedMessage>>;

pub type PlayerJoinedMessageSignal = Signal<Option<PlayerJoinedMessage>>;

pub type PlayerLeftMessageSignal = Signal<Option<PlayerLeftMessage>>;

pub type LeaderboardUpdateMessageSignal = Signal<Option<LeaderboardUpdateMessage>>;

pub type CanvasUpdateMessageSignal = Signal<Option<CanvasUpdateMessage>>;

pub type ConnectionError = String;
pub type ConnectionErrorSignal = Signal<Option<ConnectionError>>;

pub type ErrorMessage = String;
pub type ErrorMessageSignal = Signal<Option<ErrorMessage>>;
