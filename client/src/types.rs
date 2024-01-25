use common::models::server_to_player_messages::{
    EgressChatMessage, GameCreatedMessage, GameJoinedMessage, GameStartedMessage,
    LeaderboardUpdateMessage, PlayerJoinedMessage, PlayerLeftMessage,
};
use leptos::{ReadSignal, WriteSignal};

use crate::models::notification::Notification;

pub type GameCreatedMessageSignal = (
    ReadSignal<Option<GameCreatedMessage>>,
    WriteSignal<Option<GameCreatedMessage>>,
);

pub type GameJoinedMessageSignal = (
    ReadSignal<Option<GameJoinedMessage>>,
    WriteSignal<Option<GameJoinedMessage>>,
);

pub type GameStartedMessageSignal = (
    ReadSignal<Option<GameStartedMessage>>,
    WriteSignal<Option<GameStartedMessage>>,
);

pub type PlayerJoinedMessageSignal = (
    ReadSignal<Option<PlayerJoinedMessage>>,
    WriteSignal<Option<PlayerJoinedMessage>>,
);

pub type PlayerLeftMessageSignal = (
    ReadSignal<Option<PlayerLeftMessage>>,
    WriteSignal<Option<PlayerLeftMessage>>,
);

pub type LeaderboardUpdateMessageSignal = (
    ReadSignal<Option<LeaderboardUpdateMessage>>,
    WriteSignal<Option<LeaderboardUpdateMessage>>,
);

pub type EgressChatMessageSignal = (
    ReadSignal<Option<EgressChatMessage>>,
    WriteSignal<Option<EgressChatMessage>>,
);

pub type NotificationSignal = (
    ReadSignal<Option<Notification>>,
    WriteSignal<Option<Notification>>,
);

pub type ShowGameSignal = (ReadSignal<bool>, WriteSignal<bool>);
