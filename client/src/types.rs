use common::models::messages::{
    bidirectional::CanvasUpdateMessage,
    server_to_player::{
        EgressChatMessage, GameCreatedMessage, GameEndedMessage, GameJoinedMessage,
        LeaderboardUpdateMessage, PickWordMessage, PlayerJoinedMessage, PlayerLeftMessage,
        TurnStartMessage,
    },
};
use leptos::{ReadSignal, WriteSignal};

use crate::models::notification::Notification;

pub type Signal<T> = (ReadSignal<T>, WriteSignal<T>);

pub type GameCreatedMessageSignal = Signal<Option<GameCreatedMessage>>;

pub type GameJoinedMessageSignal = Signal<Option<GameJoinedMessage>>;

pub type GameEndedMessageSignal = Signal<Option<GameEndedMessage>>;

pub type PickWordMessageSignal = Signal<Option<PickWordMessage>>;

pub type TurnStartMessageSignal = Signal<Option<TurnStartMessage>>;

pub type PlayerJoinedMessageSignal = Signal<Option<PlayerJoinedMessage>>;

pub type PlayerLeftMessageSignal = Signal<Option<PlayerLeftMessage>>;

pub type LeaderboardUpdateMessageSignal = Signal<Option<LeaderboardUpdateMessage>>;

pub type CanvasUpdateMessageSignal = Signal<Option<CanvasUpdateMessage>>;

pub type EgressChatMessageSignal = Signal<Option<EgressChatMessage>>;

pub type NotificationSignal = Signal<Option<Notification>>;

pub type ShowGameSignal = Signal<bool>;
