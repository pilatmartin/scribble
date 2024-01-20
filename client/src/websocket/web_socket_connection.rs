use futures::{stream::SplitSink, SinkExt, StreamExt};
use leptos::{logging, spawn_local};
use reqwasm::websocket::{futures::WebSocket, Message};

use crate::models::{messages::ServerMessage, messages::PlayerMessage};

pub struct WebSocketConnection {
    pub writer: SplitSink<WebSocket, Message>,
}

impl Default for WebSocketConnection {
    fn default() -> Self {
        WebSocketConnection::new(None, String::new())
    }
}

impl WebSocketConnection {
    pub fn new(game_code: Option<String>, username: String) -> WebSocketConnection {
        let url = if let Some(game_code) = game_code {
            format!("ws://127.0.0.1:8000/game/join/?username={}&game_code={}", username, game_code)
        } else {
            format!("ws://127.0.0.1:8000/game/create?username={}", username)
        };

        let (writer, mut reader) = WebSocket::open(&url).unwrap().split();

        spawn_local(async move {
            while let Some(msg) = reader.next().await {
                match msg {
                    Ok(Message::Text(content)) => Self::handle_server_message(content),
                    Ok(_) => panic!("WebSocket message is not in TEXT format"),
                    Err(err) => panic!("WebSocket error {}", err),
                }
            }
        });

        WebSocketConnection { writer }
    }

    fn handle_server_message(server_message_json: String) {
        let server_message: ServerMessage = serde_json::from_str(&server_message_json).expect("Could not deserialize message"); // TODO: Improve error handling

        match server_message {
            ServerMessage::Debug(debug_message) => logging::log!("Received message: {}", debug_message.text),
        }
    }

    pub async fn send_message(&mut self, player_message: PlayerMessage) {
        let player_message_json = serde_json::to_string(&player_message).expect("Could not deserialize message"); // TODO: Improve error handling
        
        self.writer
            .send(Message::Text(player_message_json))
            .await
            .unwrap();
    }
}
