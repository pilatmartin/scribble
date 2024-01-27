use common::models::messages::{
    bidirectional::CanvasUpdateMessage,
    player_to_server::WordPickedMessage,
    server_to_player::{
        EgressChatMessage, GameCreatedMessage, GameJoinedMessage, LeaderboardUpdateMessage,
        PickWordMessage, PlayerJoinedMessage, PlayerLeftMessage,
    },
};
use leptos::{ReadSignal, WriteSignal};

use crate::models::notification::Notification;

pub type Signal<T> = (ReadSignal<T>, WriteSignal<T>);

pub type GameCreatedMessageSignal = Signal<Option<GameCreatedMessage>>;

pub type GameJoinedMessageSignal = Signal<Option<GameJoinedMessage>>;

pub type PickWordMessageSignal = Signal<Option<PickWordMessage>>;

pub type PlayerJoinedMessageSignal = Signal<Option<PlayerJoinedMessage>>;

pub type PlayerLeftMessageSignal = Signal<Option<PlayerLeftMessage>>;

pub type LeaderboardUpdateMessageSignal = Signal<Option<LeaderboardUpdateMessage>>;

pub type CanvasUpdateMessageSignal = Signal<Option<CanvasUpdateMessage>>;

pub type EgressChatMessageSignal = Signal<Option<EgressChatMessage>>;

pub type WordPickedMessageSignal = Signal<Option<WordPickedMessage>>;

pub type NotificationSignal = Signal<Option<Notification>>;

pub type ShowGameSignal = Signal<bool>;
