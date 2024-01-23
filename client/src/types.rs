use common::models::server_to_player_messages::{
    GameCreatedMessage, GameJoinedMessage, GameStartedMessage, PlayerJoinedMessage,
    PlayerLeftMessage,
};
use leptos::{ReadSignal, WriteSignal};

pub type PlayerLeftMessageSignal = (
    ReadSignal<Option<PlayerLeftMessage>>,
    WriteSignal<Option<PlayerLeftMessage>>,
);

pub type ConnectionError = String;
pub type ConnectionErrorSignal = (
    ReadSignal<Option<ConnectionError>>,
    WriteSignal<Option<ConnectionError>>,
);

pub type GameCreatedMessageSignal = (
    ReadSignal<Option<GameCreatedMessage>>,
    WriteSignal<Option<GameCreatedMessage>>,
);

pub type GameJoinedMessageSignal = (
    ReadSignal<Option<GameJoinedMessage>>,
    WriteSignal<Option<GameJoinedMessage>>,
);

pub type PlayerJoinedMessageSignal = (
    ReadSignal<Option<PlayerJoinedMessage>>,
    WriteSignal<Option<PlayerJoinedMessage>>,
);

pub type ErrorMessage = String;
pub type ErrorMessageSignal = (
    ReadSignal<Option<ErrorMessage>>,
    WriteSignal<Option<ErrorMessage>>,
);

pub type GameStartedMessageSignal = (
    ReadSignal<Option<GameStartedMessage>>,
    WriteSignal<Option<GameStartedMessage>>,
);
