use dotenvy;
use futures::{stream::SplitSink, SinkExt, StreamExt};
use leptos::{logging, spawn_local, use_context};
use log::warn;
use reqwasm::websocket::{events::CloseEvent, futures::WebSocket, Message, WebSocketError};
use std::env;

use crate::{
    constants::SIGNAL_ACCESS_ERROR,
    models::{
        messages::{PlayerToServerMessage, ServerToPlayerMessage},
        notification::{Notification, NotificationType},
    },
    types::{
        CanvasUpdateMessageSignal, EgressChatMessageSignal, GameCreatedMessageSignal,
        GameEndedMessageSignal, GameJoinedMessageSignal, LeaderboardUpdateMessageSignal,
        NotificationSignal, PickWordMessageSignal, PlayerJoinedMessageSignal,
        PlayerLeftMessageSignal, TurnStartMessageSignal,
    },
};

pub struct WebSocketConnection {
    writer: SplitSink<WebSocket, Message>,
}

impl Default for WebSocketConnection {
    fn default() -> Self {
        WebSocketConnection::new(None, String::new())
    }
}

impl WebSocketConnection {
    pub fn new(game_code: Option<String>, username: String) -> WebSocketConnection {
        if let Err(e) = dotenvy::dotenv() {
            warn!("failed loading .env file: {e}")
        };
        let server_url = parse_server_url();
        let url = if let Some(game_code) = game_code {
            format!(
                "{server_url}/game/join?username={}&game_code={}",
                username, game_code
            )
        } else {
            format!("{server_url}/game/create?username={}", username)
        };
        println!("***** url of the server is: {}", url);

        let Ok(socket) = WebSocket::open(&url) else {
            logging::error!("Unable to connect.");
            panic!();
        };

        let (writer, mut reader) = socket.split();

        spawn_local(async move {
            while let Some(msg) = reader.next().await {
                match msg {
                    Ok(Message::Text(message)) => Self::handle_server_message(message),
                    Ok(_) => panic!("WebSocket message is not in TEXT format"),
                    Err(WebSocketError::ConnectionClose(close_event)) => {
                        Self::handle_connection_error(close_event)
                    }
                    Err(err) => logging::error!("Close reason? {}", err.to_string()),
                }
            }
        });

        WebSocketConnection { writer }
    }

    fn handle_server_message(server_message_json: String) {
        let server_message: ServerToPlayerMessage =
            serde_json::from_str(&server_message_json).expect("Could not deserialize message");

        let (_, game_create_setter) =
            use_context::<GameCreatedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, game_join_setter) =
            use_context::<GameJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, game_end_setter) =
            use_context::<GameEndedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, pick_word_setter) =
            use_context::<PickWordMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, turn_start_setter) =
            use_context::<TurnStartMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, player_join_setter) =
            use_context::<PlayerJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, player_left_setter) =
            use_context::<PlayerLeftMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, leaderboard_update_setter) =
            use_context::<LeaderboardUpdateMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, canvas_update_setter) =
            use_context::<CanvasUpdateMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, egress_chat_setter) =
            use_context::<EgressChatMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
        let (_, notification_setter) =
            use_context::<NotificationSignal>().expect(SIGNAL_ACCESS_ERROR);

        match server_message {
            ServerToPlayerMessage::GameCreated(message) => game_create_setter(Some(message)),
            ServerToPlayerMessage::GameJoined(message) => game_join_setter(Some(message)),
            ServerToPlayerMessage::GameEnded(message) => game_end_setter(Some(message)),
            ServerToPlayerMessage::PickWord(message) => pick_word_setter(Some(message)),
            ServerToPlayerMessage::TurnStart(message) => turn_start_setter(Some(message)),
            ServerToPlayerMessage::PlayerJoined(message) => player_join_setter(Some(message)),
            ServerToPlayerMessage::PlayerLeft(message) => player_left_setter(Some(message)),
            ServerToPlayerMessage::LeaderboardUpdate(message) => {
                leaderboard_update_setter(Some(message))
            }
            ServerToPlayerMessage::CanvasUpdate(message) => canvas_update_setter(Some(message)),
            ServerToPlayerMessage::EgressChat(message) => egress_chat_setter(Some(message)),
            ServerToPlayerMessage::Error(message) => notification_setter(Some(Notification {
                notification_type: NotificationType::Error,
                message,
            })),
        }
    }

    fn handle_connection_error(error: CloseEvent) {
        let (_, notification_setter) =
            use_context::<NotificationSignal>().expect(SIGNAL_ACCESS_ERROR);
        notification_setter(Some(Notification {
            message: error.reason,
            notification_type: NotificationType::Error,
        }));
    }

    pub async fn send_message(&mut self, player_message: PlayerToServerMessage) {
        let player_message_json =
            serde_json::to_string(&player_message).expect("Could not deserialize message");

        let res = self.writer.send(Message::Text(player_message_json)).await;

        if res.is_err() {
            let (_, notification_setter) =
                use_context::<NotificationSignal>().expect(SIGNAL_ACCESS_ERROR);
            notification_setter(Some(Notification {
                message: "Cannot send the message to server".to_string(),
                notification_type: NotificationType::Error,
            }));
        }
    }
}

fn parse_server_url() -> String {
    env::var("SERVER_URL").unwrap_or("ws://127.0.0.1:8000".to_string())
}
