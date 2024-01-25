use common::models::{
    bidirectional_messages::CanvasUpdateMessage,
    server_to_player_messages::{
        EgressChatMessage, GameCreatedMessage, GameJoinedMessage, GameStartedMessage,
        LeaderboardUpdateMessage, PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use leptos::{ReadSignal, WriteSignal};

use crate::models::notification::Notification;

pub type Signal<T> = (ReadSignal<T>, WriteSignal<T>);

pub type GameCreatedMessageSignal = Signal<Option<GameCreatedMessage>>;

pub type GameJoinedMessageSignal = Signal<Option<GameJoinedMessage>>;

pub type GameStartedMessageSignal = Signal<Option<GameStartedMessage>>;

pub type PlayerJoinedMessageSignal = Signal<Option<PlayerJoinedMessage>>;

pub type PlayerLeftMessageSignal = Signal<Option<PlayerLeftMessage>>;

pub type LeaderboardUpdateMessageSignal = Signal<Option<LeaderboardUpdateMessage>>;

pub type CanvasUpdateMessageSignal = Signal<Option<CanvasUpdateMessage>>;

pub type EgressChatMessageSignal = Signal<Option<EgressChatMessage>>;

pub type NotificationSignal = Signal<Option<Notification>>;

pub type ShowGameSignal = Signal<bool>;
